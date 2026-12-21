import {
  createApiKey,
  deleteApiKey,
  listApiKeys,
  revokeApiKey,
} from "$lib/api/apiKeys";
import {
  approvePairing,
  getLocalApiStatus,
  listenPairingRequested,
  rejectPairing,
  setLocalApiEnabled,
} from "$lib/api/localApi";
import type {
  ApiKeyRecord,
  LocalApiStatus,
  PendingPairingView,
  Space,
} from "$lib/domain/types";

export type PairingSelection = {
  allowAll: boolean;
  spaceIds: string[];
  access: "read" | "read_write";
};

const DEFAULT_STATUS: LocalApiStatus = {
  enabled: false,
  port: 31019,
  address: "127.0.0.1:31019",
  pending_pairings: [],
};

/**
 * Reactive state + actions for the "AI & Integrations" settings tab.
 * Owned by SettingsModal so the pending-pairing badge keeps updating while
 * the user is on other tabs, and disposed when the modal closes.
 */
export class LocalApiState {
  localApiStatus = $state<LocalApiStatus>({ ...DEFAULT_STATUS });
  togglingLocalApi = $state(false);
  editingPort = $state(false);
  portDraft = $state<string | number>("31019");

  apiKeys = $state<ApiKeyRecord[]>([]);
  apiKeysLoading = $state(false);
  apiKeyError = $state<string | null>(null);
  showCreateKeyForm = $state(false);
  newKeyName = $state("");
  newKeyAllowAll = $state(false);
  newKeySpaceIds = $state<string[]>([]);
  newKeyAccess = $state<"read" | "read_write">("read");
  newKeyExpiresDays = $state<number | null>(null);
  creatingKey = $state(false);
  revealedPlaintext = $state<string | null>(null);
  revealedKeyName = $state("");
  copiedHint = $state<string | null>(null);
  openKeyMenuId = $state<string | null>(null);

  pairingSelections = $state<Record<string, PairingSelection>>({});

  private loadedOnce = false;
  private destroyed = false;
  private unlistenPairing: (() => void) | null = null;

  /** Loads keys + status and subscribes to pairing requests (once per modal instance). */
  ensureLoaded(spaces: Space[]) {
    if (this.loadedOnce) return;
    this.loadedOnce = true;
    void this.loadApiKeys(spaces);
    void listenPairingRequested((pairing) => {
      this.ensurePairingSelection(pairing.id, spaces);
      if (!this.localApiStatus.pending_pairings.some((item) => item.id === pairing.id)) {
        this.localApiStatus = {
          ...this.localApiStatus,
          pending_pairings: [pairing, ...this.localApiStatus.pending_pairings],
        };
      }
    }).then((fn) => {
      if (this.destroyed) {
        fn();
      } else {
        this.unlistenPairing = fn;
      }
    });
  }

  dispose() {
    this.destroyed = true;
    this.unlistenPairing?.();
  }

  private ensurePairingSelection(id: string, spaces: Space[]): PairingSelection {
    if (!this.pairingSelections[id]) {
      this.pairingSelections = {
        ...this.pairingSelections,
        [id]: {
          allowAll: spaces.length <= 1,
          spaceIds: spaces.length === 1 ? [spaces[0].id] : [],
          access: "read",
        },
      };
    }
    return this.pairingSelections[id];
  }

  private errorMessage(err: unknown): string {
    return err instanceof Error ? err.message : String(err);
  }

  async loadApiKeys(spaces: Space[]) {
    this.apiKeysLoading = true;
    this.apiKeyError = null;
    try {
      const [keys, status] = await Promise.all([
        listApiKeys(),
        getLocalApiStatus(),
      ]);
      this.apiKeys = keys;
      this.localApiStatus = status;
      for (const p of status.pending_pairings) {
        this.ensurePairingSelection(p.id, spaces);
      }
    } catch (err) {
      this.apiKeyError = this.errorMessage(err);
    } finally {
      this.apiKeysLoading = false;
    }
  }

