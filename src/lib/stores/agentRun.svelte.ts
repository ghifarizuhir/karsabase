import {
  cancelAgentRun,
  detectAgentAdapters,
  getAgentRunEvents,
  listAgentModels,
  listAgentRuns,
  listenAgentRunEvents,
  replyAgentRun,
  startAgentRun,
} from "$lib/api/agentRunner";
import { getSetting, setSetting } from "$lib/api/settings";
import type {
  AgentAdapterInfo,
  AgentQuestionItem,
  AgentRunEventRecord,
  AgentRunRecord,
  AgentRunStreamPayload,
  AgentRunnerConfig,
  StartAgentRunInput,
} from "$lib/domain/types";

const AGENT_RUNNER_CONFIG_KEY = "agent_runner_config";

export interface AgentRunStoreHooks {
  onWorkspaceMutated?: (spaceId: string) => void | Promise<void>;
}

export class AgentRunStore {
  adapters = $state<AgentAdapterInfo[]>([]);
  detectingAdapters = $state(false);
  selectedAdapterId = $state<string>("opencode");
  modelsByAdapter = $state<Record<string, string[]>>({});
  loadingModels = $state(false);
  config = $state<AgentRunnerConfig>({ default_adapter: "opencode", models: {} });

  runsBySpace = $state<Record<string, AgentRunRecord[]>>({});
  eventsByRun = $state<Record<string, AgentRunEventRecord[]>>({});
  selectedRunId = $state<string | null>(null);
  composingNewRun = $state(false);
  isStarting = $state(false);
  error = $state<string | null>(null);
  showRawOutput = $state(false);

  private unlisten: (() => void) | null = null;
  private destroyed = false;
  private hooks: AgentRunStoreHooks;

  constructor(hooks: AgentRunStoreHooks = {}) {
    this.hooks = hooks;
  }

  async start() {
    await this.loadConfig();
    void this.refreshAdapters();
    try {
      const fn = await listenAgentRunEvents((payload) => {
        this.handleStreamEvent(payload);
      });
      if (this.destroyed) {
        fn();
      } else {
        this.unlisten = fn;
      }
    } catch (err) {
      this.error = String(err);
    }
  }

  dispose() {
    this.destroyed = true;
    this.unlisten?.();
    this.unlisten = null;
  }

  get anyAdapterAvailable(): boolean {
    return this.adapters.some((a) => a.available);
  }

  get firstAvailableAdapter(): AgentAdapterInfo | null {
    return this.adapters.find((a) => a.available) ?? null;
  }

  runsForSpace(spaceId: string): AgentRunRecord[] {
    return this.runsBySpace[spaceId] ?? [];
  }

  activeRunForSpace(spaceId: string): AgentRunRecord | null {
    return (this.runsBySpace[spaceId] ?? []).find((r) => r.status === "running") ?? null;
  }

  selectedRun(spaceId: string): AgentRunRecord | null {
    if (this.composingNewRun) return null;
    const list = this.runsBySpace[spaceId] ?? [];
    if (this.selectedRunId) {
      const found = list.find((r) => r.id === this.selectedRunId);
      if (found) return found;
    }
    return list[0] ?? null;
  }

  startNewRunDraft() {
    this.composingNewRun = true;
  }

  eventsForRun(runId: string | null): AgentRunEventRecord[] {
    if (!runId) return [];
    return this.eventsByRun[runId] ?? [];
  }

  lastRunForTarget(spaceId: string, objectId: string): AgentRunRecord | null {
    return (
      (this.runsBySpace[spaceId] ?? []).find(
        (r) => r.target_object_id === objectId
      ) ?? null
    );
  }

  questionsForRun(runId: string | null): AgentQuestionItem[] {
    if (!runId) return [];
    const evs = this.eventsByRun[runId] ?? [];
    for (let i = evs.length - 1; i >= 0; i--) {
      if (evs[i].kind === "question") {
        try {
          const parsed = JSON.parse(evs[i].payload_json) as {
            questions?: AgentQuestionItem[];
          };
          if (Array.isArray(parsed.questions)) return parsed.questions;
        } catch {
          return [];
        }
      }
    }
    return [];
  }

  async loadConfig() {
    try {
      const raw = await getSetting(AGENT_RUNNER_CONFIG_KEY);
      if (raw) {
        const parsed = JSON.parse(raw) as Partial<AgentRunnerConfig>;
        const defaultAdapter =
          typeof parsed.default_adapter === "string" && parsed.default_adapter.trim()
            ? parsed.default_adapter.trim()
            : "opencode";
        const models =
          parsed.models && typeof parsed.models === "object" ? parsed.models : {};
        this.config = { default_adapter: defaultAdapter, models };
        this.selectedAdapterId = defaultAdapter;
      }
    } catch {
      // fall back to default config
    }
  }

  async saveConfig(next: AgentRunnerConfig) {
    this.config = next;
    this.selectedAdapterId = next.default_adapter;
    await setSetting(AGENT_RUNNER_CONFIG_KEY, JSON.stringify(next));
  }

  async refreshAdapters() {
    this.detectingAdapters = true;
    try {
      const found = await detectAgentAdapters();
      this.adapters = found;
      const current = found.find((a) => a.id === this.selectedAdapterId);
      if (!current?.available) {
        const firstReady = found.find((a) => a.available);
        if (firstReady) this.selectedAdapterId = firstReady.id;
      }
      if (this.selectedAdapterId) {
        void this.refreshModels(this.selectedAdapterId);
      }
    } catch (err) {
      this.error = String(err);
    } finally {
      this.detectingAdapters = false;
    }
  }

  modelsForAdapter(adapterId: string): string[] {
    return this.modelsByAdapter[adapterId] ?? [];
  }

