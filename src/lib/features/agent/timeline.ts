import type { AgentRunEventRecord } from "$lib/domain/types";
import type { IconName } from "$lib/shared/iconNames";

export type ToolCategory = "karsabase" | "shell" | "read" | "write" | "search" | "other";
export type ToolRunState = "running" | "done" | "error";

export interface NormalizedToolCall {
  id: number;
  name: string;
  category: ToolCategory;
  icon: IconName;
  summary: string;
  state: ToolRunState;
}

export type TimelineEntry =
  | { kind: "user"; key: string; text: string; ts: number; isFirstUser: boolean }
  | { kind: "assistant"; key: string; text: string; ts: number }
  | {
      kind: "tool_group";
      key: string;
      tools: NormalizedToolCall[];
      summary: string;
      errorCount: number;
      runningCount: number;
      latestActive: NormalizedToolCall | null;
    }
  | { kind: "raw_step"; key: string; label: string }
  | { kind: "raw_stderr"; key: string; text: string };

const QUESTIONS_FENCE_RE = /```karsabase-questions[\s\S]*?```/gi;

export function stripQuestionsFence(text: string): string {
  return text.replace(QUESTIONS_FENCE_RE, "").replace(/\n{3,}/g, "\n\n").trim();
}

export function parseEventPayload(ev: AgentRunEventRecord): Record<string, unknown> {
  try {
    const parsed = JSON.parse(ev.payload_json);
    return parsed && typeof parsed === "object" ? (parsed as Record<string, unknown>) : {};
  } catch {
    return { text: ev.payload_json };
  }
}

export function classifyTool(name: string, summary: string): {
  category: ToolCategory;
  icon: IconName;
} {
  const n = name.toLowerCase();
  const s = summary.toLowerCase();
  if (s.includes("karsabase-cli") || n.includes("karsabase")) {
    return { category: "karsabase", icon: "sparkles" };
  }
  if (
    n.includes("shell") ||
    n.includes("bash") ||
    n.includes("cmd") ||
    n.includes("exec") ||
    n.includes("terminal") ||
    n.includes("command")
  ) {
    return { category: "shell", icon: "terminal" };
  }
  if (n.includes("grep") || n.includes("glob") || n.includes("search") || n.includes("find")) {
    return { category: "search", icon: "search" };
  }
  if (
    n.includes("write") ||
    n.includes("edit") ||
    n.includes("patch") ||
    n.includes("replace") ||
    n.includes("create") ||
    n.includes("delete")
  ) {
    return { category: "write", icon: "edit" };
  }
  if (n.includes("read") || n.includes("view") || n.includes("list") || n.includes("cat")) {
    return { category: "read", icon: "page" };
  }
  return { category: "other", icon: "code" };
}

function normalizeToolState(raw: unknown): ToolRunState {
  const s = String(raw ?? "").toLowerCase();
  if (s === "error" || s === "failed" || s === "err") return "error";
  if (s === "running" || s === "pending" || s === "started" || s === "in_progress") {
    return "running";
  }
  return "done";
}

function isResultOnlyToolName(name: string): boolean {
  const n = name.toLowerCase();
  return n === "tool_result" || n === "tool" || n === "result" || n === "";
}

