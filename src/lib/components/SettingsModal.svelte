<script lang="ts">
  import { onDestroy, onMount, untrack } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import Icon from "./Icon.svelte";
  import LanguageIcon from "./LanguageIcon.svelte";
  import AiAppIcon from "./AiAppIcon.svelte";
  import {
    CODE_THEMES,
    CODE_VARIANTS,
    highlightCode,
  } from "$lib/codeHighlight";
  import {
    MERMAID_CURVES,
    MERMAID_LINE_HOPS,
    MERMAID_THEME_MODES,
    getMermaidCanvasBg,
    renderMermaidIsolated,
  } from "$lib/mermaid";
  import {
    DEFAULT_SETTINGS,
    THEME_MODES,
    appSettings,
    themeState,
    updateSettings,
    type CodeFontSize,
    type MermaidViewMode,
  } from "$lib/settings.svelte";
  import {
    approvePairing,
    clearAuditLog,
    connectAgent,
    createApiKey,
    deleteApiKey,
    disconnectAgent,
    exportAuditLog,
    getLocalApiStatus,
    listAgentIntegrations,
    listApiKeys,
    listAuditLog,
    listenPairingRequested,
    rejectPairing,
    revokeApiKey,
    setLocalApiEnabled,
    type AgentIntegrationStatus,
    type ApiKeyRecord,
    type AuditLogEntry,
    type LocalApiStatus,
    type PendingPairingView,
    type Space,
  } from "$lib/workspace";

  type SettingsTab =
    | "profile"
    | "space"
    | "appearance"
    | "code"
    | "diagrams"
    | "ai_apps"
    | "local_api"
    | "shortcuts";

  interface Props {
    spaces?: Space[];
    activeSpaceId?: string;
    objectCount?: number;
    initialTab?: SettingsTab;
    onClose: () => void;
  }

  let {
    spaces = [],
    activeSpaceId = "",
    objectCount = 0,
    initialTab = "space",
    onClose,
  }: Props = $props();
  let activeTab = $state<SettingsTab>(untrack(() => initialTab));
  let selectedSpaceId = $state<string>(
    untrack(() => activeSpaceId || spaces[0]?.id || "")
  );

  const isTauri =
    typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
  let isMaximized = $state(false);
  let unlistenResize: (() => void) | null = null;

  let activeSpace = $derived(
    spaces.find((s) => s.id === selectedSpaceId) ??
      spaces.find((s) => s.id === activeSpaceId) ??
      spaces[0] ??
      null
  );
  let spaceInitial = $derived.by(() => {
    if (!activeSpace) return "K";
    const name = activeSpace.name.trim();
    return name ? name.charAt(0).toUpperCase() : "K";
  });
  let spaceAvatarEmoji = $derived.by(() => {
    const icon = activeSpace?.icon?.trim();
    if (!icon || icon.length > 4) return null;
    return icon;
  });
  let profileInitial = $derived.by(() => {
    const name = appSettings.profileName.trim();
    return name ? name.charAt(0).toUpperCase() : "U";
  });

  function spaceChipEmoji(space: Space): string | null {
    const icon = space.icon?.trim();
    if (!icon || icon.length > 4) return null;
    return icon;
  }

  function spaceChipInitial(space: Space): string {
    const name = space.name.trim();
    return name ? name.charAt(0).toUpperCase() : "S";
  }

  function openSpaceSettings(spaceId: string) {
    selectedSpaceId = spaceId;
    activeTab = "space";
  }

  onMount(async () => {
    if (!isTauri) return;
    try {
      const appWindow = getCurrentWindow();
      isMaximized = await appWindow.isMaximized();
      unlistenResize = await appWindow.onResized(async () => {
        try {
          isMaximized = await appWindow.isMaximized();
        } catch {
          // ignore transient resize state error
        }
      });
    } catch {
      // ignore if window handle unavailable
    }
  });

  async function handleMinimize() {
    if (!isTauri) return;
    await getCurrentWindow().minimize();
  }

  async function handleToggleMaximize() {
    if (!isTauri) return;
    const appWindow = getCurrentWindow();
    await appWindow.toggleMaximize();
    isMaximized = await appWindow.isMaximized();
  }

  async function handleCloseWindow() {
    if (!isTauri) return;
    await getCurrentWindow().close();
  }

  function handleTitlebarDoubleClick(e: MouseEvent) {
    if (!isTauri) return;
    const target = e.target as HTMLElement | null;
    if (target?.closest("button")) return;
    void handleToggleMaximize();
  }

  // Local API & Agents state
  let apiKeys = $state<ApiKeyRecord[]>([]);
  let apiKeysLoading = $state(false);
  let apiKeyError = $state<string | null>(null);
  let showCreateKeyForm = $state(false);
  let newKeyName = $state("");
  let newKeyAllowAll = $state(false);
  let newKeySpaceIds = $state<string[]>([]);
  let newKeyAccess = $state<"read" | "read_write">("read");
  let newKeyExpiresDays = $state<number | null>(null);
  let creatingKey = $state(false);
  let revealedPlaintext = $state<string | null>(null);
  let revealedKeyName = $state<string>("");
  let copiedHint = $state<string | null>(null);
  let apiKeysLoadedOnce = false;
  let localApiStatus = $state<LocalApiStatus>({
    enabled: false,
    port: 31019,
    address: "127.0.0.1:31019",
    pending_pairings: [],
  });
  let togglingLocalApi = $state(false);
  let editingPort = $state(false);
  let portDraft = $state("31019");
  let pairingSelections = $state<Record<string, { allowAll: boolean; spaceIds: string[]; access: "read" | "read_write" }>>({});
  let unlistenPairing: (() => void) | null = null;
  let agents = $state<AgentIntegrationStatus[]>([]);
  let agentBusyId = $state<string | null>(null);
  let agentNotice = $state<string | null>(null);
  let agentSearch = $state("");
  let activeAgentDialog = $state<AgentIntegrationStatus | null>(null);
  let agentDialogAllowAll = $state(false);
  let agentDialogSpaceIds = $state<string[]>([]);
  let agentDialogAccess = $state<"read" | "read_write">("read_write");
  let manualSetupAgent = $state<AgentIntegrationStatus | null>(null);
  let openKeyMenuId = $state<string | null>(null);
  let auditLog = $state<AuditLogEntry[]>([]);
  let auditLogLoading = $state(false);
  let auditLoadingMore = $state(false);
  let auditLogError = $state<string | null>(null);
  let auditActionFilter = $state("");
  let auditResultFilter = $state("");
  let auditHasMore = $state(false);
  const AUDIT_PAGE_SIZE = 100;

  let connectedAgents = $derived(agents.filter((a) => a.connected));
  let localAgents = $derived(agents.filter((a) => !a.connected && a.installed));
  let otherAgents = $derived.by(() => {
    const q = agentSearch.trim().toLowerCase();
    const list = agents.filter((a) => !a.connected && !a.installed);
    if (!q) return list;
    return list.filter((a) => a.name.toLowerCase().includes(q));
  });

  function findLatestKeyForAgent(agentName: string): ApiKeyRecord | null {
    const match = apiKeys.find(
      (k) => k.name.toLowerCase() === agentName.toLowerCase() && k.revoked_at === null
    );
    return match ?? null;
  }

  function formatRelativeDate(epochSecs: number | null): string {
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
    return formatEpochDate(epochSecs);
  }

  function agentMonogram(name: string): string {
    const parts = name.trim().split(/\s+/);
    if (parts.length >= 2) {
      return (parts[0][0] + parts[1][0]).toUpperCase();
    }
    return name.slice(0, 2).toUpperCase();
  }

  function ensurePairingSelection(id: string) {
    if (!pairingSelections[id]) {
      pairingSelections = {
        ...pairingSelections,
        [id]: {
          allowAll: spaces.length <= 1,
          spaceIds: spaces.length === 1 ? [spaces[0].id] : [],
          access: "read",
        },
      };
    }
    return pairingSelections[id];
  }

  async function loadApiKeys() {
    apiKeysLoading = true;
    apiKeyError = null;
    try {
      const [keys, status, agentList] = await Promise.all([
        listApiKeys(),
        getLocalApiStatus(),
        listAgentIntegrations(),
      ]);
      apiKeys = keys;
      localApiStatus = status;
      agents = agentList;
      for (const p of status.pending_pairings) {
        ensurePairingSelection(p.id);
      }
      apiKeysLoadedOnce = true;
    } catch (err) {
      apiKeyError = err instanceof Error ? err.message : String(err);
    } finally {
      apiKeysLoading = false;
    }
  }

  async function handleToggleLocalApi() {
    togglingLocalApi = true;
    apiKeyError = null;
    try {
      localApiStatus = await setLocalApiEnabled(
        !localApiStatus.enabled,
        localApiStatus.port
      );
    } catch (err) {
      apiKeyError = err instanceof Error ? err.message : String(err);
    } finally {
      togglingLocalApi = false;
    }
  }

  function startEditPort() {
    portDraft = String(localApiStatus.port);
    editingPort = true;
    apiKeyError = null;
  }

  function cancelEditPort() {
    editingPort = false;
    portDraft = String(localApiStatus.port);
  }

  async function savePort() {
    const parsed = Number.parseInt(portDraft.trim(), 10);
    if (!Number.isFinite(parsed) || parsed < 1024 || parsed > 65535) {
      apiKeyError = "Choose a port number between 1024 and 65535.";
      return;
    }
    togglingLocalApi = true;
    apiKeyError = null;
    try {
      localApiStatus = await setLocalApiEnabled(localApiStatus.enabled, parsed);
      editingPort = false;
    } catch (err) {
      apiKeyError = err instanceof Error ? err.message : String(err);
    } finally {
      togglingLocalApi = false;
    }
  }

  function openAgentDialog(agent: AgentIntegrationStatus) {
    apiKeyError = null;
    agentNotice = null;
    const existing = findLatestKeyForAgent(agent.name);
    if (existing) {
      agentDialogAllowAll = existing.allowed_space_ids.includes("*");
      agentDialogSpaceIds = existing.allowed_space_ids.filter((id) => id !== "*");
      agentDialogAccess = existing.access === "read_write" ? "read_write" : "read";
    } else {
      agentDialogAllowAll = spaces.length <= 1;
      agentDialogSpaceIds = spaces.length === 1 ? [spaces[0].id] : [];
      agentDialogAccess = "read_write";
    }
    activeAgentDialog = agent;
  }

  function toggleAgentDialogSpace(spaceId: string) {
    if (agentDialogAllowAll) return;
    agentDialogSpaceIds = agentDialogSpaceIds.includes(spaceId)
      ? agentDialogSpaceIds.filter((id) => id !== spaceId)
      : [...agentDialogSpaceIds, spaceId];
  }

  async function handleSaveAgentDialog() {
    const agent = activeAgentDialog;
    if (!agent) return;
    const allowed = agentDialogAllowAll ? ["*"] : agentDialogSpaceIds;
    if (allowed.length === 0) {
      apiKeyError = "Select at least one space or allow all spaces.";
      return;
    }
    agentBusyId = agent.id;
    apiKeyError = null;
    agentNotice = null;
    try {
      const res = await connectAgent({
        agent_id: agent.id,
        allowed_space_ids: allowed,
        access: agentDialogAccess,
        expires_in_days: null,
      });
      agents = agents.map((a) => (a.id === agent.id ? res.agent : a));
      apiKeys = await listApiKeys().catch(() => [res.key, ...apiKeys]);
      activeAgentDialog = null;
      agentNotice = `${res.agent.name} is connected. Restart it to see your karsabase spaces.`;
    } catch (err) {
      apiKeyError = err instanceof Error ? err.message : String(err);
    } finally {
      agentBusyId = null;
    }
  }

  async function handleDisconnectAgent(agent: AgentIntegrationStatus) {
    agentBusyId = agent.id;
    apiKeyError = null;
    agentNotice = null;
    try {
      const updated = await disconnectAgent(agent.id);
      agents = agents.map((a) => (a.id === agent.id ? updated : a));
      apiKeys = await listApiKeys().catch(() => apiKeys);
      if (activeAgentDialog?.id === agent.id) {
        activeAgentDialog = null;
      }
      agentNotice = `Disconnected ${updated.name} and revoked its API key.`;
    } catch (err) {
      apiKeyError = err instanceof Error ? err.message : String(err);
    } finally {
      agentBusyId = null;
    }
  }

  function openExternalUrl(url: string) {
    if (!url) return;
    window.open(url, "_blank", "noopener,noreferrer");
  }

  async function handleApprovePairing(p: PendingPairingView) {
    const sel = ensurePairingSelection(p.id);
    const allowed = sel.allowAll ? ["*"] : sel.spaceIds;
    if (allowed.length === 0) {
      apiKeyError = "Select at least one space or allow all spaces before approving.";
      return;
    }
    apiKeyError = null;
    try {
      const created = await approvePairing({
        request_id: p.id,
        allowed_space_ids: allowed,
        access: sel.access,
        expires_in_days: null,
      });
      apiKeys = [created, ...apiKeys];
      localApiStatus = {
        ...localApiStatus,
        pending_pairings: localApiStatus.pending_pairings.filter((item) => item.id !== p.id),
      };
    } catch (err) {
      apiKeyError = err instanceof Error ? err.message : String(err);
    }
  }

  async function handleRejectPairing(requestId: string) {
    apiKeyError = null;
    try {
      await rejectPairing(requestId);
      localApiStatus = {
        ...localApiStatus,
        pending_pairings: localApiStatus.pending_pairings.filter((item) => item.id !== requestId),
      };
    } catch (err) {
      apiKeyError = err instanceof Error ? err.message : String(err);
    }
  }

  function updatePairingField(
    id: string,
    patch: Partial<{ allowAll: boolean; spaceIds: string[]; access: "read" | "read_write" }>
  ) {
    const cur = ensurePairingSelection(id);
    pairingSelections = {
      ...pairingSelections,
      [id]: { ...cur, ...patch },
    };
  }

  function togglePairingSpace(id: string, spaceId: string) {
    const cur = ensurePairingSelection(id);
    if (cur.allowAll) return;
    const next = cur.spaceIds.includes(spaceId)
      ? cur.spaceIds.filter((s) => s !== spaceId)
      : [...cur.spaceIds, spaceId];
    updatePairingField(id, { spaceIds: next });
  }

  async function loadAuditLog(reset = true) {
    if (!reset && auditLog.length === 0) return;
    if (reset) {
      auditLogLoading = true;
    } else {
      auditLoadingMore = true;
    }
    auditLogError = null;
    try {
      const last = reset ? null : auditLog[auditLog.length - 1];
      const page = await listAuditLog({
        limit: AUDIT_PAGE_SIZE,
        actionPrefix: auditActionFilter || null,
        result: auditResultFilter || null,
        beforeTs: last?.ts ?? null,
        beforeId: last?.id ?? null,
      });
      auditLog = reset ? page : [...auditLog, ...page];
      auditHasMore = page.length === AUDIT_PAGE_SIZE;
    } catch (err) {
      auditLogError = err instanceof Error ? err.message : String(err);
    } finally {
      auditLogLoading = false;
      auditLoadingMore = false;
    }
  }

  async function handleClearAuditLog() {
    auditLogError = null;
    try {
      await clearAuditLog();
      auditLog = [];
      auditHasMore = false;
    } catch (err) {
      auditLogError = err instanceof Error ? err.message : String(err);
    }
  }

  async function handleExportAuditLog(format: "json" | "csv") {
    auditLogError = null;
    try {
      const data = await exportAuditLog(format, {
        actionPrefix: auditActionFilter || null,
        result: auditResultFilter || null,
      });
      const blob = new Blob([data], {
        type:
          format === "json"
            ? "application/json;charset=utf-8"
            : "text/csv;charset=utf-8",
      });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `karsabase-audit-log.${format}`;
      a.click();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
    } catch (err) {
      auditLogError = err instanceof Error ? err.message : String(err);
    }
  }

  function formatAuditTime(epochSecs: number): string {
    return new Date(epochSecs * 1000).toLocaleString();
  }

  function formatAuditDetail(entry: AuditLogEntry): string {
    if (!entry.detail || typeof entry.detail !== "object") return "";
    const detail = entry.detail as Record<string, unknown>;
    if (typeof detail.reason === "string") return detail.reason;
    if (typeof detail.error === "string") return detail.error;
    return "";
  }

  $effect(() => {
    if ((activeTab === "ai_apps" || activeTab === "local_api") && !apiKeysLoadedOnce) {
      void loadApiKeys();
      void listenPairingRequested((pairing) => {
        ensurePairingSelection(pairing.id);
        if (!localApiStatus.pending_pairings.some((item) => item.id === pairing.id)) {
          localApiStatus = {
            ...localApiStatus,
            pending_pairings: [pairing, ...localApiStatus.pending_pairings],
          };
        }
      }).then((fn) => {
        if (mmdDestroyed) {
          fn();
        } else {
          unlistenPairing = fn;
        }
      });
    }
  });

  $effect(() => {
    if (activeTab === "local_api") {
      untrack(() => {
        void loadAuditLog(true);
      });
    }
  });

  function openCreateKeyForm() {
    apiKeyError = null;
    newKeyName = "";
    newKeyAllowAll = spaces.length === 0;
    newKeySpaceIds = spaces.length === 1 ? [spaces[0].id] : [];
    newKeyAccess = "read";
    newKeyExpiresDays = null;
    showCreateKeyForm = true;
  }

  function toggleNewKeySpace(spaceId: string) {
    if (newKeyAllowAll) return;
    if (newKeySpaceIds.includes(spaceId)) {
      newKeySpaceIds = newKeySpaceIds.filter((id) => id !== spaceId);
    } else {
      newKeySpaceIds = [...newKeySpaceIds, spaceId];
    }
  }

  async function handleCreateKey() {
    if (!newKeyName.trim()) {
      apiKeyError = "App name is required.";
      return;
    }
    const allowed = newKeyAllowAll ? ["*"] : newKeySpaceIds;
    if (allowed.length === 0) {
      apiKeyError = "Select at least one space or allow access to all spaces.";
      return;
    }
    creatingKey = true;
    apiKeyError = null;
    try {
      const created = await createApiKey({
        name: newKeyName.trim(),
        allowed_space_ids: allowed,
        access: newKeyAccess,
        expires_in_days: newKeyExpiresDays,
      });
      apiKeys = [created.key, ...apiKeys];
      revealedPlaintext = created.plaintext_key;
      revealedKeyName = created.key.name;
      showCreateKeyForm = false;
    } catch (err) {
      apiKeyError = err instanceof Error ? err.message : String(err);
    } finally {
      creatingKey = false;
    }
  }

  async function handleRevokeKey(id: string) {
    apiKeyError = null;
    try {
      const updated = await revokeApiKey(id);
      apiKeys = apiKeys.map((k) => (k.id === id ? updated : k));
    } catch (err) {
      apiKeyError = err instanceof Error ? err.message : String(err);
    }
  }

  async function handleDeleteKey(id: string) {
    apiKeyError = null;
    try {
      await deleteApiKey(id);
      apiKeys = apiKeys.filter((k) => k.id !== id);
    } catch (err) {
      apiKeyError = err instanceof Error ? err.message : String(err);
    }
  }

  async function copyText(text: string, hint: string) {
    try {
      await navigator.clipboard.writeText(text);
      copiedHint = hint;
      setTimeout(() => {
        if (copiedHint === hint) copiedHint = null;
      }, 1800);
    } catch {
      apiKeyError = "Could not copy to clipboard.";
    }
  }

  function buildMcpSnippet(tokenPlaceholder = "<YOUR_KARSABASE_API_KEY>"): string {
    return JSON.stringify(
      {
        mcpServers: {
          karsabase: {
            command: "karsabase-cli",
            args: ["mcp"],
            env: {
              KARSABASE_API_KEY: tokenPlaceholder,
            },
          },
        },
      },
      null,
      2
    );
  }

  function buildManualConfigSnippet(agent: AgentIntegrationStatus): string {
    if (agent.id === "opencode") {
      return JSON.stringify(
        {
          mcp: {
            karsabase: {
              type: "local",
              command: [agent.cli_command, "mcp"],
              environment: {
                KARSABASE_API_KEY: "<YOUR_API_KEY>",
              },
            },
          },
        },
        null,
        2
      );
    }
    if (agent.id === "codex") {
      return `[mcp_servers.karsabase]\ncommand = "${agent.cli_command}"\nargs = ["mcp"]\n\n[mcp_servers.karsabase.env]\nKARSABASE_API_KEY = "<YOUR_API_KEY>"`;
    }
    return buildMcpSnippet();
  }

  function buildAgentPrompt(): string {
    const addr = `http://${localApiStatus.address}`;
    return `Connect to my local karsabase workspace at ${addr}.\n1. POST ${addr}/v1/pair/request with JSON {"app_name":"<Your Agent Name>"}.\n2. Ask me for the 6-digit pairing code shown in karsabase Settings -> Local API.\n3. POST ${addr}/v1/pair/exchange with {"request_id":"<id>","code":"<code>"} to receive your access key.\n4. GET ${addr}/v1 (no auth) for the endpoint index, docs, error codes, and examples. Use Authorization: Bearer <key> against /v1/spaces, /v1/objects, /v1/boards. Call from a non-browser client and do not send an Origin header (rejected with 403).`;
  }

  function formatEpochDate(epochSecs: number | null): string {
    if (!epochSecs) return "Never";
    return new Date(epochSecs * 1000).toLocaleDateString(undefined, {
      year: "numeric",
      month: "short",
      day: "numeric",
    });
  }

  function formatSpaceScope(ids: string[]): string {
    if (ids.includes("*")) return "All spaces";
    const names = ids.map((id) => spaces.find((s) => s.id === id)?.name ?? id.slice(0, 8));
    if (names.length <= 2) return names.join(", ");
    return `${names.slice(0, 2).join(", ")} +${names.length - 2}`;
  }

  function isKeyExpired(k: ApiKeyRecord): boolean {
    if (!k.expires_at) return false;
    return Math.floor(Date.now() / 1000) >= k.expires_at;
  }

  const PREVIEW_MERMAID = `flowchart LR
    A[Note] --> B{Mermaid}
    B -->|valid| C[SVG]
    B -->|export| D[PNG 2x]`;
  const DEFAULT_VIEWS: Array<{ id: MermaidViewMode; label: string }> = [
    { id: "preview", label: "Preview" },
    { id: "split", label: "Split" },
    { id: "code", label: "Code" },
  ];

  let mmdPreviewUrl = $state<string | null>(null);
  let mmdPreviewBg = $derived(
    getMermaidCanvasBg(appSettings.codeTheme, appSettings.mermaidThemeMode)
  );
  let mmdPreviewReq = 0;
  let mmdDestroyed = false;

  function clearMmdPreview() {
    if (mmdPreviewUrl) {
      URL.revokeObjectURL(mmdPreviewUrl);
      mmdPreviewUrl = null;
    }
  }

  $effect(() => {
    if (activeTab !== "diagrams") return;
    const theme = appSettings.codeTheme;
    const themeMode = appSettings.mermaidThemeMode;
    const curve = appSettings.mermaidCurve;
    const lineHops = appSettings.mermaidLineHops;
    const req = ++mmdPreviewReq;

    void renderMermaidIsolated(PREVIEW_MERMAID, theme, {
      themeMode,
      curve,
      lineHops,
    })
      .then((res) => {
        if (mmdDestroyed || req !== mmdPreviewReq) {
          URL.revokeObjectURL(res.blobUrl);
          return;
        }
        clearMmdPreview();
        mmdPreviewUrl = res.blobUrl;
      })
      .catch(() => {
        // leave previous preview intact
      });
  });

  onDestroy(() => {
    mmdDestroyed = true;
    clearMmdPreview();
    unlistenPairing?.();
    unlistenResize?.();
  });

  const PREVIEW_CODE = `// Global syntax theme preview
export function formatLabel(title: string, count: number): string {
  const suffix = count === 1 ? "block" : "blocks";
  return \`\${title} · \${count} \${suffix}\`;
}`;

  const previewTokens = highlightCode(PREVIEW_CODE, "typescript");
  const previewLines = PREVIEW_CODE.split("\n").length;

  const FONT_SIZES: CodeFontSize[] = [12, 13, 14];

  const SHORTCUTS: { keys: string[]; label: string }[] = [
    { keys: ["Ctrl", "K"], label: "Open search" },
    { keys: ["Ctrl", ","], label: "Open settings" },
    { keys: ["/"], label: "Insert a block" },
    { keys: ["@"], label: "Link to another note or object" },
    { keys: ["Ctrl", "Enter"], label: "Leave code block to a new line below" },
    { keys: ["Ctrl", "Shift", "E"], label: "Open or close full-screen diagram editor" },
    { keys: ["Ctrl", "0"], label: "Fit diagram to screen" },
    { keys: ["Ctrl", "+", "−"], label: "Zoom diagram in / out" },
    { keys: ["Tab"], label: "Indent code or jump to next table cell" },
    { keys: ["Shift", "Tab"], label: "Decrease indent or previous table cell" },
    { keys: ["Esc"], label: "Close modal or popover" },
  ];

  let isCodeModified = $derived(
    appSettings.codeTheme !== DEFAULT_SETTINGS.codeTheme ||
      appSettings.codeVariant !== DEFAULT_SETTINGS.codeVariant ||
      appSettings.codeLineNumbers !== DEFAULT_SETTINGS.codeLineNumbers ||
      appSettings.codeWrap !== DEFAULT_SETTINGS.codeWrap ||
      appSettings.codeFontSize !== DEFAULT_SETTINGS.codeFontSize
  );

  let isDiagramsModified = $derived(
    appSettings.mermaidThemeMode !== DEFAULT_SETTINGS.mermaidThemeMode ||
      appSettings.mermaidCurve !== DEFAULT_SETTINGS.mermaidCurve ||
      appSettings.mermaidLineHops !== DEFAULT_SETTINGS.mermaidLineHops ||
      appSettings.mermaidDefaultView !== DEFAULT_SETTINGS.mermaidDefaultView ||
      appSettings.mermaidSplitPct !== DEFAULT_SETTINGS.mermaidSplitPct
  );

  function resetCodeSettings() {
    updateSettings({
      codeTheme: DEFAULT_SETTINGS.codeTheme,
      codeVariant: DEFAULT_SETTINGS.codeVariant,
      codeLineNumbers: DEFAULT_SETTINGS.codeLineNumbers,
      codeWrap: DEFAULT_SETTINGS.codeWrap,
      codeFontSize: DEFAULT_SETTINGS.codeFontSize,
    });
  }

  function resetDiagramSettings() {
    updateSettings({
      mermaidThemeMode: DEFAULT_SETTINGS.mermaidThemeMode,
      mermaidCurve: DEFAULT_SETTINGS.mermaidCurve,
      mermaidLineHops: DEFAULT_SETTINGS.mermaidLineHops,
      mermaidDefaultView: DEFAULT_SETTINGS.mermaidDefaultView,
      mermaidSplitPct: DEFAULT_SETTINGS.mermaidSplitPct,
    });
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="settings-backdrop settings-window"
  role="dialog"
  aria-modal="true"
  aria-label="Settings"
  tabindex="-1"
>
  <header
    class="settings-titlebar"
    data-tauri-drag-region
    ondblclick={handleTitlebarDoubleClick}
  >
    <div class="tb-brand" data-tauri-drag-region>
      <button
        type="button"
        class="tb-back-btn"
        aria-label="Back to workspace"
        title="Back to workspace (Esc)"
        onclick={onClose}
      >
        <Icon name="chevron-left" size={16} />
      </button>
      <span class="tb-app-name">Settings</span>
    </div>
    <div class="tb-right" data-tauri-drag-region>
      {#if isTauri}
        <div class="win-controls">
          <button
            type="button"
            class="win-btn"
            aria-label="Minimize window"
            title="Minimize"
            onclick={handleMinimize}
          >
            <Icon name="win-minimize" size={12} />
          </button>
          <button
            type="button"
            class="win-btn"
            aria-label={isMaximized ? "Restore window" : "Maximize window"}
            title={isMaximized ? "Restore" : "Maximize"}
            onclick={handleToggleMaximize}
          >
            <Icon name={isMaximized ? "win-restore" : "win-maximize"} size={11} />
          </button>
          <button
            type="button"
            class="win-btn win-close-btn"
            aria-label="Close window"
            title="Close"
            onclick={handleCloseWindow}
          >
            <Icon name="win-close" size={12} />
          </button>
        </div>
      {:else}
        <button
          type="button"
          class="tb-close-fallback"
          aria-label="Close settings"
          title="Close settings (Esc)"
          onclick={onClose}
        >
          <Icon name="x" size={15} />
        </button>
      {/if}
    </div>
  </header>

  <div class="settings-body">
    <aside class="settings-sidebar" aria-label="Settings navigation">
      <button
        type="button"
        class="space-card-btn"
        class:active={activeTab === "profile"}
        onclick={() => (activeTab = "profile")}
      >
        <span class="space-avatar-sm" aria-hidden="true">
          {profileInitial}
        </span>
        <span class="profile-card-meta">
          <span class="space-card-name">{appSettings.profileName}</span>
          <span class="space-card-sub">
            {appSettings.profileEmail || "Local profile"}
          </span>
        </span>
        <span class="profile-card-chevron" aria-hidden="true">
          <Icon name="chevron-right" size={14} />
        </span>
      </button>

      <nav class="settings-nav" aria-label="Settings categories">
        {#if spaces.length > 0}
          <div class="nav-group">
            <div class="nav-group-label">
              Spaces
              <span class="nav-group-count">{spaces.length}</span>
            </div>
            {#each spaces as sp (sp.id)}
              {@const emoji = spaceChipEmoji(sp)}
              {@const isCurrentWorkspace = sp.id === activeSpaceId}
              <button
                type="button"
                class="nav-item"
                class:active={activeTab === "space" && activeSpace?.id === sp.id}
                onclick={() => openSpaceSettings(sp.id)}
              >
                <span
                  class="nav-space-badge"
                  class:current={isCurrentWorkspace}
                  aria-hidden="true"
                >
                  {#if emoji}
                    {emoji}
                  {:else}
                    {spaceChipInitial(sp)}
                  {/if}
                </span>
                <span class="nav-space-name">{sp.name}</span>
                {#if isCurrentWorkspace}
                  <span class="nav-active-dot" title="Active workspace" aria-label="Active workspace"></span>
                {/if}
              </button>
            {/each}
          </div>
        {/if}

        <div class="nav-group">
          <div class="nav-group-label">Application</div>
          <button
            type="button"
            class="nav-item"
            class:active={activeTab === "appearance"}
            onclick={() => (activeTab = "appearance")}
          >
            <Icon name="sliders" size={16} />
            <span>Appearance</span>
          </button>
          <button
            type="button"
            class="nav-item"
            class:active={activeTab === "code"}
            onclick={() => (activeTab = "code")}
          >
            <Icon name="code" size={16} />
            <span>Code Blocks</span>
          </button>
          <button
            type="button"
            class="nav-item"
            class:active={activeTab === "diagrams"}
            onclick={() => (activeTab = "diagrams")}
          >
            <LanguageIcon lang="mermaid" size={16} />
            <span>Diagrams</span>
          </button>
          <button
            type="button"
            class="nav-item"
            class:active={activeTab === "shortcuts"}
            onclick={() => (activeTab = "shortcuts")}
          >
            <Icon name="keyboard" size={16} />
            <span>Shortcuts</span>
          </button>
        </div>

        <div class="nav-group">
          <div class="nav-group-label">Connections</div>
          <button
            type="button"
            class="nav-item"
            class:active={activeTab === "ai_apps"}
            onclick={() => {
              activeTab = "ai_apps";
              openKeyMenuId = null;
            }}
          >
            <Icon name="sparkles" size={16} />
            <span>AI apps &amp; MCP</span>
          </button>
          <button
            type="button"
            class="nav-item"
            class:active={activeTab === "local_api"}
            onclick={() => {
              activeTab = "local_api";
              openKeyMenuId = null;
            }}
          >
            <Icon name="settings" size={16} />
            <span>Local API</span>
            {#if localApiStatus.pending_pairings.length > 0}
              <span class="nav-badge">{localApiStatus.pending_pairings.length}</span>
            {/if}
          </button>
        </div>
      </nav>
    </aside>

    <main class="settings-main">
      <div class="settings-page">
        {#if activeTab === "profile"}
          <div class="page-heading">
            <h2>Profile</h2>
            <p class="page-desc">
              Your name and avatar shown across your spaces on this device.
            </p>
          </div>

          <div class="identity-card">
            <div class="identity-avatar round" aria-hidden="true">
              {profileInitial}
            </div>
            <div class="identity-info">
              <div class="identity-name-row">
                <span class="identity-name">{appSettings.profileName}</span>
                <span class="status-pill">On this device</span>
              </div>
              <span class="identity-sub">
                {appSettings.profileEmail || "No email added · Saved on this device"}
              </span>
            </div>
          </div>

          <section class="section">
            <div class="section-head">
              <h3>Profile details</h3>
            </div>
            <div class="profile-grid">
              <label class="profile-field">
                <span class="profile-field-label">Display name</span>
                <input
                  type="text"
                  class="profile-input"
                  value={appSettings.profileName}
                  placeholder="Local User"
                  oninput={(e) =>
                    updateSettings({
                      profileName: (e.currentTarget as HTMLInputElement).value,
                    })}
                />
              </label>
              <label class="profile-field">
                <span class="profile-field-label">Email (optional)</span>
                <input
                  type="email"
                  class="profile-input"
                  value={appSettings.profileEmail}
                  placeholder="you@example.com"
                  oninput={(e) =>
                    updateSettings({
                      profileEmail: (e.currentTarget as HTMLInputElement).value,
                    })}
                />
              </label>
            </div>
          </section>

          <div class="kv-note">
            <Icon name="info" size={14} />
            <span>Saved automatically on this device. No sign-in required.</span>
          </div>
        {:else if activeTab === "appearance"}
          <div class="page-heading">
            <h2>Appearance</h2>
            <p class="page-desc">
              Choose how karsabase looks, or let it match your device automatically.
            </p>
          </div>

          <section class="section">
            <div class="section-head">
              <h3>Theme</h3>
            </div>
            <p class="section-desc">
              Currently using <strong>{themeState.resolved === "light" ? "Light" : "Dark"}</strong>
              {#if appSettings.themeMode === "system"}
                (matching your device)
              {/if}
            </p>
            <div class="appearance-grid">
              {#each THEME_MODES as mode (mode.id)}
                <button
                  type="button"
                  class="appearance-card"
                  class:selected={appSettings.themeMode === mode.id}
                  onclick={() => updateSettings({ themeMode: mode.id })}
                >
                  <span class={`appearance-preview is-${mode.id}`} aria-hidden="true">
                    <span class="ap-bar"></span>
                    <span class="ap-body">
                      <span class="ap-side"></span>
                      <span class="ap-main">
                        <span class="ap-line wide"></span>
                        <span class="ap-line"></span>
                      </span>
                    </span>
                  </span>
                  <span class="appearance-meta">
                    <span class="appearance-label">{mode.label}</span>
                    <span class="appearance-desc">{mode.desc}</span>
                  </span>
                </button>
              {/each}
            </div>
          </section>
        {:else if activeTab === "space"}
          <div class="page-heading">
            <h2>Space settings</h2>
            <p class="page-desc">
              See where this space is stored and jump to related settings.
            </p>
          </div>

          <div class="identity-card">
            <div class="identity-avatar square" aria-hidden="true">
              {#if spaceAvatarEmoji}
                {spaceAvatarEmoji}
              {:else}
                {spaceInitial}
              {/if}
            </div>
            <div class="identity-info">
              <div class="identity-name-row">
                <span class="identity-name">{activeSpace?.name ?? "karsabase"}</span>
                {#if activeSpace?.id === activeSpaceId}
                  <span class="status-pill active">Active</span>
                {/if}
              </div>
              <span class="identity-sub">
                {#if activeSpace?.source_kind === "folder" && activeSpace.root_path}
                  Folder on your computer
                {:else}
                  Saved on this device
                {/if}
              </span>
            </div>
          </div>

          <section class="section">
            <div class="section-head">
              <h3>Details</h3>
            </div>
            <div class="kv-card">
              <div class="kv-row">
                <span class="kv-label">Storage</span>
                <span class="kv-value">
                  {activeSpace?.source_kind === "folder" ? "Folder on your computer" : "Saved on this device"}
                </span>
              </div>
              {#if activeSpace?.source_kind === "folder" && activeSpace.root_path}
                <div class="kv-row">
                  <span class="kv-label">Location</span>
                  <code class="kv-code">{activeSpace.root_path}</code>
                </div>
              {/if}
              <div class="kv-row">
                <span class="kv-label">Space ID</span>
                <span class="kv-value-row">
                  <code class="kv-code">{activeSpace?.id ?? "—"}</code>
                  {#if activeSpace?.id}
                    <button
                      type="button"
                      class="copy-id-btn"
                      onclick={() => void copyText(activeSpace.id, "space-id")}
                    >
                      {copiedHint === "space-id" ? "Copied" : "Copy"}
                    </button>
                  {/if}
                </span>
              </div>
              {#if activeSpace?.id === activeSpaceId}
                <div class="kv-row">
                  <span class="kv-label">Objects</span>
                  <span class="kv-value">{objectCount} {objectCount === 1 ? "object" : "objects"}</span>
                </div>
              {/if}
            </div>
          </section>

          <section class="section">
            <div class="section-head">
              <h3>Quick shortcuts</h3>
            </div>
            <p class="section-desc">
              These preferences apply across all your spaces.
            </p>
            <div class="quick-links-row">
              <button
                type="button"
                class="pill-btn"
                onclick={() => (activeTab = "code")}
              >
                Code Blocks
              </button>
              <button
                type="button"
                class="pill-btn"
                onclick={() => (activeTab = "diagrams")}
              >
                Diagrams
              </button>
              <button
                type="button"
                class="pill-btn"
                onclick={() => (activeTab = "ai_apps")}
              >
                AI apps &amp; MCP
              </button>
              <button
                type="button"
                class="pill-btn"
                onclick={() => (activeTab = "local_api")}
              >
                Local API
              </button>
            </div>
          </section>
        {:else if activeTab === "code"}
          <div class="page-heading">
            <h2>Code blocks</h2>
            <p class="page-desc">
              Customize how code blocks look across all your spaces.
            </p>
          </div>
          <section class="section">
            <div class="section-head">
              <h3>Syntax theme</h3>
            </div>
            <p class="section-desc">
              Choose the colors used for code highlighting.
            </p>

            <div class="theme-grid">
              {#each CODE_THEMES as t (t.id)}
                <button
                  type="button"
                  class="theme-card"
                  class:selected={appSettings.codeTheme === t.id}
                  onclick={() => updateSettings({ codeTheme: t.id })}
                >
                  <span class="theme-swatch-box" style={`background: ${t.bg}`}>
                    {#each t.swatches as sw}
                      <span class="sw-dot" style={`background: ${sw}`}></span>
                    {/each}
                  </span>
                  <span class="theme-label">{t.label}</span>
                </button>
              {/each}
            </div>

            <div
              class={`preview-card variant-${appSettings.codeVariant} theme-${appSettings.codeTheme}`}
              style={`--cb-font-size: ${appSettings.codeFontSize}px;`}
            >
              {#if appSettings.codeVariant !== "minimal"}
                <div class="preview-header">
                  {#if appSettings.codeVariant === "terminal"}
                    <span class="term-dots" aria-hidden="true">
                      <span class="d-r"></span>
                      <span class="d-y"></span>
                      <span class="d-g"></span>
                    </span>
                  {/if}
                  <span class="preview-lang">
                    <LanguageIcon lang="typescript" size={14} />
                    TypeScript
                  </span>
                  <span class="preview-file">preview.ts</span>
                </div>
              {/if}
              <div
                class="preview-body"
                class:has-gutter={appSettings.codeLineNumbers && !appSettings.codeWrap}
              >
                {#if appSettings.codeLineNumbers && !appSettings.codeWrap}
                  <div class="preview-gutter" aria-hidden="true">
                    {#each { length: previewLines } as _, i}
                      <span>{i + 1}</span>
                    {/each}
                  </div>
                {/if}
                <pre
                  class="preview-code"
                  class:wrap={appSettings.codeWrap}
                >{#each previewTokens as tok}<span class="tok tok-{tok.kind}">{tok.text}</span>{/each}</pre>
              </div>
            </div>
          </section>

          <section class="section">
            <div class="section-head">
              <h3>Block style</h3>
            </div>
            <p class="section-desc">
              Blocks created with <code>/terminal</code> always keep their terminal look.
            </p>

            <div class="variant-grid">
              {#each CODE_VARIANTS as v (v.id)}
                <button
                  type="button"
                  class="variant-card"
                  class:selected={appSettings.codeVariant === v.id}
                  onclick={() => updateSettings({ codeVariant: v.id })}
                >
                  <span class={`mini-preview mini-${v.id}`} aria-hidden="true">
                    <span class="mp-bar"></span>
                    <span class="mp-line"></span>
                    <span class="mp-line short"></span>
                  </span>
                  <span class="variant-name">{v.label}</span>
                  <span class="variant-desc">{v.description}</span>
                </button>
              {/each}
            </div>
          </section>

          <section class="section">
            <div class="section-head">
              <h3>Display</h3>
            </div>
            <div class="setting-row">
              <div class="row-copy">
                <span class="row-title">Line numbers</span>
                <span class="row-desc">Show line numbers on the left (hidden when word wrap is on)</span>
              </div>
              <button
                type="button"
                class="switch-btn"
                class:on={appSettings.codeLineNumbers}
                aria-pressed={appSettings.codeLineNumbers}
                aria-label="Toggle line numbers"
                onclick={() =>
                  updateSettings({
                    codeLineNumbers: !appSettings.codeLineNumbers,
                  })}
              >
                <span class="switch-thumb"></span>
              </button>
            </div>

            <div class="setting-row">
              <div class="row-copy">
                <span class="row-title">Word wrap</span>
                <span class="row-desc">Wrap long lines instead of horizontal scroll</span>
              </div>
              <button
                type="button"
                class="switch-btn"
                class:on={appSettings.codeWrap}
                aria-pressed={appSettings.codeWrap}
                aria-label="Toggle word wrap"
                onclick={() =>
                  updateSettings({
                    codeWrap: !appSettings.codeWrap,
                  })}
              >
                <span class="switch-thumb"></span>
              </button>
            </div>

            <div class="setting-row">
              <div class="row-copy">
                <span class="row-title">Code font size</span>
                <span class="row-desc">Size of text inside code blocks</span>
              </div>
              <div class="segmented" role="group" aria-label="Code font size">
                {#each FONT_SIZES as size}
                  <button
                    type="button"
                    class="seg-btn"
                    class:active={appSettings.codeFontSize === size}
                    onclick={() => updateSettings({ codeFontSize: size })}
                  >
                    {size}px
                  </button>
                {/each}
              </div>
            </div>
          </section>

          <div class="footer-actions">
            <span class="persist-note">Saved automatically on this device</span>
            <button
              type="button"
              class="reset-btn"
              disabled={!isCodeModified}
              onclick={resetCodeSettings}
            >
              Reset defaults
            </button>
          </div>
        {:else if activeTab === "diagrams"}
          <div class="page-heading">
            <h2>Diagrams</h2>
            <p class="page-desc">
              Customize how Mermaid diagrams look and open across your spaces.
            </p>
          </div>
          <section class="section">
            <div class="section-head">
              <h3>Diagram theme</h3>
            </div>
            <p class="section-desc">
              Match your active code theme automatically, or pick a style below.
            </p>

            <div class="mmd-theme-grid">
              {#each MERMAID_THEME_MODES as mt (mt.id)}
                <button
                  type="button"
                  class="mmd-theme-card"
                  class:selected={appSettings.mermaidThemeMode === mt.id}
                  onclick={() => updateSettings({ mermaidThemeMode: mt.id })}
                >
                  <span
                    class="mmd-theme-dot"
                    style={`background: ${
                      mt.bg ??
                      CODE_THEMES.find((c) => c.id === appSettings.codeTheme)?.bg ??
                      "#141620"
                    }`}
                  ></span>
                  <span class="mmd-theme-copy">
                    <span class="mmd-theme-name">{mt.label}</span>
                    <span class="mmd-theme-desc">{mt.description}</span>
                  </span>
                </button>
              {/each}
            </div>

            <div
              class="mmd-live-preview"
              style={`background: ${mmdPreviewBg};`}
            >
              {#if mmdPreviewUrl}
                <img
                  class="mmd-live-img"
                  src={mmdPreviewUrl}
                  alt="Live Mermaid theme preview"
                  draggable="false"
                />
              {:else}
                <span class="mmd-live-loading">Rendering preview…</span>
              {/if}
            </div>
          </section>

          <section class="section">
            <div class="section-head">
              <h3>Layout and behavior</h3>
            </div>

            <div class="setting-row">
              <div class="row-copy">
                <span class="row-title">Edge curve</span>
                <span class="row-desc">Line style connecting nodes in flowcharts and graphs</span>
              </div>
              <div class="segmented" role="group" aria-label="Edge curve">
                {#each MERMAID_CURVES as c (c.id)}
                  <button
                    type="button"
                    class="seg-btn"
                    class:active={appSettings.mermaidCurve === c.id}
                    onclick={() => updateSettings({ mermaidCurve: c.id })}
                  >
                    {c.label}
                  </button>
                {/each}
              </div>
            </div>

            <div class="setting-row">
              <div class="row-copy">
                <span class="row-title">Crossing lines</span>
                <span class="row-desc">Choose how lines look when they cross each other</span>
              </div>
              <div class="segmented" role="group" aria-label="Crossing lines">
                {#each MERMAID_LINE_HOPS as lh (String(lh.id))}
                  <button
                    type="button"
                    class="seg-btn"
                    class:active={appSettings.mermaidLineHops === lh.id}
                    onclick={() => updateSettings({ mermaidLineHops: lh.id })}
                  >
                    {lh.label}
                  </button>
                {/each}
              </div>
            </div>

            <div class="setting-row">
              <div class="row-copy">
                <span class="row-title">Default inline view</span>
                <span class="row-desc">How diagram blocks open by default on a page</span>
              </div>
              <div class="segmented" role="group" aria-label="Default inline view">
                {#each DEFAULT_VIEWS as dv (dv.id)}
                  <button
                    type="button"
                    class="seg-btn"
                    class:active={appSettings.mermaidDefaultView === dv.id}
                    onclick={() => updateSettings({ mermaidDefaultView: dv.id })}
                  >
                    {dv.label}
                  </button>
                {/each}
              </div>
            </div>
          </section>

          <div class="footer-actions">
            <span class="persist-note">Saved automatically on this device · Editor panel width: {Math.round(appSettings.mermaidSplitPct)}%</span>
            <button
              type="button"
              class="reset-btn"
              disabled={!isDiagramsModified}
              onclick={resetDiagramSettings}
            >
              Reset defaults
            </button>
          </div>
        {:else if activeTab === "ai_apps"}
          <div class="page-heading">
            <h2>AI apps &amp; MCP</h2>
            <p class="page-desc">
              Use your spaces in the AI app you choose. karsabase stays on this computer; you decide which spaces each app can use.
            </p>
          </div>

          {#if apiKeyError}
            <div class="api-error">{apiKeyError}</div>
          {/if}

          {#if agentNotice}
            <div class="agent-notice">{agentNotice}</div>
          {/if}

          {#if apiKeysLoading && agents.length === 0}
            <div class="keys-empty">Checking apps on this computer...</div>
          {:else}
            {#if connectedAgents.length > 0}
              <section class="section agent-group">
                <div class="section-head">
                  <h3>Connected</h3>
                </div>
                <div class="agent-card-list">
                  {#each connectedAgents as ag (ag.id)}
                    {@const latestKey = findLatestKeyForAgent(ag.name)}
                    <div class="agent-row-card">
                      <div class="agent-row-left">
                        <span class="agent-avatar" aria-hidden="true">
                          <AiAppIcon appId={ag.id} size={20} />
                        </span>
                        <div class="agent-row-copy">
                          <div class="agent-row-name">{ag.name}</div>
                          <div class="agent-row-status">
                            <span class="api-dot on"></span>
                            <span>
                              Connected{#if latestKey?.last_used_at} · Last used {formatRelativeDate(latestKey.last_used_at)}{/if}
                            </span>
                          </div>
                        </div>
                      </div>
                      <button
                        type="button"
                        class="secondary-btn"
                        disabled={agentBusyId === ag.id}
                        onclick={() => openAgentDialog(ag)}
                      >
                        Manage
                      </button>
                    </div>
                  {/each}
                </div>
              </section>
            {/if}

            {#if localAgents.length > 0}
              <section class="section agent-group">
                <div class="section-head">
                  <h3>On this computer</h3>
                </div>
                <div class="agent-card-list">
                  {#each localAgents as ag (ag.id)}
                    <div class="agent-row-card">
                      <div class="agent-row-left">
                        <span class="agent-avatar" aria-hidden="true">
                          <AiAppIcon appId={ag.id} size={20} />
                        </span>
                        <div class="agent-row-copy">
                          <div class="agent-row-name">{ag.name}</div>
                        </div>
                      </div>
                      {#if ag.supports_auto_connect}
                        <button
                          type="button"
                          class="primary-btn"
                          disabled={agentBusyId === ag.id}
                          onclick={() => openAgentDialog(ag)}
                        >
                          Connect
                        </button>
                      {:else}
                        <button
                          type="button"
                          class="secondary-btn"
                          onclick={() => (manualSetupAgent = ag)}
                        >
                          Set up manually
                        </button>
                      {/if}
                    </div>
                  {/each}
                </div>
              </section>
            {/if}

            <section class="section agent-group">
              <div class="section-head">
                <h3>Other apps</h3>
              </div>
              <div class="agent-search-wrap">
                <Icon name="search" size={14} />
                <input
                  type="text"
                  class="agent-search-input"
                  placeholder="Search apps"
                  bind:value={agentSearch}
                />
              </div>
              {#if otherAgents.length === 0}
                <div class="keys-empty">No matching apps found.</div>
              {:else}
                <div class="other-apps-list">
                  {#each otherAgents as ag (ag.id)}
                    <div class="other-app-row">
                      <div class="agent-row-left">
                        <span class="agent-avatar muted" aria-hidden="true">
                          <AiAppIcon appId={ag.id} size={20} />
                        </span>
                        <div class="agent-row-copy">
                          <div class="agent-row-name">{ag.name}</div>
                          <div class="agent-row-sub">Not on this computer</div>
                        </div>
                      </div>
                      <div class="other-app-actions">
                        <button
                          type="button"
                          class="ghost-btn"
                          onclick={() => openExternalUrl(ag.download_url)}
                        >
                          Get app
                        </button>
                        <button
                          type="button"
                          class="secondary-btn"
                          onclick={() => (manualSetupAgent = ag)}
                        >
                          Set up manually
                        </button>
                      </div>
                    </div>
                  {/each}
                </div>
              {/if}
            </section>
          {/if}

          {#if activeAgentDialog}
            {@const dlg = activeAgentDialog}
            <div class="agent-modal-backdrop" role="presentation" onclick={() => (activeAgentDialog = null)}>
              <!-- svelte-ignore a11y_click_events_have_key_events -->
              <div
                class="agent-modal"
                role="dialog"
                aria-modal="true"
                aria-label={dlg.connected ? `Manage ${dlg.name}` : `Connect ${dlg.name}`}
                tabindex="-1"
                onclick={(e) => e.stopPropagation()}
              >
                <div class="agent-modal-head">
                  <h3>{dlg.connected ? `Manage ${dlg.name}` : `Connect ${dlg.name}`}</h3>
                  <button
                    type="button"
                    class="icon-close-btn"
                    aria-label="Close"
                    onclick={() => (activeAgentDialog = null)}
                  >
                    <Icon name="x" size={16} />
                  </button>
                </div>
                <p class="agent-modal-desc">
                  Choose which spaces {dlg.name} can access.
                </p>

                <div class="field-group">
                  <div class="field-label-text">Spaces</div>
                  <div class="space-check-list">
                    {#each spaces as sp (sp.id)}
                      <label class="space-check-item" class:disabled={agentDialogAllowAll}>
                        <input
                          type="checkbox"
                          disabled={agentDialogAllowAll}
                          checked={agentDialogAllowAll || agentDialogSpaceIds.includes(sp.id)}
                          onchange={() => toggleAgentDialogSpace(sp.id)}
                        />
                        <span>{sp.name}</span>
                      </label>
                    {/each}
                    <label class="space-check-item allow-all">
                      <input type="checkbox" bind:checked={agentDialogAllowAll} />
                      <span>All spaces (including future spaces)</span>
                    </label>
                  </div>
                </div>

                <label class="field-label" style="margin-top: 12px;">
                  <span>Access</span>
                  <select class="select-input" bind:value={agentDialogAccess}>
                    <option value="read_write">Read and write</option>
                    <option value="read">Read only</option>
                  </select>
                </label>
                <p class="agent-modal-desc" style="margin-top: 6px; margin-bottom: 0; font-size: 12px;">
                  {agentDialogAccess === "read_write"
                    ? "Can view, search, create, and edit notes in allowed spaces."
                    : "Can view and search notes without making changes."}
                </p>

                <div class="agent-modal-footer">
                  {#if dlg.connected}
                    <button
                      type="button"
                      class="ghost-btn danger"
                      disabled={agentBusyId === dlg.id}
                      onclick={() => void handleDisconnectAgent(dlg)}
                    >
                      Disconnect
                    </button>
                  {:else}
                    <span></span>
                  {/if}
                  <div class="agent-modal-footer-right">
                    <button
                      type="button"
                      class="ghost-btn"
                      onclick={() => (activeAgentDialog = null)}
                    >
                      Cancel
                    </button>
                    <button
                      type="button"
                      class="primary-btn"
                      disabled={agentBusyId === dlg.id}
                      onclick={() => void handleSaveAgentDialog()}
                    >
                      {agentBusyId === dlg.id
                        ? "Saving..."
                        : dlg.connected
                          ? "Save changes"
                          : "Connect"}
                    </button>
                  </div>
                </div>
              </div>
            </div>
          {/if}

          {#if manualSetupAgent}
            {@const ag = manualSetupAgent}
            <div class="agent-modal-backdrop" role="presentation" onclick={() => (manualSetupAgent = null)}>
              <!-- svelte-ignore a11y_click_events_have_key_events -->
              <div
                class="agent-modal"
                role="dialog"
                aria-modal="true"
                aria-label={`Set up ${ag.name} manually`}
                tabindex="-1"
                onclick={(e) => e.stopPropagation()}
              >
                <div class="agent-modal-head">
                  <h3>Set up {ag.name} manually</h3>
                  <button
                    type="button"
                    class="icon-close-btn"
                    aria-label="Close"
                    onclick={() => (manualSetupAgent = null)}
                  >
                    <Icon name="x" size={16} />
                  </button>
                </div>
                <p class="agent-modal-desc">
                  1. Create a key in <strong>Local API</strong>.<br />
                  2. Paste this config into {ag.name}.<br />
                  3. Replace <code>&lt;YOUR_API_KEY&gt;</code> with your key.
                </p>
                <pre class="manual-snippet">{buildManualConfigSnippet(ag)}</pre>
                <div class="agent-modal-footer">
                  <button
                    type="button"
                    class="ghost-btn"
                    onclick={() => {
                      manualSetupAgent = null;
                      activeTab = "local_api";
                    }}
                  >
                    Open Local API
                  </button>
                  <div class="agent-modal-footer-right">
                    <button
                      type="button"
                      class="secondary-btn"
                      onclick={() => void copyText(buildManualConfigSnippet(ag), "manual")}
                    >
                      {copiedHint === "manual" ? "Copied" : "Copy"}
                    </button>
                    <button
                      type="button"
                      class="primary-btn"
                      onclick={() => (manualSetupAgent = null)}
                    >
                      Done
                    </button>
                  </div>
                </div>
              </div>
            </div>
          {/if}
        {:else if activeTab === "local_api"}
          <div class="page-heading page-heading-row">
            <div>
              <h2>Local API</h2>
              <p class="page-desc">
                Create keys to let apps on this computer access selected spaces.
              </p>
            </div>
            <button type="button" class="primary-btn" onclick={openCreateKeyForm}>
              New API key
            </button>
          </div>

          <section class="section">
            <div class="api-status-bar">
              <div class="api-addr-group">
                <span class="api-addr-label">API address</span>
                <span class="api-dot" class:on={localApiStatus.enabled}></span>
                {#if editingPort}
                  <span class="api-addr-prefix">127.0.0.1:</span>
                  <input
                    type="number"
                    class="api-port-input"
                    min="1024"
                    max="65535"
                    bind:value={portDraft}
                    onkeydown={(e) => {
                      if (e.key === "Enter") void savePort();
                      if (e.key === "Escape") cancelEditPort();
                    }}
                  />
                  <button
                    type="button"
                    class="secondary-btn compact"
                    disabled={togglingLocalApi}
                    onclick={() => void savePort()}
                  >
                    Save
                  </button>
                  <button
                    type="button"
                    class="ghost-btn compact"
                    onclick={cancelEditPort}
                  >
                    Cancel
                  </button>
                {:else}
                  <code class="api-addr-value">{localApiStatus.address}</code>
                  <button
                    type="button"
                    class="secondary-btn compact"
                    title="Only change this if another app uses the same port"
                    onclick={startEditPort}
                  >
                    Change
                  </button>
                {/if}
              </div>
              <button
                type="button"
                class="api-toggle-wrap"
                disabled={togglingLocalApi}
                onclick={() => void handleToggleLocalApi()}
              >
                <span class="api-toggle-text">{localApiStatus.enabled ? "Enabled" : "Disabled"}</span>
                <span class="api-switch" class:on={localApiStatus.enabled}>
                  <span class="api-switch-thumb"></span>
                </span>
              </button>
            </div>

            <div class="agent-connect-card">
              <div class="agent-connect-copy">
                <div class="agent-connect-title">Let AI agents connect</div>
                <div class="agent-connect-desc">
                  Codex, Gemini CLI, Claude Code, and other agents can connect on their own. Paste this prompt into the agent: karsabase will ask you which spaces it may use and show a code to enter in the agent.
                </div>
              </div>
              <div class="agent-connect-actions">
                <button
                  type="button"
                  class="secondary-btn"
                  onclick={() => void copyText(buildAgentPrompt(), "prompt")}
                >
                  {copiedHint === "prompt" ? "Copied" : "Copy prompt"}
                </button>
              </div>
            </div>

            {#if localApiStatus.pending_pairings.length > 0}
              <div class="pairing-requests-list">
                {#each localApiStatus.pending_pairings as p (p.id)}
                  {@const sel = pairingSelections[p.id] ?? { allowAll: false, spaceIds: [], access: "read" }}
                  <div class="pairing-card">
                    <div class="pairing-head">
                      <div>
                        <div class="pairing-title">Pairing request: {p.app_name}</div>
                        <div class="pairing-sub">Enter this code in the agent after choosing which spaces it may use.</div>
                      </div>
                      <div class="pairing-code-pill">{p.code}</div>
                    </div>
                    <div class="space-check-list">
                      {#each spaces as sp (sp.id)}
                        <label class="space-check-item" class:disabled={sel.allowAll}>
                          <input
                            type="checkbox"
                            disabled={sel.allowAll}
                            checked={sel.allowAll || sel.spaceIds.includes(sp.id)}
                            onchange={() => togglePairingSpace(p.id, sp.id)}
                          />
                          <span>{sp.name}</span>
                        </label>
                      {/each}
                      <label class="space-check-item allow-all">
                        <input
                          type="checkbox"
                          checked={sel.allowAll}
                          onchange={(e) =>
                            updatePairingField(p.id, {
                              allowAll: (e.currentTarget as HTMLInputElement).checked,
                            })}
                        />
                        <span>All spaces (including future spaces)</span>
                      </label>
                    </div>
                    <div class="pairing-footer">
                      <select
                        class="select-input pairing-select"
                        value={sel.access}
                        onchange={(e) =>
                          updatePairingField(p.id, {
                            access: (e.currentTarget as HTMLSelectElement).value as "read" | "read_write",
                          })}
                      >
                        <option value="read">Read only</option>
                        <option value="read_write">Read and write</option>
                      </select>
                      <div class="pairing-btns">
                        <button
                          type="button"
                          class="ghost-btn danger"
                          onclick={() => void handleRejectPairing(p.id)}
                        >
                          Reject
                        </button>
                        <button
                          type="button"
                          class="primary-btn"
                          onclick={() => void handleApprovePairing(p)}
                        >
                          Approve
                        </button>
                      </div>
                    </div>
                  </div>
                {/each}
              </div>
            {/if}

            {#if apiKeyError}
              <div class="api-error">{apiKeyError}</div>
            {/if}

            {#if revealedPlaintext}
              <div class="key-reveal-banner">
                <div class="key-reveal-head">
                  <strong>Save key for “{revealedKeyName}”</strong>
                  <span>Shown only once. Copy and store it somewhere safe.</span>
                </div>
                <div class="key-reveal-row">
                  <code class="key-reveal-code">{revealedPlaintext}</code>
                  <button
                    type="button"
                    class="secondary-btn"
                    onclick={() => void copyText(revealedPlaintext!, "reveal")}
                  >
                    {copiedHint === "reveal" ? "Copied" : "Copy"}
                  </button>
                  <button
                    type="button"
                    class="ghost-btn"
                    onclick={() => (revealedPlaintext = null)}
                  >
                    Done
                  </button>
                </div>
              </div>
            {/if}

            {#if showCreateKeyForm}
              <div class="create-key-panel">
                <div class="create-key-title">Create API key</div>
                <label class="field-label">
                  <span>Name</span>
                  <input
                    type="text"
                    class="text-input"
                    placeholder="e.g. Claude Code, Antigravity"
                    bind:value={newKeyName}
                  />
                </label>

                <div class="field-group">
                  <div class="field-label-text">Spaces</div>
                  <div class="space-check-list">
                    {#each spaces as sp (sp.id)}
                      <label class="space-check-item" class:disabled={newKeyAllowAll}>
                        <input
                          type="checkbox"
                          disabled={newKeyAllowAll}
                          checked={newKeyAllowAll || newKeySpaceIds.includes(sp.id)}
                          onchange={() => toggleNewKeySpace(sp.id)}
                        />
                        <span>{sp.name}</span>
                      </label>
                    {/each}
                    <label class="space-check-item allow-all">
                      <input type="checkbox" bind:checked={newKeyAllowAll} />
                      <span>All spaces (including future spaces)</span>
                    </label>
                  </div>
                </div>

                <div class="form-row-2">
                  <label class="field-label">
                    <span>Access</span>
                    <select class="select-input" bind:value={newKeyAccess}>
                      <option value="read">Read only</option>
                      <option value="read_write">Read and write</option>
                    </select>
                  </label>
                  <label class="field-label">
                    <span>Expires</span>
                    <select
                      class="select-input"
                      value={newKeyExpiresDays === null ? "never" : String(newKeyExpiresDays)}
                      onchange={(e) => {
                        const v = (e.currentTarget as HTMLSelectElement).value;
                        newKeyExpiresDays = v === "never" ? null : Number(v);
                      }}
                    >
                      <option value="never">Never</option>
                      <option value="7">7 days</option>
                      <option value="30">30 days</option>
                      <option value="90">90 days</option>
                    </select>
                  </label>
                </div>

                <div class="create-key-actions">
                  <button
                    type="button"
                    class="ghost-btn"
                    onclick={() => (showCreateKeyForm = false)}
                  >
                    Cancel
                  </button>
                  <button
                    type="button"
                    class="primary-btn"
                    disabled={creatingKey}
                    onclick={() => void handleCreateKey()}
                  >
                    {creatingKey ? "Creating..." : "Create key"}
                  </button>
                </div>
              </div>
            {/if}

            <div class="keys-table-wrap">
              {#if apiKeysLoading}
                <div class="keys-empty">Loading keys...</div>
              {:else if apiKeys.length === 0}
                <div class="keys-empty">
                  No API keys yet. Create one to connect an app or script.
                </div>
              {:else}
                <div class="keys-table-header">
                  <span>Name</span>
                  <span>Key</span>
                  <span>Created</span>
                  <span>Last used</span>
                  <span>Expires</span>
                  <span>Access</span>
                  <span></span>
                </div>
                {#each apiKeys as k (k.id)}
                  {@const expired = isKeyExpired(k)}
                  {@const revoked = k.revoked_at !== null}
                  <div class="keys-table-row" class:inactive={revoked || expired}>
                    <div class="kt-name-cell">
                      <span class="key-name">{k.name}</span>
                      {#if revoked}
                        <span class="status-badge revoked">Revoked</span>
                      {:else if expired}
                        <span class="status-badge expired">Expired</span>
                      {/if}
                    </div>
                    <code class="kt-key-cell">{k.key_prefix}</code>
                    <span class="kt-date-cell">{formatEpochDate(k.created_at)}</span>
                    <span class="kt-date-cell">{formatRelativeDate(k.last_used_at)}</span>
                    <span class="kt-date-cell">{formatEpochDate(k.expires_at)}</span>
                    <div class="kt-access-cell">
                      <div class="key-access-label">
                        {k.access === "read_write" ? "Read and write" : "Read only"}
                      </div>
                      <div class="key-scope-label">{formatSpaceScope(k.allowed_space_ids)}</div>
                    </div>
                    <div class="kt-menu-cell">
                      <button
                        type="button"
                        class="key-more-btn"
                        aria-label={`Actions for ${k.name}`}
                        onclick={() => (openKeyMenuId = openKeyMenuId === k.id ? null : k.id)}
                      >
                        <Icon name="more" size={16} />
                      </button>
                      {#if openKeyMenuId === k.id}
                        <div class="key-menu-popover">
                          {#if !revoked}
                            <button
                              type="button"
                              class="key-menu-item"
                              title="Stops access immediately while keeping key history"
                              onclick={() => {
                                openKeyMenuId = null;
                                void handleRevokeKey(k.id);
                              }}
                            >
                              Revoke key
                            </button>
                          {/if}
                          <button
                            type="button"
                            class="key-menu-item danger"
                            title="Permanently removes this key record"
                            onclick={() => {
                              openKeyMenuId = null;
                              void handleDeleteKey(k.id);
                            }}
                          >
                            Delete
                          </button>
                        </div>
                      {/if}
                    </div>
                  </div>
                {/each}
              {/if}
            </div>

            <div class="audit-panel">
              <div class="audit-panel-head">
                <div>
                  <div class="audit-panel-title">Security audit log</div>
                  <div class="audit-panel-desc">
                    Recent agent, API, and pairing activity. Secrets are never stored.
                  </div>
                </div>
                <div class="audit-panel-actions">
                  <button
                    type="button"
                    class="secondary-btn compact"
                    disabled={auditLogLoading}
                    onclick={() => void loadAuditLog(true)}
                  >
                    {auditLogLoading ? "Refreshing..." : "Refresh"}
                  </button>
                  <button
                    type="button"
                    class="secondary-btn compact"
                    onclick={() => void handleExportAuditLog("json")}
                  >
                    Export JSON
                  </button>
                  <button
                    type="button"
                    class="secondary-btn compact"
                    onclick={() => void handleExportAuditLog("csv")}
                  >
                    Export CSV
                  </button>
                  <button
                    type="button"
                    class="ghost-btn compact"
                    disabled={auditLog.length === 0}
                    onclick={() => void handleClearAuditLog()}
                  >
                    Clear
                  </button>
                </div>
              </div>
              <div class="audit-toolbar">
                <select
                  class="select-input audit-filter-select"
                  value={auditActionFilter}
                  aria-label="Filter audit log by action"
                  onchange={(e) => {
                    auditActionFilter = (e.currentTarget as HTMLSelectElement).value;
                    void loadAuditLog(true);
                  }}
                >
                  <option value="">All actions</option>
                  <option value="auth.">Auth failures</option>
                  <option value="pairing.">Pairing</option>
                  <option value="apikey.">API keys</option>
                  <option value="agent.">Agent connections</option>
                  <option value="local_api.">Local API</option>
                  <option value="doc.">Documents</option>
                  <option value="board.">Boards</option>
                  <option value="object.">Object deletes</option>
                </select>
                <select
                  class="select-input audit-filter-select"
                  value={auditResultFilter}
                  aria-label="Filter audit log by result"
                  onchange={(e) => {
                    auditResultFilter = (e.currentTarget as HTMLSelectElement).value;
                    void loadAuditLog(true);
                  }}
                >
                  <option value="">All results</option>
                  <option value="ok">ok</option>
                  <option value="denied">denied</option>
                  <option value="error">error</option>
                </select>
              </div>
              {#if auditLogError}
                <div class="api-error">{auditLogError}</div>
              {/if}
              {#if auditLog.length === 0}
                <div class="keys-empty">No audit entries yet.</div>
              {:else}
                <div class="audit-list">
                  {#each auditLog as entry (entry.id)}
                    {@const reason = formatAuditDetail(entry)}
                    <div class="audit-row">
                      <span class="audit-time">{formatAuditTime(entry.ts)}</span>
                      <span class="audit-actor">
                        {entry.actor_name || entry.actor_kind}
                      </span>
                      <code class="audit-action">{entry.action}</code>
                      <span
                        class="audit-result"
                        class:ok={entry.result === "ok"}
                        class:denied={entry.result === "denied"}
                        class:error={entry.result === "error"}
                      >
                        {entry.result}
                      </span>
                      <span class="audit-target" title={reason}>
                        {entry.object_id ?? entry.space_id ?? "—"}{#if reason}
                          · {reason}{/if}
                      </span>
                    </div>
                  {/each}
                </div>
                {#if auditHasMore}
                  <div class="audit-footer">
                    <button
                      type="button"
                      class="secondary-btn compact"
                      disabled={auditLoadingMore}
                      onclick={() => void loadAuditLog(false)}
                    >
                      {auditLoadingMore ? "Loading..." : "Load more"}
                    </button>
                  </div>
                {/if}
              {/if}
            </div>
          </section>
        {:else}
          <div class="page-heading">
            <h2>Shortcuts</h2>
            <p class="page-desc">
              Navigate, write, and configure karsabase without leaving the keyboard.
            </p>
          </div>
          <section class="section">
            <div class="shortcut-list">
              {#each SHORTCUTS as sc (sc.label)}
                <div class="shortcut-row">
                  <span class="sc-label">{sc.label}</span>
                  <span class="sc-keys">
                    {#each sc.keys as k}
                      <kbd>{k}</kbd>
                    {/each}
                  </span>
                </div>
              {/each}
            </div>
          </section>
        {/if}
      </div>
    </main>
  </div>
</div>

<style>
  .settings-window {
    position: fixed;
    inset: 0;
    z-index: 96;
    background: var(--bg-frame);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .settings-titlebar {
    height: 42px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: var(--bg-frame);
    user-select: none;
    -webkit-user-select: none;
  }

  .tb-brand {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 100%;
    padding: 0 12px;
  }

  .tb-back-btn {
    width: 28px;
    height: 28px;
    border-radius: var(--radius-sm);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
  }

  .tb-back-btn:hover {
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-primary);
  }

  .tb-app-name {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
    letter-spacing: -0.01em;
  }

  .tb-right {
    display: flex;
    align-items: center;
    height: 100%;
  }

  .win-controls {
    display: flex;
    align-items: stretch;
    height: 100%;
  }

  .win-btn {
    width: 44px;
    height: 42px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
    border-radius: 0;
  }

  .win-btn:hover {
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-primary);
  }

  .win-close-btn:hover {
    background: #c42b1c;
    color: #ffffff;
  }

  .tb-close-fallback {
    width: 28px;
    height: 28px;
    margin-right: 10px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: var(--radius-sm);
    color: var(--text-secondary);
  }

  .tb-close-fallback:hover {
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-primary);
  }

  .settings-body {
    flex: 1;
    min-height: 0;
    display: flex;
    background: var(--bg-frame);
    padding: 0 8px 8px 8px;
    gap: 8px;
    overflow: hidden;
  }

  .settings-sidebar {
    width: 248px;
    flex-shrink: 0;
    background: transparent;
    display: flex;
    flex-direction: column;
    padding: 10px 4px 6px 4px;
    overflow-y: auto;
  }

  .space-card-btn {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 8px 10px;
    margin-bottom: 16px;
    border-radius: var(--radius-md);
    background: rgba(var(--ink-rgb), 0.04);
    border: 1px solid var(--border-subtle);
    text-align: left;
  }

  .space-card-btn:hover {
    background: rgba(var(--ink-rgb), 0.075);
  }

  .space-card-btn.active {
    background: rgba(var(--ink-rgb), 0.09);
    border-color: var(--border-strong);
  }

  .space-avatar-sm {
    width: 28px;
    height: 28px;
    border-radius: 999px;
    background: var(--bg-surface-hover);
    color: var(--text-primary);
    font-size: 13px;
    font-weight: 600;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .space-card-name {
    font-size: 15px;
    font-weight: 700;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .profile-card-meta {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-width: 0;
    text-align: left;
    line-height: 1.25;
  }

  .profile-card-chevron {
    color: var(--text-muted);
    display: inline-flex;
    flex-shrink: 0;
  }

  .space-card-sub {
    font-size: 11px;
    font-weight: 500;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .nav-space-badge {
    width: 19px;
    height: 19px;
    border-radius: 5px;
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-primary);
    font-size: 10.5px;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .nav-space-badge.current {
    background: rgba(59, 130, 246, 0.16);
    color: var(--accent-blue);
  }

  .nav-space-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .nav-active-dot {
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background: var(--accent-blue);
    flex-shrink: 0;
  }

  .identity-card {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 16px 18px;
    border-radius: 12px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-card);
  }

  .identity-avatar {
    width: 54px;
    height: 54px;
    background: var(--bg-surface-hover);
    border: 1px solid var(--border-subtle);
    color: var(--text-primary);
    font-size: 22px;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .identity-avatar.round {
    border-radius: 999px;
  }

  .identity-avatar.square {
    border-radius: 12px;
  }

  .identity-info {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .identity-name-row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .identity-name {
    font-size: 18px;
    font-weight: 700;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .identity-sub {
    font-size: 13px;
    color: var(--text-secondary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .status-pill {
    font-size: 11px;
    font-weight: 600;
    padding: 2px 8px;
    border-radius: 999px;
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-secondary);
    flex-shrink: 0;
  }

  .status-pill.active {
    background: rgba(59, 130, 246, 0.14);
    color: var(--accent-blue);
  }

  .profile-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
    padding: 16px;
    border-radius: 12px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-card);
  }

  @media (max-width: 640px) {
    .profile-grid {
      grid-template-columns: 1fr;
    }
  }

  .profile-field {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .profile-field-label {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text-secondary);
  }

  .profile-input {
    width: 100%;
    padding: 9px 12px;
    border-radius: 8px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-input);
    color: var(--text-primary);
    font: inherit;
    font-size: 14px;
  }

  .profile-input:focus {
    outline: none;
    border-color: var(--accent-blue);
  }

  .kv-card {
    display: flex;
    flex-direction: column;
    border-radius: 12px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-card);
    overflow: hidden;
  }

  .kv-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 12px 16px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .kv-row:last-child {
    border-bottom: none;
  }

  .kv-label {
    font-size: 13px;
    font-weight: 500;
    color: var(--text-secondary);
    flex-shrink: 0;
  }

  .kv-value {
    font-size: 13.5px;
    font-weight: 500;
    color: var(--text-primary);
    text-align: right;
  }

  .kv-value-row {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .kv-code {
    font-family: var(--font-mono);
    font-size: 12px;
    color: var(--text-primary);
    background: rgba(var(--ink-rgb), 0.06);
    padding: 3px 7px;
    border-radius: 6px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .kv-note {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    color: var(--text-secondary);
    padding: 2px 2px 0;
  }

  .quick-links-row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .settings-nav {
    display: flex;
    flex-direction: column;
    gap: 12px;
    flex: 1;
  }

  .nav-group {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .nav-group-label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 11.5px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--text-muted);
    padding: 0 10px 2px;
  }

  .nav-group-count {
    font-size: 10.5px;
    font-weight: 600;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 5px 10px;
    border-radius: 7px;
    font-size: 14.5px;
    font-weight: 500;
    line-height: 1.35;
    color: var(--text-primary);
    opacity: 0.78;
    text-align: left;
  }

  .nav-item:hover {
    background: rgba(var(--ink-rgb), 0.055);
    color: var(--text-primary);
    opacity: 1;
  }

  .nav-item.active {
    background: rgba(var(--ink-rgb), 0.09);
    color: var(--text-primary);
    opacity: 1;
    font-weight: 600;
  }

  .nav-badge {
    margin-left: auto;
    min-width: 18px;
    height: 18px;
    padding: 0 5px;
    border-radius: 999px;
    background: rgba(59, 130, 246, 0.25);
    color: #93c5fd;
    font-size: 11px;
    font-weight: 600;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .sidebar-footer {
    margin-top: 12px;
    padding-top: 8px;
    border-top: 1px solid var(--border-subtle);
  }

  .footer-back-btn {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 7px 10px;
    border-radius: 8px;
    font-size: 13px;
    color: var(--text-secondary);
    text-align: left;
  }

  .footer-back-btn:hover {
    background: rgba(var(--ink-rgb), 0.055);
    color: var(--text-primary);
  }

  .footer-kbd {
    margin-left: auto;
    font-size: 10px;
    padding: 1px 5px;
    background: rgba(var(--ink-rgb), 0.06);
    border-color: var(--border-subtle);
    color: var(--text-muted);
  }

  .settings-main {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    background: var(--bg-canvas);
    border-radius: var(--radius-panel);
    border: 1px solid rgba(var(--ink-rgb), 0.08);
    box-shadow: 0 8px 28px rgba(0, 0, 0, 0.42);
    display: flex;
    justify-content: center;
    padding: 40px 36px 64px;
  }

  .settings-page {
    width: 100%;
    max-width: 680px;
    display: flex;
    flex-direction: column;
    gap: 24px;
  }

  .page-heading {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-bottom: 12px;
    border-bottom: 1px solid rgba(var(--ink-rgb), 0.06);
  }

  .page-heading-row {
    flex-direction: row;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
  }

  .page-heading h2 {
    margin: 0;
    font-size: 24px;
    font-weight: 700;
    letter-spacing: -0.015em;
    color: var(--text-primary);
  }

  .page-desc {
    margin: 0;
    font-size: 15px;
    color: var(--text-secondary);
    line-height: 1.5;
  }

  .page-desc code {
    font-family: var(--font-mono);
    font-size: 11.5px;
    padding: 1px 5px;
    border-radius: 4px;
    background: rgba(var(--ink-rgb), 0.07);
    color: var(--text-primary);
  }

  /* Anytype-style Space Overview page */
  .space-hero {
    display: flex;
    justify-content: center;
    padding: 12px 0 8px;
  }

  .space-avatar-lg {
    width: 108px;
    height: 108px;
    border-radius: 999px;
    background: var(--bg-surface-hover);
    color: #b4b5ba;
    font-size: 46px;
    font-weight: 600;
    display: flex;
    align-items: center;
    justify-content: center;
    user-select: none;
  }

  .space-section {
    gap: 10px;
  }

  .info-field {
    width: 100%;
    padding: 11px 14px;
    border-radius: 9px;
    background: rgba(var(--ink-rgb), 0.05);
    color: var(--text-primary);
    font-size: 13.5px;
    line-height: 1.4;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .info-field.muted {
    color: var(--text-secondary);
    font-size: 13px;
  }

  .info-field-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 7px 7px 14px;
    border-radius: 9px;
    background: rgba(var(--ink-rgb), 0.035);
    border: 1px solid rgba(var(--ink-rgb), 0.045);
  }

  .info-field-code {
    flex: 1;
    min-width: 0;
    font-family: var(--font-mono);
    font-size: 12.5px;
    color: var(--text-secondary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .copy-id-btn {
    height: 28px;
    padding: 0 11px;
    border-radius: 6px;
    font-size: 12px;
    font-weight: 500;
    color: var(--text-secondary);
    background: rgba(var(--ink-rgb), 0.06);
    flex-shrink: 0;
  }

  .copy-id-btn:hover {
    background: rgba(var(--ink-rgb), 0.11);
    color: var(--text-primary);
  }

  .overview-card {
    margin-top: 4px;
    padding: 36px 28px;
    border-radius: 14px;
    border: 1px solid rgba(var(--ink-rgb), 0.07);
    background: rgba(var(--ink-rgb), 0.015);
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 10px;
  }

  .overview-title {
    font-size: 15px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .overview-desc {
    max-width: 420px;
    font-size: 13px;
    color: var(--text-secondary);
    line-height: 1.5;
  }

  .overview-actions {
    margin-top: 10px;
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 8px;
  }

  .pill-btn {
    height: 36px;
    padding: 0 18px;
    border-radius: 999px;
    border: 1px solid rgba(var(--ink-rgb), 0.12);
    background: rgba(var(--ink-rgb), 0.02);
    font-size: 13px;
    font-weight: 500;
    color: var(--text-primary);
  }

  .pill-btn:hover {
    background: rgba(var(--ink-rgb), 0.07);
    border-color: rgba(var(--ink-rgb), 0.2);
  }

  .section {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .section-head {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  h3 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .section-desc code {
    font-family: var(--font-mono);
    font-size: 12.5px;
    padding: 1px 4px;
    border-radius: 4px;
    background: rgba(var(--ink-rgb), 0.07);
    color: var(--text-primary);
  }

  .section-desc {
    margin: 0;
    font-size: 14px;
    color: var(--text-secondary);
    line-height: 1.5;
  }

  .theme-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(112px, 1fr));
    gap: 7px;
  }

  .theme-card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 7px;
    border-radius: 8px;
    border: 1px solid rgba(var(--ink-rgb), 0.08);
    background: rgba(var(--ink-rgb), 0.025);
    text-align: left;
  }

  .theme-card:hover {
    background: rgba(var(--ink-rgb), 0.06);
  }

  .theme-card.selected {
    border-color: var(--accent-blue);
    background: rgba(59, 130, 246, 0.12);
  }

  .theme-swatch-box {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    height: 28px;
    border-radius: 5px;
    border: 1px solid rgba(var(--ink-rgb), 0.1);
  }

  .sw-dot {
    width: 8px;
    height: 8px;
    border-radius: 999px;
  }

  .theme-label {
    font-size: 11.5px;
    font-weight: 500;
    color: var(--text-primary);
  }

  /* Live Preview */
  .preview-card {
    --cb-bg: #141620;
    --cb-header: #1a1d2a;
    --cb-fg: #c8d3f5;
    --cb-gutter: #4b5575;
    --tok-keyword: #bb9af7;
    --tok-string: #9ece6a;
    --tok-comment: #636da6;
    --tok-number: #ff9e64;
    --tok-fn: #7aa2f7;
    --tok-type: #2ac3de;
    --tok-prop: #7dcfff;
    --tok-operator: #89ddff;
    --tok-punct: #8994b8;
    --tok-builtin: #ff9e64;

    margin-top: 4px;
    border-radius: 9px;
    background: var(--cb-bg);
    border: 1px solid rgba(var(--ink-rgb), 0.09);
    overflow: hidden;
  }

  .preview-card.theme-one-dark {
    --cb-bg: #1e2127;
    --cb-header: #252932;
    --cb-fg: #abb2bf;
    --cb-gutter: #5c6370;
    --tok-keyword: #c678dd;
    --tok-string: #98c379;
    --tok-comment: #6c7380;
    --tok-number: #d19a66;
    --tok-fn: #61afef;
    --tok-type: #e5c07b;
    --tok-prop: #e06c75;
    --tok-operator: #56b6c2;
    --tok-punct: #8a919e;
    --tok-builtin: #56b6c2;
  }

  .preview-card.theme-github-dark {
    --cb-bg: #12161c;
    --cb-header: #191e26;
    --cb-fg: #e6edf3;
    --cb-gutter: #59636e;
    --tok-keyword: #ff7b72;
    --tok-string: #a5d6ff;
    --tok-comment: #8b949e;
    --tok-number: #79c0ff;
    --tok-fn: #d2a8ff;
    --tok-type: #ffa657;
    --tok-prop: #79c0ff;
    --tok-operator: #ff7b72;
    --tok-punct: #9ea7b3;
    --tok-builtin: #ffa657;
  }

  .preview-card.theme-monokai {
    --cb-bg: #1d1c19;
    --cb-header: #262420;
    --cb-fg: #f8f8f2;
    --cb-gutter: #6d6a5e;
    --tok-keyword: #f92672;
    --tok-string: #e6db74;
    --tok-comment: #88846f;
    --tok-number: #ae81ff;
    --tok-fn: #a6e22e;
    --tok-type: #66d9ef;
    --tok-prop: #f8f8f2;
    --tok-operator: #f92672;
    --tok-punct: #b5b2a6;
    --tok-builtin: #66d9ef;
  }

  .preview-card.theme-gruvbox {
    --cb-bg: #1d1b19;
    --cb-header: #282522;
    --cb-fg: #ebdbb2;
    --cb-gutter: #7c6f64;
    --tok-keyword: #fb4934;
    --tok-string: #b8bb26;
    --tok-comment: #928374;
    --tok-number: #d3869b;
    --tok-fn: #8ec07c;
    --tok-type: #fabd2f;
    --tok-prop: #83a598;
    --tok-operator: #fe8019;
    --tok-punct: #a89984;
    --tok-builtin: #fe8019;
  }

  .preview-card.variant-terminal {
    --cb-bg: #0f1115;
    --cb-header: #161920;
  }

  .preview-card.variant-bordered {
    border-left: 3px solid #3b82f6;
  }

  .preview-card.variant-bordered .preview-header {
    background: color-mix(in srgb, #3b82f6 9%, var(--cb-header));
  }

  .preview-header {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px;
    background: var(--cb-header);
    border-bottom: 1px solid rgba(var(--ink-rgb), 0.06);
    font-size: 11.5px;
  }

  .term-dots {
    display: inline-flex;
    gap: 4px;
    padding-right: 6px;
    border-right: 1px solid rgba(var(--ink-rgb), 0.08);
  }

  .term-dots span {
    width: 8px;
    height: 8px;
    border-radius: 999px;
  }

  .d-r {
    background: #ff5f57;
  }
  .d-y {
    background: #febc2e;
  }
  .d-g {
    background: #28c840;
  }

  .preview-lang {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    color: var(--text-primary);
    font-weight: 500;
  }

  .preview-file {
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--text-muted);
  }

  .preview-body {
    display: flex;
    padding: 10px 12px;
  }

  .preview-body.has-gutter {
    padding-left: 0;
  }

  .preview-gutter {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    min-width: 34px;
    padding: 0 10px 0 6px;
    margin-right: 10px;
    border-right: 1px solid rgba(var(--ink-rgb), 0.06);
    color: var(--cb-gutter);
    font-family: var(--font-mono);
    font-size: var(--cb-font-size, 13px);
    line-height: 1.6;
    user-select: none;
  }

  .preview-code {
    margin: 0;
    flex: 1;
    min-width: 0;
    overflow-x: auto;
    font-family: var(--font-mono);
    font-size: var(--cb-font-size, 13px);
    line-height: 1.6;
    color: var(--cb-fg);
    white-space: pre;
  }

  .preview-code.wrap {
    white-space: pre-wrap;
    overflow-wrap: break-word;
  }

  .tok-keyword {
    color: var(--tok-keyword);
  }
  .tok-string {
    color: var(--tok-string);
  }
  .tok-comment {
    color: var(--tok-comment);
    font-style: italic;
  }
  .tok-number {
    color: var(--tok-number);
  }
  .tok-fn {
    color: var(--tok-fn);
  }
  .tok-type {
    color: var(--tok-type);
  }
  .tok-prop {
    color: var(--tok-prop);
  }
  .tok-operator {
    color: var(--tok-operator);
  }
  .tok-punct {
    color: var(--tok-punct);
  }
  .tok-builtin {
    color: var(--tok-builtin);
  }

  .variant-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 7px;
  }

  .variant-card {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 8px;
    border-radius: 8px;
    border: 1px solid rgba(var(--ink-rgb), 0.07);
    background: rgba(var(--ink-rgb), 0.025);
    text-align: left;
  }

  .variant-card:hover {
    background: rgba(var(--ink-rgb), 0.055);
  }

  .variant-card.selected {
    border-color: var(--accent-blue);
    background: rgba(59, 130, 246, 0.12);
  }

  .mini-preview {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 4px 5px;
    border-radius: 4px;
    background: #111318;
    border: 1px solid rgba(var(--ink-rgb), 0.08);
    height: 26px;
    margin-bottom: 2px;
  }

  .mp-bar {
    display: none;
  }

  .mini-editor .mp-bar {
    display: block;
    height: 4px;
    width: 45%;
    border-radius: 2px;
    background: rgba(var(--ink-rgb), 0.22);
  }

  .mini-terminal {
    background: #090b0f;
  }

  .mini-terminal .mp-bar {
    display: block;
    height: 4px;
    width: 18px;
    border-radius: 99px;
    background: linear-gradient(90deg, #ff5f57 0 28%, #febc2e 36% 64%, #28c840 72% 100%);
  }

  .mini-bordered {
    border-left: 2.5px solid #3b82f6;
  }

  .mini-bordered .mp-bar {
    display: block;
    height: 4px;
    width: 55%;
    border-radius: 2px;
    background: rgba(59, 130, 246, 0.6);
  }

  .mini-minimal {
    justify-content: center;
  }

  .mp-line {
    display: block;
    height: 2.5px;
    border-radius: 2px;
    background: rgba(var(--ink-rgb), 0.24);
    width: 82%;
  }

  .mp-line.short {
    width: 54%;
    background: rgba(122, 162, 247, 0.5);
  }

  .variant-name {
    font-size: 12px;
    font-weight: 500;
    color: var(--text-primary);
  }

  .variant-desc {
    font-size: 11px;
    color: var(--text-muted);
  }

  .setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 8px 10px;
    border-radius: 8px;
    background: rgba(var(--ink-rgb), 0.025);
    border: 1px solid rgba(var(--ink-rgb), 0.06);
  }

  .row-copy {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .row-title {
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text-primary);
  }

  .row-desc {
    font-size: 11.5px;
    color: var(--text-muted);
  }

  .switch-btn {
    width: 34px;
    height: 19px;
    border-radius: 999px;
    background: rgba(var(--ink-rgb), 0.14);
    padding: 2px;
    display: flex;
    align-items: center;
    flex-shrink: 0;
  }

  .switch-btn.on {
    background: var(--accent-blue);
  }

  .switch-thumb {
    width: 15px;
    height: 15px;
    border-radius: 999px;
    background: #d4d4d8;
    transition:
      transform var(--dur-fast) var(--ease-out),
      background-color var(--dur-fast) var(--ease-out);
  }

  .switch-btn.on .switch-thumb {
    transform: translateX(15px);
    background: #ffffff;
  }

  .segmented {
    display: inline-flex;
    background: rgba(0, 0, 0, 0.3);
    border: 1px solid rgba(var(--ink-rgb), 0.08);
    border-radius: 7px;
    padding: 2px;
    gap: 2px;
  }

  .seg-btn {
    padding: 3px 9px;
    border-radius: 5px;
    font-size: 11.5px;
    color: var(--text-secondary);
  }

  .seg-btn:hover {
    color: var(--text-primary);
  }

  .seg-btn.active {
    background: rgba(59, 130, 246, 0.22);
    color: #93c5fd;
    font-weight: 500;
  }

  .footer-actions {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-top: 8px;
    border-top: 1px solid var(--border-subtle);
  }

  .persist-note {
    font-size: 11.5px;
    color: var(--text-muted);
  }

  .reset-btn {
    padding: 5px 10px;
    border-radius: 6px;
    font-size: 12px;
    color: var(--text-secondary);
    border: 1px solid rgba(var(--ink-rgb), 0.1);
  }

  .reset-btn:hover:not(:disabled) {
    background: rgba(var(--ink-rgb), 0.07);
    color: var(--text-primary);
  }

  .reset-btn:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .shortcut-list {
    display: flex;
    flex-direction: column;
    gap: 5px;
    margin-top: 4px;
  }

  .shortcut-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 8px 10px;
    border-radius: 8px;
    background: rgba(var(--ink-rgb), 0.025);
    border: 1px solid rgba(var(--ink-rgb), 0.06);
  }

  .sc-label {
    font-size: 12.5px;
    color: var(--text-primary);
  }

  .sc-keys {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }

  kbd {
    font-family: var(--font-mono);
    font-size: 11px;
    padding: 2px 6px;
    border-radius: 5px;
    background: var(--bg-surface);
    border: 1px solid rgba(var(--ink-rgb), 0.14);
    color: var(--text-primary);
  }

  .mmd-theme-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 6px;
  }

  .mmd-theme-card {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 8px 10px;
    border-radius: 9px;
    border: 1px solid rgba(var(--ink-rgb), 0.08);
    background: rgba(var(--ink-rgb), 0.025);
    text-align: left;
    cursor: pointer;
    transition:
      border-color var(--dur-fast) var(--ease-out),
      background-color var(--dur-fast) var(--ease-out);
  }

  .mmd-theme-card:hover {
    background: rgba(var(--ink-rgb), 0.055);
  }

  .mmd-theme-card.selected {
    border-color: rgba(255, 54, 112, 0.52);
    background: rgba(255, 54, 112, 0.09);
  }

  .mmd-theme-dot {
    width: 18px;
    height: 18px;
    border-radius: 5px;
    border: 1px solid rgba(var(--ink-rgb), 0.18);
    flex-shrink: 0;
  }

  .mmd-theme-copy {
    display: flex;
    flex-direction: column;
    min-width: 0;
    gap: 1px;
  }

  .mmd-theme-name {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .mmd-theme-desc {
    font-size: 10.5px;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .mmd-live-preview {
    margin-top: 4px;
    min-height: 108px;
    padding: 14px;
    border-radius: 10px;
    border: 1px solid rgba(var(--ink-rgb), 0.08);
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
  }

  .mmd-live-img {
    max-width: 100%;
    max-height: 132px;
    width: auto;
    height: auto;
    display: block;
  }

  .mmd-live-loading {
    font-size: 12px;
    color: var(--text-muted);
  }

  /* Local API & Agents tab */
  .api-status-bar {
    margin-top: 12px;
    padding: 10px 14px;
    border-radius: 10px;
    border: 1px solid var(--border-subtle);
    background: rgba(var(--ink-rgb), 0.025);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .api-addr-group {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }

  .api-addr-label {
    font-size: 12.5px;
    color: var(--text-secondary);
  }

  .api-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: rgba(var(--ink-rgb), 0.25);
  }

  .api-dot.on {
    background: #4ade80;
    box-shadow: 0 0 8px rgba(74, 222, 128, 0.65);
  }

  .api-addr-value {
    font-size: 12px;
    padding: 2px 7px;
    border-radius: 5px;
    background: rgba(var(--ink-rgb), 0.06);
    color: var(--text-primary);
  }

  .api-toggle-wrap {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
    color: var(--text-primary);
  }

  .api-toggle-text {
    font-size: 12px;
    color: var(--text-secondary);
  }

  .api-switch {
    width: 34px;
    height: 20px;
    border-radius: 99px;
    background: rgba(var(--ink-rgb), 0.14);
    padding: 2px;
    display: inline-flex;
    align-items: center;
    transition: background 140ms ease;
  }

  .api-switch.on {
    background: #60a5fa;
  }

  .api-switch-thumb {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
    transition: transform 140ms ease;
  }

  .api-switch.on .api-switch-thumb {
    transform: translateX(14px);
  }

  .pairing-requests-list {
    margin-top: 12px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .pairing-card {
    padding: 12px 14px;
    border-radius: 10px;
    border: 1px solid rgba(96, 165, 250, 0.45);
    background: rgba(96, 165, 250, 0.07);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .pairing-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .pairing-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .pairing-sub {
    font-size: 11.5px;
    color: var(--text-secondary);
    margin-top: 2px;
  }

  .pairing-code-pill {
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 20px;
    font-weight: 700;
    letter-spacing: 0.16em;
    padding: 6px 12px;
    border-radius: 8px;
    background: var(--bg-input);
    border: 1px solid rgba(96, 165, 250, 0.5);
    color: #93c5fd;
    flex-shrink: 0;
  }

  .pairing-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .pairing-select {
    height: 30px;
    font-size: 12px;
  }

  .pairing-btns {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }

  .agent-connect-card {
    margin-top: 12px;
    padding: 12px 14px;
    border-radius: 10px;
    border: 1px solid var(--border-subtle);
    background: rgba(var(--ink-rgb), 0.03);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }

  .agent-connect-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .agent-connect-desc {
    font-size: 12px;
    color: var(--text-secondary);
    margin-top: 2px;
  }

  .agent-connect-actions {
    display: inline-flex;
    gap: 8px;
  }

  .primary-btn,
  .secondary-btn,
  .ghost-btn {
    height: 30px;
    padding: 0 12px;
    border-radius: 7px;
    font-size: 12px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    white-space: nowrap;
    cursor: pointer;
  }

  .primary-btn {
    background: var(--text-primary);
    color: #141517;
  }

  .primary-btn:hover:not(:disabled) {
    opacity: 0.9;
  }

  .primary-btn:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .secondary-btn {
    border: 1px solid var(--border-strong);
    background: rgba(var(--ink-rgb), 0.05);
    color: var(--text-primary);
  }

  .secondary-btn:hover {
    background: rgba(var(--ink-rgb), 0.1);
  }

  .ghost-btn {
    color: var(--text-secondary);
    padding: 0 8px;
  }

  .ghost-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .ghost-btn.danger:hover {
    color: #f87171;
    background: rgba(248, 113, 113, 0.12);
  }

  .api-error {
    margin-top: 10px;
    padding: 8px 10px;
    border-radius: 8px;
    background: rgba(248, 113, 113, 0.12);
    border: 1px solid rgba(248, 113, 113, 0.3);
    color: #fca5a5;
    font-size: 12px;
  }

  .key-reveal-banner {
    margin-top: 12px;
    padding: 12px 14px;
    border-radius: 10px;
    border: 1px solid rgba(74, 222, 128, 0.35);
    background: rgba(74, 222, 128, 0.08);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .key-reveal-head {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 8px;
    font-size: 12px;
    color: var(--text-secondary);
  }

  .key-reveal-head strong {
    color: #86efac;
    font-size: 12.5px;
  }

  .key-reveal-row {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .key-reveal-code {
    flex: 1;
    min-width: 180px;
    padding: 6px 8px;
    border-radius: 6px;
    background: rgba(0, 0, 0, 0.35);
    color: var(--text-primary);
    font-size: 11.5px;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .create-key-panel {
    margin-top: 12px;
    padding: 14px;
    border-radius: 10px;
    border: 1px solid var(--border-strong);
    background: rgba(var(--ink-rgb), 0.025);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .create-key-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .field-label {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
    color: var(--text-secondary);
  }

  .field-label-text {
    font-size: 12px;
    color: var(--text-secondary);
    margin-bottom: 6px;
  }

  .text-input,
  .select-input {
    height: 34px;
    padding: 0 10px;
    border-radius: 7px;
    border: 1px solid var(--border-strong);
    background: var(--bg-input);
    color: var(--text-primary);
    font-size: 12.5px;
  }

  .space-check-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px;
    border-radius: 8px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-input);
  }

  .space-check-item {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12.5px;
    color: var(--text-primary);
    cursor: pointer;
  }

  .space-check-item.disabled {
    opacity: 0.5;
  }

  .space-check-item.allow-all {
    margin-top: 4px;
    padding-top: 6px;
    border-top: 1px solid var(--border-subtle);
    color: var(--text-secondary);
    font-size: 12px;
  }

  .space-kind-pill {
    margin-left: auto;
    font-size: 10.5px;
    padding: 1px 6px;
    border-radius: 99px;
    background: rgba(var(--ink-rgb), 0.06);
    color: var(--text-muted);
  }

  .form-row-2 {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }

  .create-key-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }

  .keys-list {
    margin-top: 14px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .keys-empty {
    padding: 18px;
    text-align: center;
    font-size: 12.5px;
    color: var(--text-muted);
    border: 1px dashed var(--border-subtle);
    border-radius: 10px;
  }

  .key-row {
    padding: 10px 12px;
    border-radius: 9px;
    border: 1px solid var(--border-subtle);
    background: rgba(var(--ink-rgb), 0.02);
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .key-row.inactive {
    opacity: 0.55;
  }

  .key-main {
    flex: 1;
    min-width: 0;
  }

  .key-name-line {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .key-name {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .status-badge {
    font-size: 10px;
    font-weight: 600;
    padding: 1px 6px;
    border-radius: 99px;
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }

  .status-badge.revoked {
    background: rgba(248, 113, 113, 0.16);
    color: #fca5a5;
  }

  .status-badge.expired {
    background: rgba(251, 191, 36, 0.16);
    color: #fde68a;
  }

  .status-badge.connected {
    background: rgba(74, 222, 128, 0.16);
    color: #86efac;
  }

  .oneclick-section {
    margin-top: 12px;
    padding: 12px 14px;
    border-radius: 10px;
    border: 1px solid var(--border-subtle);
    background: rgba(var(--ink-rgb), 0.02);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .oneclick-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }

  .oneclick-head code {
    font-size: 11px;
    padding: 1px 4px;
    border-radius: 4px;
    background: rgba(var(--ink-rgb), 0.06);
    color: var(--text-primary);
  }

  .agent-notice {
    padding: 7px 10px;
    border-radius: 7px;
    border: 1px solid rgba(74, 222, 128, 0.3);
    background: rgba(74, 222, 128, 0.08);
    color: #86efac;
    font-size: 12px;
  }

  .oneclick-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .oneclick-row {
    padding: 8px 10px;
    border-radius: 8px;
    border: 1px solid var(--border-subtle);
    background: rgba(0, 0, 0, 0.22);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .oneclick-info {
    flex: 1;
    min-width: 0;
  }

  .oneclick-name-line {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .oneclick-path {
    margin-top: 2px;
    font-size: 11px;
    color: var(--text-muted);
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .oneclick-actions {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .key-meta {
    margin-top: 3px;
    font-size: 11px;
    color: var(--text-muted);
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    align-items: center;
  }

  .key-meta code {
    color: var(--text-secondary);
    font-size: 11px;
  }

  .key-access-col {
    text-align: right;
    flex-shrink: 0;
  }

  .key-access-label {
    font-size: 12px;
    font-weight: 500;
    color: var(--text-primary);
  }

  .key-scope-label {
    font-size: 11px;
    color: var(--text-muted);
  }

  .key-actions {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    flex-shrink: 0;
  }

  .appearance-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
  }

  .appearance-card {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-card);
    text-align: left;
  }

  .appearance-card:hover {
    border-color: var(--border-strong);
    background: var(--bg-surface-hover);
  }

  .appearance-card.selected {
    border-color: var(--accent-blue);
    box-shadow: 0 0 0 1px var(--accent-blue);
  }

  .appearance-preview {
    display: flex;
    flex-direction: column;
    height: 76px;
    border-radius: 8px;
    overflow: hidden;
    border: 1px solid rgba(var(--ink-rgb), 0.12);
  }

  .appearance-preview.is-dark {
    background: #141416;
  }

  .appearance-preview.is-dark .ap-bar {
    background: #101012;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  }

  .appearance-preview.is-dark .ap-side {
    background: #18181b;
    border-right: 1px solid rgba(255, 255, 255, 0.07);
  }

  .appearance-preview.is-dark .ap-line {
    background: rgba(255, 255, 255, 0.22);
  }

  .appearance-preview.is-light {
    background: #ffffff;
  }

  .appearance-preview.is-light .ap-bar {
    background: #f0f0f2;
    border-bottom: 1px solid rgba(15, 23, 42, 0.08);
  }

  .appearance-preview.is-light .ap-side {
    background: #f4f4f5;
    border-right: 1px solid rgba(15, 23, 42, 0.08);
  }

  .appearance-preview.is-light .ap-line {
    background: rgba(15, 23, 42, 0.18);
  }

  .appearance-preview.is-system {
    background: linear-gradient(125deg, #141416 50%, #ffffff 50%);
  }

  .appearance-preview.is-system .ap-bar {
    background: linear-gradient(125deg, #101012 50%, #f0f0f2 50%);
    border-bottom: 1px solid rgba(var(--ink-rgb), 0.1);
  }

  .appearance-preview.is-system .ap-side {
    background: rgba(128, 128, 140, 0.16);
    border-right: 1px solid rgba(var(--ink-rgb), 0.08);
  }

  .appearance-preview.is-system .ap-line {
    background: rgba(128, 128, 140, 0.45);
  }

  .ap-bar {
    height: 14px;
    flex-shrink: 0;
  }

  .ap-body {
    flex: 1;
    display: flex;
  }

  .ap-side {
    width: 30%;
  }

  .ap-main {
    flex: 1;
    padding: 12px 10px;
    display: flex;
    flex-direction: column;
    gap: 7px;
  }

  .ap-line {
    height: 6px;
    width: 55%;
    border-radius: 999px;
  }

  .ap-line.wide {
    width: 82%;
  }

  .appearance-meta {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .appearance-label {
    font-size: 15px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .appearance-desc {
    font-size: 13px;
    color: var(--text-secondary);
  }

  /* AI apps & MCP */
  .agent-group {
    margin-top: 22px;
  }

  .agent-card-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .agent-row-card {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    padding: 12px 14px;
    border-radius: 10px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-card);
  }

  .agent-row-left {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }

  .agent-avatar {
    width: 34px;
    height: 34px;
    border-radius: 9px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    background: rgba(var(--ink-rgb), 0.06);
    color: var(--text-primary);
    border: 1px solid var(--border-subtle);
  }

  .agent-avatar.muted {
    background: transparent;
    border-color: transparent;
    color: var(--text-secondary);
  }

  .agent-row-copy {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .agent-row-name {
    font-size: 13.5px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .agent-row-status {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: var(--text-secondary);
  }

  .agent-row-sub {
    font-size: 12px;
    color: var(--text-muted);
  }

  .agent-search-wrap {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px;
    height: 36px;
    border-radius: 9px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-card);
    color: var(--text-muted);
    margin-bottom: 10px;
  }

  .agent-search-wrap:focus-within {
    border-color: var(--border-strong);
  }

  .agent-search-input {
    flex: 1;
    min-width: 0;
    background: transparent;
    border: 0;
    outline: none;
    font-size: 13px;
    color: var(--text-primary);
  }

  .agent-search-input::placeholder {
    color: var(--text-muted);
  }

  .other-apps-list {
    display: flex;
    flex-direction: column;
  }

  .other-app-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 12px 4px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .other-app-row:last-child {
    border-bottom: 0;
  }

  .other-app-actions {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
  }

  /* Agent modals */
  .agent-modal-backdrop {
    position: fixed;
    inset: 0;
    z-index: 120;
    background: rgba(0, 0, 0, 0.56);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 20px;
  }

  .agent-modal {
    width: 100%;
    max-width: 460px;
    border-radius: 14px;
    border: 1px solid var(--border-strong);
    background: var(--bg-frame);
    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.45);
    padding: 18px 20px;
  }

  .agent-modal-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .agent-modal-head h3 {
    margin: 0;
    font-size: 15px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .icon-close-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border-radius: 7px;
    color: var(--text-secondary);
  }

  .icon-close-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .agent-modal-desc {
    margin: 6px 0 14px;
    font-size: 12.5px;
    line-height: 1.5;
    color: var(--text-secondary);
  }

  .agent-modal-desc code {
    font-size: 11.5px;
    padding: 1px 5px;
    border-radius: 5px;
    background: rgba(var(--ink-rgb), 0.08);
  }

  .manual-snippet {
    margin: 0;
    padding: 12px;
    border-radius: 9px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-card);
    color: var(--text-primary);
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 11.5px;
    line-height: 1.5;
    overflow-x: auto;
    max-height: 240px;
  }

  .agent-modal-footer {
    margin-top: 16px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .agent-modal-footer-right {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }

  /* Local API port edit & keys table */
  .api-addr-prefix {
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 12px;
    color: var(--text-secondary);
  }

  .api-port-input {
    width: 78px;
    height: 26px;
    padding: 0 8px;
    border-radius: 6px;
    border: 1px solid var(--border-strong);
    background: var(--bg-card);
    color: var(--text-primary);
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 12px;
  }

  .secondary-btn.compact,
  .ghost-btn.compact {
    height: 26px;
    padding: 0 10px;
    font-size: 12px;
  }

  .keys-table-wrap {
    margin-top: 16px;
  }

  .keys-table-header {
    display: grid;
    grid-template-columns: minmax(140px, 1.5fr) minmax(90px, 0.9fr) minmax(88px, 0.85fr) minmax(74px, 0.7fr) minmax(66px, 0.65fr) minmax(110px, 1fr) 36px;
    gap: 10px;
    padding: 0 8px 8px;
    font-size: 11.5px;
    color: var(--text-muted);
    border-bottom: 1px solid var(--border-subtle);
  }

  .keys-table-row {
    display: grid;
    grid-template-columns: minmax(140px, 1.5fr) minmax(90px, 0.9fr) minmax(88px, 0.85fr) minmax(74px, 0.7fr) minmax(66px, 0.65fr) minmax(110px, 1fr) 36px;
    gap: 10px;
    align-items: center;
    padding: 12px 8px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .keys-table-row.inactive {
    opacity: 0.55;
  }

  .kt-name-cell {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .kt-key-cell {
    font-size: 12px;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .kt-date-cell {
    font-size: 12px;
    color: var(--text-secondary);
    white-space: nowrap;
  }

  .kt-access-cell {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .kt-menu-cell {
    position: relative;
    display: flex;
    justify-content: flex-end;
  }

  .key-more-btn {
    width: 28px;
    height: 28px;
    border-radius: 7px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
  }

  .key-more-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .key-menu-popover {
    position: absolute;
    top: calc(100% + 4px);
    right: 0;
    min-width: 128px;
    padding: 4px;
    border-radius: 9px;
    border: 1px solid var(--border-strong);
    background: var(--bg-frame);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.4);
    z-index: 40;
    display: flex;
    flex-direction: column;
  }

  .key-menu-item {
    width: 100%;
    text-align: left;
    padding: 7px 10px;
    border-radius: 6px;
    font-size: 12.5px;
    color: var(--text-primary);
  }

  .key-menu-item:hover {
    background: var(--bg-surface-hover);
  }

  .key-menu-item.danger {
    color: #fca5a5;
  }

  .key-menu-item.danger:hover {
    background: rgba(239, 68, 68, 0.14);
  }

  .audit-panel {
    margin-top: 22px;
    padding-top: 18px;
    border-top: 1px solid var(--border-subtle);
  }

  .audit-panel-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
    margin-bottom: 10px;
  }

  .audit-panel-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .audit-panel-desc {
    font-size: 12px;
    color: var(--text-muted);
    margin-top: 2px;
  }

  .audit-panel-actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 6px;
    flex-shrink: 0;
  }

  .audit-toolbar {
    display: flex;
    gap: 8px;
    margin-bottom: 10px;
  }

  .audit-filter-select {
    max-width: 190px;
    height: 30px;
    font-size: 12px;
  }

  .audit-footer {
    display: flex;
    justify-content: center;
    margin-top: 8px;
  }

  .audit-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 260px;
    overflow-y: auto;
  }

  .audit-row {
    display: grid;
    grid-template-columns: 140px 110px 120px 56px minmax(0, 1fr);
    gap: 8px;
    align-items: center;
    padding: 6px 8px;
    border-radius: 6px;
    font-size: 12px;
  }

  .audit-row:hover {
    background: var(--bg-surface-hover);
  }

  .audit-time {
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .audit-actor {
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .audit-action {
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .audit-result {
    font-weight: 600;
    text-transform: uppercase;
    font-size: 10.5px;
    letter-spacing: 0.03em;
    color: var(--text-secondary);
  }

  .audit-result.ok {
    color: #86efac;
  }

  .audit-result.denied {
    color: #fcd34d;
  }

  .audit-result.error {
    color: #fca5a5;
  }

  .audit-target {
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
