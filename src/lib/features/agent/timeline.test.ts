import { describe, expect, it } from "vitest";
import type { AgentRunEventRecord } from "$lib/domain/types";
import {
  buildTimeline,
  formatElapsed,
  formatRelativeTime,
  shortModelName,
  stripQuestionsFence,
} from "./timeline";

function ev(id: number, kind: string, payload: Record<string, unknown>, ts = 1000): AgentRunEventRecord {
  return {
    id,
    run_id: "r1",
    ts,
    kind,
    payload_json: JSON.stringify(payload),
  };
}

describe("agent timeline normalization", () => {
  it("strips karsabase-questions fenced blocks from assistant markdown", () => {
    const raw = `Let's clarify two things first.\n\n\`\`\`karsabase-questions\n{"questions":[{"id":"q1","question":"Stack?","options":["TS"]}]}\n\`\`\`\n\nReply above!`;
    expect(stripQuestionsFence(raw)).toBe("Let's clarify two things first.\n\nReply above!");
  });

  it("merges consecutive assistant messages and suppresses duplicate status text", () => {
    const items = buildTimeline(
      [
        ev(1, "user", { text: "Inspect workspace" }),
        ev(2, "message", { text: "## Summary" }),
        ev(3, "message", { text: "All good." }),
        ev(4, "status", { text: "All good." }),
      ],
      false
    );

    expect(items).toHaveLength(2);
    expect(items[0].kind).toBe("user");
    expect(items[1].kind).toBe("assistant");
    if (items[1].kind === "assistant") {
      expect(items[1].text).toBe("## Summary\n\nAll good.");
    }
  });

  it("pairs running tool_use with done tool_result without double counting", () => {
    const items = buildTimeline(
      [
        ev(1, "tool", { name: "shell", summary: "karsabase-cli doc list", state: "running" }),
        ev(2, "tool", { name: "tool_result", summary: "", state: "done" }),
        ev(3, "tool", { name: "read", summary: "README.md", state: "running" }),
        ev(4, "tool", { name: "read", summary: "README.md", state: "error" }),
      ],
      false,
      true
    );

    expect(items).toHaveLength(1);
    const grp = items[0];
    expect(grp.kind).toBe("tool_group");
    if (grp.kind === "tool_group") {
      expect(grp.tools).toHaveLength(2);
      expect(grp.tools[0].category).toBe("karsabase");
      expect(grp.tools[0].state).toBe("done");
      expect(grp.tools[1].state).toBe("error");
      expect(grp.errorCount).toBe(1);
      expect(grp.runningCount).toBe(0);
    }
  });

  it("hides session/step/stderr unless showRawOutput is true", () => {
    const rawEvents = [
      ev(1, "session", { id: "s1" }),
      ev(2, "step", { label: "step_start" }),
      ev(3, "stderr", { text: "warn: minor" }),
    ];
    expect(buildTimeline(rawEvents, false)).toHaveLength(0);
    expect(buildTimeline(rawEvents, true)).toHaveLength(3);
  });

  it("formats model names, relative times, and elapsed durations", () => {
    expect(shortModelName("opencode/deepseek-v4.1-flash-free")).toBe("deepseek-v4.1-flash-free");
    expect(shortModelName("")).toBe("Default");
    expect(formatRelativeTime(1000, 1020)).toBe("just now");
    expect(formatRelativeTime(1000, 1300)).toBe("5m ago");
    expect(formatElapsed(75)).toBe("1m 15s");
  });
});