  async handleToggleLocalApi() {
    this.togglingLocalApi = true;
    this.apiKeyError = null;
    try {
      this.localApiStatus = await setLocalApiEnabled(
        !this.localApiStatus.enabled,
        this.localApiStatus.port
      );
    } catch (err) {
      this.apiKeyError = this.errorMessage(err);
    } finally {
      this.togglingLocalApi = false;
    }
  }

  startEditPort() {
    this.portDraft = String(this.localApiStatus.port);
    this.editingPort = true;
    this.apiKeyError = null;
  }

  cancelEditPort() {
    this.editingPort = false;
    this.portDraft = String(this.localApiStatus.port);
  }

  async savePort() {
    // `bind:value` on <input type="number"> yields a number, while start/cancel set a string.
    const parsed = Number.parseInt(String(this.portDraft).trim(), 10);
    if (!Number.isFinite(parsed) || parsed < 1024 || parsed > 65535) {
      this.apiKeyError = "Choose a port number between 1024 and 65535.";
      return;
    }
    this.togglingLocalApi = true;
    this.apiKeyError = null;
    try {
      this.localApiStatus = await setLocalApiEnabled(this.localApiStatus.enabled, parsed);
      this.editingPort = false;
    } catch (err) {
      this.apiKeyError = this.errorMessage(err);
    } finally {
      this.togglingLocalApi = false;
    }
  }

  async handleApprovePairing(p: PendingPairingView, spaces: Space[]) {
    const sel = this.ensurePairingSelection(p.id, spaces);
    const allowed = sel.allowAll ? ["*"] : sel.spaceIds;
    if (allowed.length === 0) {
      this.apiKeyError = "Select at least one space or allow all spaces before approving.";
      return;
    }
    this.apiKeyError = null;
    try {
      const created = await approvePairing({
        request_id: p.id,
        allowed_space_ids: allowed,
        access: sel.access,
        expires_in_days: null,
      });
      this.apiKeys = [created, ...this.apiKeys];
      this.localApiStatus = {
        ...this.localApiStatus,
        pending_pairings: this.localApiStatus.pending_pairings.filter((item) => item.id !== p.id),
      };
    } catch (err) {
      this.apiKeyError = this.errorMessage(err);
    }
  }

  async handleRejectPairing(requestId: string) {
    this.apiKeyError = null;
    try {
      await rejectPairing(requestId);
      this.localApiStatus = {
        ...this.localApiStatus,
        pending_pairings: this.localApiStatus.pending_pairings.filter((item) => item.id !== requestId),
      };
    } catch (err) {
      this.apiKeyError = this.errorMessage(err);
    }
  }

  updatePairingField(
    id: string,
    patch: Partial<PairingSelection>,
    spaces: Space[]
  ) {
    const cur = this.ensurePairingSelection(id, spaces);
    this.pairingSelections = {
      ...this.pairingSelections,
      [id]: { ...cur, ...patch },
    };
  }

  togglePairingSpace(id: string, spaceId: string, spaces: Space[]) {
    const cur = this.ensurePairingSelection(id, spaces);
    if (cur.allowAll) return;
    const next = cur.spaceIds.includes(spaceId)
      ? cur.spaceIds.filter((s) => s !== spaceId)
      : [...cur.spaceIds, spaceId];
    this.updatePairingField(id, { spaceIds: next }, spaces);
  }

  openCreateKeyForm(spaces: Space[]) {
    this.apiKeyError = null;
    this.newKeyName = "";
    this.newKeyAllowAll = spaces.length === 0;
    this.newKeySpaceIds = spaces.length === 1 ? [spaces[0].id] : [];
    this.newKeyAccess = "read";
    this.newKeyExpiresDays = null;
    this.showCreateKeyForm = true;
  }

  toggleNewKeySpace(spaceId: string) {
    if (this.newKeyAllowAll) return;
    if (this.newKeySpaceIds.includes(spaceId)) {
      this.newKeySpaceIds = this.newKeySpaceIds.filter((id) => id !== spaceId);
    } else {
      this.newKeySpaceIds = [...this.newKeySpaceIds, spaceId];
    }
  }