  selectedModelForAdapter(adapterId: string): string {
    return this.config.models[adapterId] ?? "";
  }

  async refreshModels(adapterId: string) {
    if (!adapterId) return;
    this.loadingModels = true;
    try {
      const list = await listAgentModels(adapterId);
      this.modelsByAdapter = { ...this.modelsByAdapter, [adapterId]: list };
    } catch {
      // keep existing cached list on failure
    } finally {
      this.loadingModels = false;
    }
  }

  async setAdapter(adapterId: string) {
    const trimmed = adapterId.trim();
    if (!trimmed) return;
    this.selectedAdapterId = trimmed;
    const next: AgentRunnerConfig = {
      ...this.config,
      default_adapter: trimmed,
    };
    this.config = next;
    if (!this.modelsByAdapter[trimmed]) {
      void this.refreshModels(trimmed);
    }
    try {
      await setSetting(AGENT_RUNNER_CONFIG_KEY, JSON.stringify(next));
    } catch {
      // non-fatal; keep in-memory selection
    }
  }

  async setModelForAdapter(adapterId: string, model: string) {
    const trimmed = model.trim();
    const nextModels = { ...this.config.models };
    if (trimmed) {
      nextModels[adapterId] = trimmed;
    } else {
      delete nextModels[adapterId];
    }
    const next: AgentRunnerConfig = {
      ...this.config,
      models: nextModels,
    };
    this.config = next;
    try {
      await setSetting(AGENT_RUNNER_CONFIG_KEY, JSON.stringify(next));
    } catch {
      // non-fatal; keep in-memory selection
    }
  }

  async loadRunsForSpace(spaceId: string) {
    if (!spaceId) return;
    try {
      const runs = await listAgentRuns(spaceId, 25);
      this.runsBySpace = { ...this.runsBySpace, [spaceId]: runs };
      if (!this.composingNewRun && (!this.selectedRunId || !runs.some((r) => r.id === this.selectedRunId))) {
        this.selectedRunId = runs[0]?.id ?? null;
      }
      if (!this.composingNewRun && this.selectedRunId) {
        await this.loadEventsForRun(this.selectedRunId);
      }
    } catch (err) {
      this.error = String(err);
    }
  }

  async loadEventsForRun(runId: string) {
    try {
      const events = await getAgentRunEvents(runId, 0);
      this.eventsByRun = { ...this.eventsByRun, [runId]: events };
    } catch (err) {
      this.error = String(err);
    }
  }

  async selectRun(runId: string | null) {
    this.composingNewRun = runId === null;
    this.selectedRunId = runId;
    if (runId && !this.eventsByRun[runId]) {
      await this.loadEventsForRun(runId);
    }
  }

  async startRun(input: StartAgentRunInput): Promise<AgentRunRecord | null> {
    this.isStarting = true;
    this.error = null;
    try {
      const modelOverride =
        input.model ?? (this.config.models[input.adapter]?.trim() || null);
      const created = await startAgentRun({
        ...input,
        model: modelOverride,
      });
      const existing = this.runsBySpace[input.space_id] ?? [];
      this.runsBySpace = {
        ...this.runsBySpace,
        [input.space_id]: [created, ...existing.filter((r) => r.id !== created.id)],
      };
      this.composingNewRun = false;
      this.selectedRunId = created.id;
      this.eventsByRun = { ...this.eventsByRun, [created.id]: [] };
      return created;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return null;
    } finally {
      this.isStarting = false;
    }
  }

  async replyRun(runId: string, spaceId: string, message: string): Promise<boolean> {
    this.isStarting = true;
    this.error = null;
    try {
      const updated = await replyAgentRun(runId, message);
      this.upsertRun(spaceId, updated);
      this.composingNewRun = false;
      this.selectedRunId = updated.id;
      return true;
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
      return false;
    } finally {
      this.isStarting = false;
    }
  }

  async cancelRun(runId: string, spaceId: string) {
    this.error = null;
    try {
      const updated = await cancelAgentRun(runId);
      this.upsertRun(spaceId, updated);
    } catch (err) {
      this.error = err instanceof Error ? err.message : String(err);
    }
  }

  private upsertRun(spaceId: string, next: AgentRunRecord) {
    const list = this.runsBySpace[spaceId] ?? [];
    const idx = list.findIndex((r) => r.id === next.id);
    const updatedList =
      idx >= 0 ? list.map((r) => (r.id === next.id ? next : r)) : [next, ...list];
    this.runsBySpace = { ...this.runsBySpace, [spaceId]: updatedList };
  }

  handleStreamEvent(payload: AgentRunStreamPayload) {
    const list = this.runsBySpace[payload.space_id] ?? [];
    const idx = list.findIndex((r) => r.id === payload.run_id);
    if (idx >= 0) {
      const prev = list[idx];
      const next: AgentRunRecord = {
        ...prev,
        status: payload.status,
        external_session_id: payload.external_session_id ?? prev.external_session_id,
        error_message: payload.error_message ?? prev.error_message,
        finished_at:
          payload.status === "running"
            ? null
            : prev.finished_at ?? Math.floor(Date.now() / 1000),
      };
      this.upsertRun(payload.space_id, next);
    }

    if (payload.event) {
      const cur = this.eventsByRun[payload.run_id] ?? [];
      if (!cur.some((e) => e.id === payload.event!.id)) {
        this.eventsByRun = {
          ...this.eventsByRun,
          [payload.run_id]: [...cur, payload.event],
        };
      }
    }

    if (payload.workspace_dirty) {
      void this.hooks.onWorkspaceMutated?.(payload.space_id);
    }
  }
}
