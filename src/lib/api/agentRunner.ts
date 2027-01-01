import { invoke } from "@tauri-apps/api/core";
import type {
  AgentAdapterInfo,
  AgentRunEventRecord,
  AgentRunRecord,
  AgentRunStreamPayload,
  AgentSecretStatus,
  RepoGitStatus,
  StartAgentRunInput,
} from "../domain/types";
import { isTauriRuntime } from "./client";

export async function detectAgentAdapters(): Promise<AgentAdapterInfo[]> {
  if (!isTauriRuntime()) {
    const { previewDetectAgentAdapters } = await import("../preview/agentRunner");
    return previewDetectAgentAdapters();
  }
  return invoke<AgentAdapterInfo[]>("detect_agent_adapters_cmd");
}

export async function listAgentModels(adapter: string): Promise<string[]> {
  if (!isTauriRuntime()) {
    const { previewListAgentModels } = await import("../preview/agentRunner");
    return previewListAgentModels(adapter);
  }
  return invoke<string[]>("list_agent_models_cmd", { adapter });
}

export async function startAgentRun(input: StartAgentRunInput): Promise<AgentRunRecord> {
  if (!isTauriRuntime()) {
    const { previewStartAgentRun } = await import("../preview/agentRunner");
    return previewStartAgentRun(input);
  }
  return invoke<AgentRunRecord>("start_agent_run_cmd", { input });
}

export async function replyAgentRun(
  runId: string,
  message: string
): Promise<AgentRunRecord> {
  if (!isTauriRuntime()) {
    const { previewReplyAgentRun } = await import("../preview/agentRunner");
    return previewReplyAgentRun(runId, message);
  }
  return invoke<AgentRunRecord>("reply_agent_run_cmd", { runId, message });
}

export async function cancelAgentRun(runId: string): Promise<AgentRunRecord> {
  if (!isTauriRuntime()) {
    const { previewCancelAgentRun } = await import("../preview/agentRunner");
    return previewCancelAgentRun(runId);
  }
  return invoke<AgentRunRecord>("cancel_agent_run_cmd", { runId });
}

export async function listAgentRuns(
  spaceId: string,
  limit?: number
): Promise<AgentRunRecord[]> {
  if (!isTauriRuntime()) {
    const { previewListAgentRuns } = await import("../preview/agentRunner");
    return previewListAgentRuns(spaceId);
  }
  return invoke<AgentRunRecord[]>("list_agent_runs_cmd", {
    spaceId,
    limit: limit ?? 25,
  });
}

export async function getAgentRunEvents(
  runId: string,
  afterId?: number
): Promise<AgentRunEventRecord[]> {
  if (!isTauriRuntime()) {
    const { previewGetAgentRunEvents } = await import("../preview/agentRunner");
    return previewGetAgentRunEvents(runId);
  }
  return invoke<AgentRunEventRecord[]>("get_agent_run_events_cmd", {
    runId,
    afterId: afterId ?? 0,
  });
}

export async function getRepoGitDiffStat(spaceId: string): Promise<RepoGitStatus> {
  if (!isTauriRuntime()) {
    const { previewGetRepoGitDiffStat } = await import("../preview/agentRunner");
    return previewGetRepoGitDiffStat(spaceId);
  }
  return invoke<RepoGitStatus>("get_repo_git_diff_stat_cmd", { spaceId });
}

export async function listAgentSecrets(): Promise<AgentSecretStatus[]> {
  if (!isTauriRuntime()) {
    const { previewListAgentSecrets } = await import("../preview/agentRunner");
    return previewListAgentSecrets();
  }
  return invoke<AgentSecretStatus[]>("list_agent_secrets_cmd");
}

export async function setAgentSecret(
  key: string,
  value: string
): Promise<AgentSecretStatus[]> {
  if (!isTauriRuntime()) {
    const { previewSetAgentSecret } = await import("../preview/agentRunner");
    return previewSetAgentSecret(key, value);
  }
  return invoke<AgentSecretStatus[]>("set_agent_secret_cmd", { key, value });
}

export async function deleteAgentSecret(key: string): Promise<AgentSecretStatus[]> {
  if (!isTauriRuntime()) {
    const { previewDeleteAgentSecret } = await import("../preview/agentRunner");
    return previewDeleteAgentSecret(key);
  }
  return invoke<AgentSecretStatus[]>("delete_agent_secret_cmd", { key });
}

export async function listenAgentRunEvents(
  callback: (payload: AgentRunStreamPayload) => void
): Promise<() => void> {
  if (!isTauriRuntime()) {
    const { previewListenAgentRunEvents } = await import("../preview/agentRunner");
    return previewListenAgentRunEvents(callback);
  }
  const { listen } = await import("@tauri-apps/api/event");
  return listen<AgentRunStreamPayload>("agent-run-event", (event) => {
    callback(event.payload);
  });
}