  async handleCreateKey() {
    if (!this.newKeyName.trim()) {
      this.apiKeyError = "App name is required.";
      return;
    }
    const allowed = this.newKeyAllowAll ? ["*"] : this.newKeySpaceIds;
    if (allowed.length === 0) {
      this.apiKeyError = "Select at least one space or allow access to all spaces.";
      return;
    }
    this.creatingKey = true;
    this.apiKeyError = null;
    try {
      const created = await createApiKey({
        name: this.newKeyName.trim(),
        allowed_space_ids: allowed,
        access: this.newKeyAccess,
        expires_in_days: this.newKeyExpiresDays,
      });
      this.apiKeys = [created.key, ...this.apiKeys];
      this.revealedPlaintext = created.plaintext_key;
      this.revealedKeyName = created.key.name;
      this.showCreateKeyForm = false;
    } catch (err) {
      this.apiKeyError = this.errorMessage(err);
    } finally {
      this.creatingKey = false;
    }
  }

  async handleRevokeKey(id: string) {
    this.apiKeyError = null;
    try {
      const updated = await revokeApiKey(id);
      this.apiKeys = this.apiKeys.map((k) => (k.id === id ? updated : k));
    } catch (err) {
      this.apiKeyError = this.errorMessage(err);
    }
  }

  async handleDeleteKey(id: string) {
    this.apiKeyError = null;
    try {
      await deleteApiKey(id);
      this.apiKeys = this.apiKeys.filter((k) => k.id !== id);
    } catch (err) {
      this.apiKeyError = this.errorMessage(err);
    }
  }

  async copyText(text: string, hint: string) {
    try {
      await navigator.clipboard.writeText(text);
      this.copiedHint = hint;
      setTimeout(() => {
        if (this.copiedHint === hint) this.copiedHint = null;
      }, 1800);
    } catch {
      this.apiKeyError = "Could not copy to clipboard.";
    }
  }

  buildAgentPrompt(): string {
    const addr = `http://${this.localApiStatus.address}`;
    return `Connect to karsabase AI & Integrations (Local API) at ${addr} (non-browser, no Origin header).\n1. POST ${addr}/v1/pair/request {"app_name":"<Your Agent Name>"}\n2. Ask me for the 6-digit code in Settings -> AI & Integrations.\n3. POST ${addr}/v1/pair/exchange {"request_id":"<id>","code":"<code>"}\n4. GET ${addr}/v1?format=compact for the compact endpoint guide. Use Authorization: Bearer <key>. For Markdown reads/writes use ?format=markdown or Content-Type: text/markdown; for small edits use PATCH edits or append_markdown.`;
  }

  formatEpochDate(epochSecs: number | null): string {
    if (!epochSecs) return "Never";
    return new Date(epochSecs * 1000).toLocaleDateString(undefined, {
      year: "numeric",
      month: "short",
      day: "numeric",
    });
  }

  formatRelativeDate(epochSecs: number | null): string {
    if (!epochSecs) return "Never";
    const d = new Date(epochSecs * 1000);
    const now = new Date();
    if (
      d.getFullYear() === now.getFullYear() &&
      d.getMonth() === now.getMonth() &&
      d.getDate() === now.getDate()
    ) {
      return "Today";
    }
    return this.formatEpochDate(epochSecs);
  }

  formatSpaceScope(ids: string[], spaces: Space[]): string {
    if (ids.includes("*")) return "All spaces";
    const names = ids.map((id) => spaces.find((s) => s.id === id)?.name ?? id.slice(0, 8));
    if (names.length <= 2) return names.join(", ");
    return `${names.slice(0, 2).join(", ")} +${names.length - 2}`;
  }

  isKeyExpired(k: ApiKeyRecord): boolean {
    if (!k.expires_at) return false;
    return Math.floor(Date.now() / 1000) >= k.expires_at;
  }
}
