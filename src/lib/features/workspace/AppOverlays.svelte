<script lang="ts">
  import ToastHost from "$lib/shared/ToastHost.svelte";
  import CommandPalette from "$lib/features/search/CommandPalette.svelte";
  import ArchiveModal from "$lib/features/archive/ArchiveModal.svelte";
  import CreateSpaceModal from "$lib/features/archive/CreateSpaceModal.svelte";
  import SettingsModal from "$lib/features/settings/SettingsModal.svelte";
  import type { SettingsTab } from "$lib/features/settings/settingsTabs";
  import { toastState, dismissToast } from "$lib/stores/toasts.svelte";
  import type {
    CreateSpaceInput,
    ImportSpaceFromFolderInput,
    ImportSpaceFromFolderResult,
    ObjectSummary,
    PendingPairingView,
    Space,
    WorkspaceSnapshot,
  } from "$lib/domain/types";

  interface Props {
    snapshot: WorkspaceSnapshot | null;
    archivedItems: ObjectSummary[];
    incomingPairing: PendingPairingView | null;
    settingsInitialTab: SettingsTab;
    showCommandPalette: boolean;
    showArchiveModal: boolean;
    showCreateSpaceModal: boolean;
    showSettingsModal: boolean;
    onCloseCommandPalette: () => void;
    onOpenObject: (objectId: string) => void;
    onOpenCollection: (typeId: string | null) => void;
    onCreateObject: (typeId: string) => void;
    onRestoreArchived: (objectId: string) => void | Promise<void>;
    onDeleteArchived: (objectId: string) => void | Promise<void>;
    onCloseArchive: () => void;
    onCreateSpace: (input: CreateSpaceInput) => Promise<Space | null>;
    onOpenLinkedFolder: (preferredName?: string) => Promise<boolean>;
    onImportSpaceFolder: (
      files: FileList,
      preferredName?: string
    ) => Promise<boolean>;
    onCloseCreateSpace: () => void;
    onCloseSettings: () => void;
    onDismissPairing: () => void;
    onOpenPairingSettings: () => void;
  }

  let {
    snapshot,
    archivedItems,
    incomingPairing,
    settingsInitialTab,
    showCommandPalette,
    showArchiveModal,
    showCreateSpaceModal,
    showSettingsModal,
    onCloseCommandPalette,
    onOpenObject,
    onOpenCollection,
    onCreateObject,
    onRestoreArchived,
    onDeleteArchived,
    onCloseArchive,
    onCreateSpace,
    onOpenLinkedFolder,
    onImportSpaceFolder,
    onCloseCreateSpace,
    onCloseSettings,
    onDismissPairing,
    onOpenPairingSettings,
  }: Props = $props();
</script>

<ToastHost toasts={toastState.items} onDismiss={dismissToast} />

{#if showCommandPalette && snapshot}
  <CommandPalette
    spaceId={snapshot.active_space_id}
    objectTypes={snapshot.object_types}
    onClose={onCloseCommandPalette}
    onOpenObject={onOpenObject}
    onOpenCollection={onOpenCollection}
    onCreateObject={onCreateObject}
  />
{/if}

{#if showArchiveModal && snapshot}
  <ArchiveModal
    items={archivedItems}
    objectTypes={snapshot.object_types}
    onRestore={onRestoreArchived}
    onDeleteForever={onDeleteArchived}
    onClose={onCloseArchive}
  />
{/if}

{#if showCreateSpaceModal}
  <CreateSpaceModal
    onCreateSpace={onCreateSpace}
    onOpenLinkedFolder={onOpenLinkedFolder}
    onImportSpaceFolder={onImportSpaceFolder}
    onClose={onCloseCreateSpace}
  />
{/if}

{#if showSettingsModal}
  <SettingsModal
    spaces={snapshot?.spaces ?? []}
    activeSpaceId={snapshot?.active_space_id ?? ""}
    objectCount={snapshot?.objects.length ?? 0}
    initialTab={settingsInitialTab}
    onClose={onCloseSettings}
  />
{/if}

{#if incomingPairing && !showSettingsModal}
  <div class="pairing-toast" role="alertdialog" aria-label="Agent pairing request">
    <div class="pairing-toast-head">
      <div>
        <div class="pairing-toast-title">Agent pairing: {incomingPairing.app_name}</div>
        <div class="pairing-toast-sub">Review spaces &amp; permissions in Local API</div>
      </div>
      <div class="pairing-toast-code">{incomingPairing.code}</div>
    </div>
    <div class="pairing-toast-actions">
      <button
        type="button"
        class="pairing-toast-dismiss"
        onclick={onDismissPairing}
      >
        Dismiss
      </button>
      <button
        type="button"
        class="pairing-toast-open"
        onclick={onOpenPairingSettings}
      >
        Review in Settings
      </button>
    </div>
  </div>
{/if}

<style>
  .pairing-toast {
      position: fixed;
      right: 20px;
      bottom: 20px;
      z-index: 95;
      width: min(360px, calc(100vw - 32px));
      padding: 12px 14px;
      border-radius: 12px;
      border: 1px solid rgba(96, 165, 250, 0.45);
      background: var(--bg-card);
      box-shadow: 0 18px 46px rgba(0, 0, 0, 0.65);
      display: flex;
      flex-direction: column;
      gap: 10px;
    }

  .pairing-toast-head {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 12px;
    }

  .pairing-toast-title {
      font-size: 13px;
      font-weight: 600;
      color: var(--text-primary);
    }

  .pairing-toast-sub {
      font-size: 11.5px;
      color: var(--text-secondary);
      margin-top: 2px;
    }

  .pairing-toast-code {
      font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
      font-size: 18px;
      font-weight: 700;
      letter-spacing: 0.14em;
      padding: 4px 10px;
      border-radius: 8px;
      background: var(--bg-input);
      border: 1px solid rgba(96, 165, 250, 0.5);
      color: #93c5fd;
      flex-shrink: 0;
    }

  .pairing-toast-actions {
      display: flex;
      justify-content: flex-end;
      gap: 8px;
    }

  .pairing-toast-dismiss,
    .pairing-toast-open {
      height: 28px;
      padding: 0 10px;
      border-radius: 7px;
      font-size: 12px;
      font-weight: 500;
      cursor: pointer;
    }

  .pairing-toast-dismiss {
      color: var(--text-secondary);
    }

  .pairing-toast-dismiss:hover {
      background: var(--bg-surface-hover);
      color: var(--text-primary);
    }

  .pairing-toast-open {
      background: #60a5fa;
      color: #0e1726;
    }

  .pairing-toast-open:hover {
      opacity: 0.92;
    }
</style>
