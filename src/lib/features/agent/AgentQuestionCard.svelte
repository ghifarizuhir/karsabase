<script lang="ts">
  import type { AgentQuestionItem } from "$lib/domain/types";

  interface Props {
    questions: AgentQuestionItem[];
    mode?: string;
    disabled?: boolean;
    onSubmitAnswers: (formattedReply: string) => void | Promise<void>;
  }

  let { questions, mode = "custom", disabled = false, onSubmitAnswers }: Props = $props();

  let selected = $state<Record<string, string>>({});
  let notes = $state<Record<string, string>>({});

  let hasAnyAnswer = $derived(
    questions.some(
      (q) =>
        Boolean(selected[q.id]?.trim()) || Boolean(notes[q.id]?.trim())
    )
  );

  let headerText = $derived(
    mode === "architect"
      ? "Clarify before drawing the board"
      : "Agent needs your input"
  );

  function toggleOption(qId: string, opt: string) {
    selected = {
      ...selected,
      [qId]: selected[qId] === opt ? "" : opt,
    };
  }

  function submit() {
    if (disabled || !hasAnyAnswer) return;
    const lines = questions.map((q, idx) => {
      const choice = selected[q.id]?.trim();
      const note = notes[q.id]?.trim();
      const answer = [choice, note].filter(Boolean).join(" — ") || "(no preference)";
      return `${idx + 1}. ${q.question}\n   Answer: ${answer}`;
    });
    const preamble =
      mode === "architect"
        ? "Here are my answers. Please proceed to create the Project Brief and Architecture Map board using karsabase-cli:"
        : "Here are my answers. Please proceed:";
    const reply = `${preamble}\n\n${lines.join("\n")}`;
    void onSubmitAnswers(reply);
  }
</script>

<div class="question-card">
  <div class="q-header">{headerText}</div>
  {#each questions as q, idx (q.id)}
    <div class="q-block">
      <div class="q-title-row">
        <span class="q-num">{idx + 1}</span>
        <span class="q-text">{q.question}</span>
      </div>
      {#if q.options && q.options.length > 0}
        <div class="q-options">
          {#each q.options as opt (opt)}
            <button
              type="button"
              class="q-opt"
              class:active={selected[q.id] === opt}
              {disabled}
              onclick={() => toggleOption(q.id, opt)}
            >
              {opt}
            </button>
          {/each}
        </div>
      {/if}
      <input
        type="text"
        class="q-note"
        placeholder="Other or extra detail (optional)…"
        {disabled}
        value={notes[q.id] ?? ""}
        oninput={(e) =>
          (notes = {
            ...notes,
            [q.id]: (e.currentTarget as HTMLInputElement).value,
          })}
        onkeydown={(e) => {
          if (e.key === "Enter" && hasAnyAnswer) {
            e.preventDefault();
            submit();
          }
        }}
      />
    </div>
  {/each}

  <button
    type="button"
    class="q-submit"
    disabled={disabled || !hasAnyAnswer}
    onclick={submit}
  >
    Send Answers &amp; Continue
  </button>
</div>

<style>
  .question-card {
    padding: 12px;
    border-radius: 10px;
    border: 1px solid var(--status-info-border);
    background: var(--status-info-bg);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .q-header {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--status-info-fg);
  }

  .q-block {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .q-title-row {
    display: flex;
    align-items: baseline;
    gap: 6px;
  }

  .q-num {
    display: inline-grid;
    place-items: center;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-secondary);
    font-size: 10px;
    font-weight: 600;
    flex-shrink: 0;
  }

  .q-text {
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text-primary);
    line-height: 1.4;
  }

  .q-options {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .q-opt {
    padding: 4px 9px;
    border-radius: 6px;
    border: 1px solid var(--border-strong);
    background: var(--bg-input);
    color: var(--text-secondary);
    font-size: 11.5px;
    font-family: inherit;
    cursor: pointer;
  }

  .q-opt:hover:not(:disabled) {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .q-opt.active {
    background: var(--status-info-bg);
    border-color: var(--status-info-border);
    color: var(--status-info-fg);
    font-weight: 600;
  }

  .q-note {
    height: 28px;
    padding: 0 8px;
    border-radius: 6px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-input);
    color: var(--text-primary);
    font-size: 11.5px;
    font-family: inherit;
  }

  .q-submit {
    height: 30px;
    border-radius: 7px;
    border: none;
    background: var(--text-primary);
    color: var(--bg-canvas);
    font-size: 12px;
    font-weight: 600;
    font-family: inherit;
    cursor: pointer;
  }

  .q-submit:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
</style>
