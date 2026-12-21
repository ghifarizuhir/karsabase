import { saveObjectBlocks } from "$lib/api/blocks";
import {
  checkObjectDiskStatus,
  listenVaultFsChanged,
  reloadObjectFromDisk,
  syncLinkedSpace,
  unwatchLinkedSpace,
  watchLinkedSpace,
} from "$lib/api/linked";
import { listenLocalApiDataChanged, listenPairingRequested } from "$lib/api/localApi";
import { getObjectDetail } from "$lib/api/objects";
import { getDbDataVersion } from "$lib/api/settings";
import { loadWorkspaceSnapshot } from "$lib/api/spaces";
import type { PendingPairingView } from "$lib/domain/types";
import { pushToast } from "./toasts.svelte";
import type { WorkspaceStore } from "./workspace.svelte";

export interface SyncHooks {
  /** Flushes pending title/editor/board edits before a manual folder sync. */
  flushPendingEdits?: () => Promise<void> | void;
  /** Whether the block editor has unsaved changes (skip background reload). */
  isBlockDirty?: () => boolean;
  /** Drops queued block editor edits when reloading from disk. */
  discardBlockPending?: () => void;
  /** Whether the board view has unsaved changes (skip background reload). */
  isBoardDirty?: () => boolean;
  /** Reloads the board view after DB/API updates. */
  reloadBoard?: () => Promise<void> | void;
  /** Receives pairing requests while the app is running. */
  onPairingRequested?: (pairing: PendingPairingView) => void;
}

/**
 * Sync + lifecycle controller: linked-folder watcher/listeners, Local API
 * data-change refresh, DB data_version polling, and disk sync/conflict flows.
 * UI editor refs and shell state stay in App.svelte and are injected via hooks.
 */
export class SyncController {
  private workspace: WorkspaceStore;
  private hooks: SyncHooks;

  private started = false;
  private disposed = false;
  private queuedWatcherSync = false;
  private watchedSpaceId: string | null = null;
  private unlistenVaultFs: (() => void) | null = null;
  private unlistenPairingReq: (() => void) | null = null;
  private unlistenLocalApiData: (() => void) | null = null;
  private lastDbDataVersion: number | null = null;
  private dbVersionPollTimer: ReturnType<typeof setInterval> | null = null;

  constructor(workspace: WorkspaceStore, hooks: SyncHooks = {}) {
    this.workspace = workspace;
    this.hooks = hooks;
  }

  /** Starts event listeners + DB data_version polling (call from App onMount). */
  start() {
    if (this.started) return;
    this.started = true;
    void listenVaultFsChanged((payload) => {
      void this.handleExternalVaultChange(payload.space_id);
    }).then((unlisten) => {
      if (this.disposed) unlisten();
      else this.unlistenVaultFs = unlisten;
    });
    void listenPairingRequested((pairing) => {
      this.hooks.onPairingRequested?.(pairing);
    }).then((unlisten) => {
      if (this.disposed) unlisten();
      else this.unlistenPairingReq = unlisten;
    });
    void listenLocalApiDataChanged((payload) => {
      void this.handleLocalApiDataChange(payload.space_id, payload.object_id);
    }).then((unlisten) => {
      if (this.disposed) unlisten();
      else this.unlistenLocalApiData = unlisten;
    });
    this.startDbVersionPolling();
  }

  /** Keeps the linked-folder watcher attached to the active folder space. */
  watchActiveSpace() {
    const ws = this.workspace;
    const spaceId = ws.snapshot?.active_space_id ?? null;
    const isFolder = ws.activeSpace?.source_kind === "folder";
    if (!spaceId || !isFolder) {
      if (this.watchedSpaceId !== null) {
        this.watchedSpaceId = null;
        void unwatchLinkedSpace().catch(() => {});
      }
      return;
    }
    if (this.watchedSpaceId === spaceId) return;
    this.watchedSpaceId = spaceId;
    void watchLinkedSpace(spaceId).catch(() => {
      this.watchedSpaceId = null;
    });
  }

