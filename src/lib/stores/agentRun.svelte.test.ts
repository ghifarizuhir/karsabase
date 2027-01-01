import { describe, expect, it, vi } from "vitest";
import { AgentRunStore } from "./agentRun.svelte";

describe("AgentRunStore", () => {
  it("tracks streamed events, session id, completion, and workspace refresh", () => {
    const onWorkspaceMutated = vi.fn();
    const store = new AgentRunStore({ onWorkspaceMutated });

    store.runsBySpace = {
      "space-1": [
        {
          id: "run-1",
          space_id: "space-1",
          mode: "custom",
          target_object_id: null,
          adapter: "opencode",
          model: null,
          external_session_id: null,
          status: "running",
          prompt_summary: "Draw arch board",
          error_message: null,
          started_at: 100,
          finished_at: null,
        },
      ],
    };

    store.handleStreamEvent({
      run_id: "run-1",
      space_id: "space-1",
      status: "running",
      external_session_id: "ses_123",
      event: {
        id: 1,
        run_id: "run-1",
        ts: 101,
        kind: "tool",
        payload_json: JSON.stringify({ name: "bash", summary: "karsabase-cli board add-card" }),
      },
      error_message: null,
      workspace_dirty: true,
    });

    expect(store.activeRunForSpace("space-1")?.external_session_id).toBe("ses_123");
    expect(store.eventsForRun("run-1")).toHaveLength(1);
    expect(onWorkspaceMutated).toHaveBeenCalledWith("space-1");

    // Duplicate event IDs are ignored.
    store.handleStreamEvent({
      run_id: "run-1",
      space_id: "space-1",
      status: "running",
      external_session_id: "ses_123",
      event: {
        id: 1,
        run_id: "run-1",
        ts: 101,
        kind: "tool",
        payload_json: "{}",
      },
      error_message: null,
      workspace_dirty: false,
    });
    expect(store.eventsForRun("run-1")).toHaveLength(1);

    store.handleStreamEvent({
      run_id: "run-1",
      space_id: "space-1",
      status: "completed",
      external_session_id: "ses_123",
      event: null,
      error_message: null,
      workspace_dirty: false,
    });

    expect(store.activeRunForSpace("space-1")).toBeNull();
    expect(store.selectedRun("space-1")?.status).toBe("completed");
    expect(store.selectedRun("space-1")?.finished_at).not.toBeNull();
  });

  it("extracts waiting_input questions and finds lastRunForTarget", () => {
    const store = new AgentRunStore();
    store.runsBySpace = {
      "space-1": [
        {
          id: "run-task-2",
          space_id: "space-1",
          mode: "task_build",
          target_object_id: "task-9",
          adapter: "agy",
          model: null,
          external_session_id: "conv-9",
          status: "waiting_input",
          prompt_summary: "Build auth",
          error_message: null,
          started_at: 200,
          finished_at: 210,
        },
      ],
    };
    store.eventsByRun = {
      "run-task-2": [
        {
          id: 10,
          run_id: "run-task-2",
          ts: 205,
          kind: "question",
          payload_json: JSON.stringify({
            questions: [{ id: "q1", question: "Auth method?", options: ["JWT", "Session"] }],
          }),
        },
      ],
    };

    expect(store.lastRunForTarget("space-1", "task-9")?.id).toBe("run-task-2");
    expect(store.lastRunForTarget("space-1", "missing")).toBeNull();
    expect(store.questionsForRun("run-task-2")).toHaveLength(1);
    expect(store.questionsForRun("run-task-2")[0].question).toBe("Auth method?");
  });
});