export function buildTimeline(
  events: AgentRunEventRecord[],
  showRawOutput: boolean,
  isRunActive = false
): TimelineEntry[] {
  const out: TimelineEntry[] = [];
  let toolBuf: NormalizedToolCall[] = [];
  let seenUser = false;

  const flushTools = () => {
    if (toolBuf.length === 0) return;

    // If the run itself is no longer active, finalize any leftover running tool calls
    // (some CLIs only emit start events or terminate abruptly).
    const finalized: NormalizedToolCall[] = toolBuf.map((t) =>
      !isRunActive && t.state === "running" ? { ...t, state: "done" } : t
    );

    const counts = new Map<string, number>();
    let errorCount = 0;
    let runningCount = 0;
    let latestActive: NormalizedToolCall | null = null;

    for (const t of finalized) {
      const label = t.category === "karsabase" ? "karsabase" : t.name;
      counts.set(label, (counts.get(label) ?? 0) + 1);
      if (t.state === "error") errorCount++;
      if (t.state === "running") {
        runningCount++;
        latestActive = t;
      }
    }

    const breakdown = [...counts.entries()]
      .sort((a, b) => b[1] - a[1])
      .slice(0, 3)
      .map(([n, c]) => (c > 1 ? `${c} ${n}` : n))
      .join(", ");

    out.push({
      kind: "tool_group",
      key: `tg-${finalized[0].id}`,
      tools: finalized,
      summary: breakdown,
      errorCount,
      runningCount,
      latestActive,
    });
    toolBuf = [];
  };

  const pushAssistantText = (rawText: string, evId: number, ts: number, fromStatus = false) => {
    const cleaned = stripQuestionsFence(rawText);
    if (!cleaned) return;

    const last = out[out.length - 1];
    if (last && last.kind === "assistant") {
      if (fromStatus) {
        // Suppress duplicate final `result`/`status` frames that echo the last assistant text.
        const normLast = last.text.trim();
        if (normLast === cleaned || normLast.endsWith(cleaned) || cleaned.endsWith(normLast)) {
          if (cleaned.length > normLast.length) {
            last.text = cleaned;
          }
          return;
        }
      }
      last.text = `${last.text}\n\n${cleaned}`;
      last.ts = ts;
      return;
    }

    out.push({
      kind: "assistant",
      key: `asst-${evId}`,
      text: cleaned,
      ts,
    });
  };

  for (const ev of events) {
    const data = parseEventPayload(ev);

    if (ev.kind === "tool") {
      const rawName = String(data.name ?? "tool").trim() || "tool";
      const summary = String(data.summary ?? "").trim();
      const state = normalizeToolState(data.state);

      // Pair completion events (`done`/`error`) back onto the last open `running` tool call
      // (fixes `agy` tool_use + tool_result and `codex` item.started + item.completed double counting).
      if (state !== "running" && toolBuf.length > 0) {
        let matchIdx = -1;
        for (let i = toolBuf.length - 1; i >= 0; i--) {
          const cand = toolBuf[i];
          if (cand.state !== "running") continue;
          if (
            cand.name.toLowerCase() === rawName.toLowerCase() ||
            isResultOnlyToolName(rawName)
          ) {
            matchIdx = i;
            break;
          }
        }
        if (matchIdx >= 0) {
          const prev = toolBuf[matchIdx];
          const mergedSummary = summary || prev.summary;
          const classified = classifyTool(prev.name, mergedSummary);
          toolBuf[matchIdx] = {
            ...prev,
            summary: mergedSummary,
            state,
            category: classified.category,
            icon: classified.icon,
          };
          continue;
        }
      }

      const classified = classifyTool(rawName, summary);
      toolBuf.push({
        id: ev.id,
        name: rawName,
        category: classified.category,
        icon: classified.icon,
        summary,
        state,
      });
      continue;
    }

    if (ev.kind === "user") {
      flushTools();
      const text = String(data.text ?? "").trim();
      if (text) {
        out.push({
          kind: "user",
          key: `u-${ev.id}`,
          text,
          ts: ev.ts,
          isFirstUser: !seenUser,
        });
        seenUser = true;
      }
      continue;
    }

    if (ev.kind === "message") {
      flushTools();
      pushAssistantText(String(data.text ?? ""), ev.id, ev.ts, false);
      continue;
    }

    if (ev.kind === "status") {
      const text = String(data.text ?? "").trim();
      if (text) {
        flushTools();
        pushAssistantText(text, ev.id, ev.ts, true);
      }
      continue;
    }

    if (ev.kind === "question") {
      // Rendered by AgentQuestionCard; flush tools so ordering is clean.
      flushTools();
      continue;
    }

    if (showRawOutput) {
      if (ev.kind === "session") {
        flushTools();
        out.push({ kind: "raw_step", key: `sess-${ev.id}`, label: "Session connected" });
      } else if (ev.kind === "step") {
        flushTools();
        out.push({
          kind: "raw_step",
          key: `step-${ev.id}`,
          label: String(data.label ?? data.type ?? "step"),
        });
      } else if (ev.kind === "stderr") {
        const text = String(data.text ?? "").trim();
        if (text) {
          flushTools();
          out.push({ kind: "raw_stderr", key: `err-${ev.id}`, text });
        }
      }
    }
  }

  flushTools();
  return out;
}

export function modeLabel(mode: string): string {
  switch (mode) {
    case "architect":
      return "Architect";
    case "roadmap":
      return "Roadmap";
    case "task_build":
      return "Task Build";
    default:
      return "Chat";
  }
}

export function statusLabel(status: string): string {
  switch (status) {
    case "running":
      return "Running";
    case "completed":
      return "Completed";
    case "failed":
      return "Failed";
    case "cancelled":
      return "Cancelled";
    case "waiting_input":
      return "Needs input";
    default:
      return status;
  }
}

export function shortModelName(model: string): string {
  const trimmed = model.trim();
  if (!trimmed) return "Default";
  const slash = trimmed.lastIndexOf("/");
  return slash >= 0 ? trimmed.slice(slash + 1) : trimmed;
}

export function formatRelativeTime(unixSec: number, nowSec = Math.floor(Date.now() / 1000)): string {
  const diff = Math.max(0, nowSec - unixSec);
  if (diff < 60) return "just now";
  if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
  if (diff < 86400) return `${Math.floor(diff / 3600)}h ago`;
  return `${Math.floor(diff / 86400)}d ago`;
}

export function formatElapsed(seconds: number): string {
  const s = Math.max(0, Math.floor(seconds));
  if (s < 60) return `${s}s`;
  const m = Math.floor(s / 60);
  const rem = s % 60;
  return `${m}m ${rem}s`;
}