  async handleSyncActiveSpace() {
    const ws = this.workspace;
    if (!ws.snapshot || !ws.isLinkedSpace || ws.isSyncingSpace) return;
    const spaceId = ws.snapshot.active_space_id;
    ws.isSyncingSpace = true;
    ws.errorBanner = null;
    try {
      if (!ws.diskConflict) {
        await this.hooks.flushPendingEdits?.();
      }
      const res = await syncLinkedSpace(spaceId);
      const updatedSnap = await loadWorkspaceSnapshot(spaceId);
      ws.snapshot = updatedSnap;
      if (ws.selectedObjectId && updatedSnap.objects.some((o) => o.id === ws.selectedObjectId)) {
        const fresh = await getObjectDetail(ws.selectedObjectId);
        ws.activeObjectDetail = fresh;
        ws.titleDraft = fresh.object.title;
        ws.diskConflict = null;
      } else if (ws.selectedObjectId) {
        ws.diskConflict = null;
        await ws.selectObject(updatedSnap.objects[0]?.id ?? null, false);
      }
      const changes = res.added + res.updated + res.removed;
      const msg =
        changes === 0
          ? "Folder is up to date"
          : `Synced folder (+${res.added} · ~${res.updated} · -${res.removed})`;
      pushToast(msg, { tone: changes === 0 ? "default" : "success", durationMs: 3200 });
    } catch (err) {
      ws.showError(err);
    } finally {
      ws.isSyncingSpace = false;
    }
  }

  async handleReloadFromDisk() {
    const ws = this.workspace;
    if (!ws.diskConflict) return;
    const targetId = ws.diskConflict.objectId;
    ws.errorBanner = null;
    try {
      this.hooks.discardBlockPending?.();
      const fresh = await reloadObjectFromDisk(targetId);
      if (ws.selectedObjectId === targetId) {
        ws.activeObjectDetail = fresh;
        ws.titleDraft = fresh.object.title;
      }
      ws.diskConflict = null;
      pushToast("Reloaded latest file from disk", { tone: "success", durationMs: 2600 });
    } catch (err) {
      ws.showError(err);
    }
  }

  async handleExternalVaultChange(spaceId: string) {
    const ws = this.workspace;
    if (!ws.snapshot || ws.snapshot.active_space_id !== spaceId || !ws.isLinkedSpace) return;
    if (ws.isSyncingSpace) {
      this.queuedWatcherSync = true;
      return;
    }
    ws.isSyncingSpace = true;
    try {
      const openId = ws.viewMode.kind === "object" ? ws.selectedObjectId : null;
      const res = await syncLinkedSpace(spaceId, openId);
      const updatedSnap = await loadWorkspaceSnapshot(spaceId);
      if (ws.snapshot?.active_space_id !== spaceId) return;
      ws.snapshot = updatedSnap;

      if (openId) {
        const disk = await checkObjectDiskStatus(openId).catch(() => null);
        if (ws.selectedObjectId === openId && disk) {
          const isEditorDirty = Boolean(this.hooks.isBlockDirty?.());
          if (disk.status === "modified") {
            if (!isEditorDirty && !ws.diskConflict) {
              const fresh = await reloadObjectFromDisk(openId);
              if (ws.selectedObjectId === openId) {
                ws.activeObjectDetail = fresh;
                ws.titleDraft = fresh.object.title;
              }
              pushToast(`Updated "${fresh.object.title || "Untitled"}" from disk`, {
                durationMs: 2600,
              });
            } else {
              ws.diskConflict = {
                objectId: openId,
                kind: isEditorDirty ? "conflict" : "modified",
                message: isEditorDirty
                  ? "This file changed on disk while you have unsaved edits."
                  : "This file changed on disk outside karsabase.",
                pendingBlocks: ws.diskConflict?.pendingBlocks,
              };
            }
          } else if (disk.status === "missing") {
            if (isEditorDirty || ws.diskConflict) {
              ws.diskConflict = {
                objectId: openId,
                kind: "modified",
                message: "This file was removed or moved on disk.",
                pendingBlocks: ws.diskConflict?.pendingBlocks,
              };
            } else {
              await syncLinkedSpace(spaceId, null);
              const cleanSnap = await loadWorkspaceSnapshot(spaceId);
              if (ws.snapshot?.active_space_id === spaceId) {
                ws.snapshot = cleanSnap;
                ws.diskConflict = null;
                await ws.selectObject(cleanSnap.objects[0]?.id ?? null, false);
                pushToast("Open file was removed on disk", { durationMs: 3000 });
              }
            }
          }
        }
      } else if (ws.viewMode.kind === "collection") {
        await ws.loadCollectionData(ws.viewMode.typeId);
      }

      const delta = res.added + res.updated + res.removed;
      if (delta > 0 && !openId) {
        pushToast(`Synced (+${res.added} · ~${res.updated} · -${res.removed})`, {
          durationMs: 2600,
        });
      }
    } catch {
      // avoid spamming modal errors for transient background watcher ticks
    } finally {
      ws.isSyncingSpace = false;
      if (this.queuedWatcherSync) {
        this.queuedWatcherSync = false;
        void this.handleExternalVaultChange(spaceId);
      }
    }
  }

