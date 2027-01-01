import type {
  AgentAdapterInfo,
  AgentRunEventRecord,
  AgentRunRecord,
  AgentRunStreamPayload,
  AgentSecretStatus,
  RepoGitStatus,
  StartAgentRunInput,
} from "../domain/types";

const mockRuns: AgentRunRecord[] = [];
const mockEvents = new Map<string, AgentRunEventRecord[]>();
let nextEventId = 1;
const listeners = new Set<(payload: AgentRunStreamPayload) => void>();

function emit(payload: AgentRunStreamPayload) {
  for (const cb of listeners) cb(payload);
}

export async function previewDetectAgentAdapters(): Promise<AgentAdapterInfo[]> {
  return [
    {
      id: "agy",
      label: "Antigravity CLI",
      available: true,
      version: "preview-mock",
      binary_path: null,
      install_hint: "Install the Antigravity CLI (`agy`) and ensure it is on your PATH.",
    },
    {
      id: "opencode",
      label: "OpenCode",
      available: true,
      version: "preview-mock",
      binary_path: null,
      install_hint: "Install OpenCode (`npm i -g opencode-ai`).",
    },
    {
      id: "claude",
      label: "Claude Code",
      available: false,
      version: null,
      binary_path: null,
      install_hint: "Install Claude Code (`npm i -g @anthropic-ai/claude-code`).",
    },
    {
      id: "codex",
      label: "Codex CLI",
      available: false,
      version: null,
      binary_path: null,
      install_hint: "Install OpenAI Codex CLI (`npm i -g @openai/codex`).",
    },
  ];
}

export async function previewListAgentModels(adapter: string): Promise<string[]> {
  if (adapter === "opencode") {
    return ["opencode/deepseek-v4.1-flash-free", "opencode/mimo-v2.6-flash-free"];
  }
  if (adapter === "claude") return ["sonnet", "opus", "haiku"];
  if (adapter === "codex") return ["o3", "o4-mini", "gpt-5"];
  return [];
}

export async function previewStartAgentRun(input: StartAgentRunInput): Promise<AgentRunRecord> {
  const now = Math.floor(Date.now() / 1000);
  const run: AgentRunRecord = {
    id: `preview-run-${Date.now()}`,
    space_id: input.space_id,
    mode: input.mode,
    target_object_id: input.target_object_id ?? null,
    adapter: input.adapter,
    model: input.model ?? null,
    external_session_id: "preview-session",
    status: "running",
    prompt_summary: input.prompt.slice(0, 120),
    error_message: null,
    started_at: now,
    finished_at: null,
  };
  mockRuns.unshift(run);
  const ev: AgentRunEventRecord = {
    id: nextEventId++,
    run_id: run.id,
    ts: now,
    kind: "user",
    payload_json: JSON.stringify({ text: input.prompt, role: "user" }),
  };
  mockEvents.set(run.id, [ev]);
  setTimeout(() => {
    const msg: AgentRunEventRecord = {
      id: nextEventId++,
      run_id: run.id,
      ts: Math.floor(Date.now() / 1000),
      kind: "message",
      payload_json: JSON.stringify({
        text: "Browser preview mock: run this inside the desktop app to execute local CLIs.",
      }),
    };
    mockEvents.get(run.id)?.push(msg);
    run.status = "completed";
    run.finished_at = Math.floor(Date.now() / 1000);
    emit({
      run_id: run.id,
      space_id: run.space_id,
      status: "running",
      external_session_id: run.external_session_id,
      event: msg,
      error_message: null,
      workspace_dirty: false,
    });
    emit({
      run_id: run.id,
      space_id: run.space_id,
      status: "completed",
      external_session_id: run.external_session_id,
      event: null,
      error_message: null,
      workspace_dirty: false,
    });
  }, 300);
  return run;
}

export async function previewReplyAgentRun(
  runId: string,
  message: string
): Promise<AgentRunRecord> {
  const run = mockRuns.find((r) => r.id === runId);
  if (!run) throw new Error("Run not found");
  const ev: AgentRunEventRecord = {
    id: nextEventId++,
    run_id: run.id,
    ts: Math.floor(Date.now() / 1000),
    kind: "user",
    payload_json: JSON.stringify({ text: message, role: "user" }),
  };
  mockEvents.get(run.id)?.push(ev);
  return run;
}

export async function previewCancelAgentRun(runId: string): Promise<AgentRunRecord> {
  const run = mockRuns.find((r) => r.id === runId);
  if (!run) throw new Error("Run not found");
  run.status = "cancelled";
  run.finished_at = Math.floor(Date.now() / 1000);
  return run;
}

export async function previewListAgentRuns(spaceId: string): Promise<AgentRunRecord[]> {
  return mockRuns.filter((r) => r.space_id === spaceId);
}

export async function previewGetAgentRunEvents(runId: string): Promise<AgentRunEventRecord[]> {
  return mockEvents.get(runId) ?? [];
}

export async function previewGetRepoGitDiffStat(
  _spaceId: string
): Promise<RepoGitStatus> {
  return {
    is_git_repo: true,
    branch: "main",
    changed_files: [{ status: "M", path: "src/App.svelte" }],
    diff_stat: " src/App.svelte | 12 ++++++------\n 1 file changed, 6 insertions(+), 6 deletions(-)",
  };
}

const mockSecrets = new Map<string, string>();
const ALLOWED_MOCK_SECRETS: [string, string][] = [
  ["GEMINI_API_KEY", "Gemini API Key"],
  ["GOOGLE_API_KEY", "Google AI / Cloud API Key"],
  ["ANTHROPIC_API_KEY", "Anthropic API Key"],
  ["OPENAI_API_KEY", "OpenAI API Key"],
  ["OPENROUTER_API_KEY", "OpenRouter API Key"],
];

export async function previewListAgentSecrets(): Promise<AgentSecretStatus[]> {
  return ALLOWED_MOCK_SECRETS.map(([key, label]) => {
    const val = mockSecrets.get(key);
    return {
      key,
      label,
      is_set: Boolean(val),
      preview: val ? `${val.slice(0, 4)}…${val.slice(-4)}` : null,
    };
  });
}

export async function previewSetAgentSecret(
  key: string,
  value: string
): Promise<AgentSecretStatus[]> {
  mockSecrets.set(key, value);
  return previewListAgentSecrets();
}

export async function previewDeleteAgentSecret(key: string): Promise<AgentSecretStatus[]> {
  mockSecrets.delete(key);
  return previewListAgentSecrets();
}

export async function previewListenAgentRunEvents(
  callback: (payload: AgentRunStreamPayload) => void
): Promise<() => void> {
  listeners.add(callback);
  return () => listeners.delete(callback);
}