  async handleOverwriteDisk() {
    const ws = this.workspace;
    if (!ws.diskConflict?.pendingBlocks) return;
    const targetId = ws.diskConflict.objectId;
    const blocksToWrite = ws.diskConflict.pendingBlocks;
    ws.errorBanner = null;
    ws.beginSaving();
    let ok = false;
    try {
      const saved = await saveObjectBlocks({
        object_id: targetId,
        blocks: blocksToWrite,
        force_overwrite: true,
      });
      ok = true;
      if (ws.activeObjectDetail?.object.id === targetId) {
        ws.activeObjectDetail = { ...ws.activeObjectDetail, blocks: saved };
      }
      ws.diskConflict = null;
      pushToast("Overwrote file on disk with your version", { tone: "success", durationMs: 2600 });
    } catch (err) {
      ws.showError(err);
    } finally {
      ws.finishSaving(ok);
    }
  }

  async handleLocalApiDataChange(spaceId: string, objectId: string) {
    const ws = this.workspace;
    if (!ws.snapshot || ws.snapshot.active_space_id !== spaceId) return;
    try {
      const updatedSnap = await loadWorkspaceSnapshot(spaceId);
      if (ws.snapshot?.active_space_id !== spaceId) return;
      ws.snapshot = updatedSnap;
      if (ws.viewMode.kind === "object" && ws.selectedObjectId === objectId) {
        if (ws.isBoardObject) {
          if (!this.hooks.isBoardDirty?.()) {
            await this.hooks.reloadBoard?.();
          }
        } else {
          const isEditorDirty = Boolean(this.hooks.isBlockDirty?.());
          if (!isEditorDirty) {
            const fresh = await getObjectDetail(objectId).catch(() => null);
            if (fresh && ws.selectedObjectId === objectId) {
              ws.activeObjectDetail = fresh;
              ws.titleDraft = fresh.object.title;
            }
          }
        }
      }
    } catch {
      // Ignore transient refresh errors while editing.
    }
  }

  private startDbVersionPolling() {
    if (this.dbVersionPollTimer) return;
    void getDbDataVersion()
      .then((v) => {
        if (v !== null) this.lastDbDataVersion = v;
      })
      .catch(() => {});
    this.dbVersionPollTimer = setInterval(() => {
      if (typeof document !== "undefined" && document.hidden) return;
      void this.pollDbDataVersion();
    }, 4000);
  }

  private async pollDbDataVersion() {
    const ws = this.workspace;
    try {
      const next = await getDbDataVersion();
      if (next === null) return;
      if (this.lastDbDataVersion === null) {
        this.lastDbDataVersion = next;
        return;
      }
      if (next === this.lastDbDataVersion) return;
      this.lastDbDataVersion = next;
      const spaceId = ws.snapshot?.active_space_id;
      if (!spaceId) return;
      const updatedSnap = await loadWorkspaceSnapshot(spaceId);
      if (ws.snapshot?.active_space_id !== spaceId) return;
      ws.snapshot = updatedSnap;
      if (ws.viewMode.kind === "object" && ws.selectedObjectId) {
        if (ws.isBoardObject) {
          if (!this.hooks.isBoardDirty?.()) {
            await this.hooks.reloadBoard?.();
          }
        } else if (!this.hooks.isBlockDirty?.()) {
          const fresh = await getObjectDetail(ws.selectedObjectId).catch(() => null);
          if (fresh && ws.selectedObjectId === fresh.object.id) {
            ws.activeObjectDetail = fresh;
            ws.titleDraft = fresh.object.title;
          }
        }
      }
    } catch {
      // Ignore transient polling errors.
    }
  }

  dispose() {
    this.disposed = true;
    this.unlistenVaultFs?.();
    this.unlistenVaultFs = null;
    this.unlistenPairingReq?.();
    this.unlistenPairingReq = null;
    this.unlistenLocalApiData?.();
    this.unlistenLocalApiData = null;
    if (this.dbVersionPollTimer) {
      clearInterval(this.dbVersionPollTimer);
      this.dbVersionPollTimer = null;
    }
    if (this.watchedSpaceId !== null) {
      this.watchedSpaceId = null;
      void unwatchLinkedSpace().catch(() => {});
    }
  }
}
