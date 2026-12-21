<script lang="ts">
  import { tick } from "svelte";
  import Icon from "$lib/components/Icon.svelte";
  import LanguageIcon from "$lib/components/LanguageIcon.svelte";
  import type { CodeLanguage } from "$lib/codeHighlight";
  import { filterLanguages } from "./editorKeys";

  interface Props {
    language: CodeLanguage;
    label: string;
    variant?: "code" | "mermaid";
    open?: boolean;
    onSelect: (langId: CodeLanguage) => void;
  }

  let {
    language,
    label,
    variant = "code",
    open = $bindable(false),
    onSelect,
  }: Props = $props();

  let query = $state("");
  let searchEl = $state<HTMLInputElement | null>(null);
  let filtered = $derived(filterLanguages(query));

  /** Closes the popover if open. Returns true when it was open (for Escape handling). */
  export function close(): boolean {
    if (!open) return false;
    open = false;
    query = "";
    return true;
  }

  function handleWindowClick() {
    close();
  }

  async function toggle(e: MouseEvent) {
    e.stopPropagation();
    if (open) {
      close();
      return;
    }
    open = true;
    query = "";
    await tick();
    searchEl?.focus();
  }

  function select(langId: CodeLanguage) {
    onSelect(langId);
    open = false;
    query = "";
  }
</script>

<svelte:window onclick={handleWindowClick} />

<div class={`popover-anchor lang-picker variant-${variant}`}>
  <button
    type="button"
    class="lang-trigger"
    class:active={open}
    title="Select language"
    onclick={toggle}
  >
    <LanguageIcon lang={language} size={15} />
    <span class="lang-label">{label}</span>
    <Icon name="chevron-down" size={12} />
  </button>

  {#if open}
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="cb-popover lang-popover" onclick={(e) => e.stopPropagation()}>
      <input
        bind:this={searchEl}
        type="text"
        class="lang-search"
        placeholder="Filter language..."
        bind:value={query}
        onkeydown={(e) => {
          if (e.key === "Escape") {
            e.stopPropagation();
            close();
          } else if (e.key === "Enter" && filtered.length > 0) {
            e.preventDefault();
            select(filtered[0].id);
          }
        }}
      />
      <div class="lang-list">
        {#if filtered.length === 0}
          <div class="lang-empty">No matching language</div>
        {:else}
          {#each filtered as item (item.id)}
            <button
              type="button"
              class="lang-option"
              class:selected={language === item.id}
              onclick={() => select(item.id)}
            >
              <LanguageIcon lang={item.id} size={15} />
              <span class="lang-opt-name">{item.label}</span>
              <span class="lang-opt-short">{item.short}</span>
            </button>
          {/each}
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .popover-anchor {
    position: relative;
    display: inline-flex;
    align-items: center;
  }

  .lang-trigger {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 24px;
    padding: 0 7px;
    border-radius: 6px;
    font-size: 12px;
    font-weight: 500;
    color: var(--text-primary);
    background: rgba(var(--ink-rgb), 0.04);
    border: 1px solid rgba(var(--ink-rgb), 0.07);
    white-space: nowrap;
  }

  .lang-trigger:hover,
  .lang-trigger.active {
    background: rgba(var(--ink-rgb), 0.1);
    border-color: rgba(var(--ink-rgb), 0.15);
  }

  .lang-label {
    letter-spacing: 0.01em;
  }

  .cb-popover {
    position: absolute;
    top: calc(100% + 6px);
    left: 0;
    z-index: 60;
    background: var(--bg-elevated);
    border: 1px solid var(--border-strong);
    border-radius: 10px;
    box-shadow: var(--shadow-panel);
    padding: 6px;
    transform-origin: top left;
    animation: cbPopIn var(--dur-fast) var(--ease-out);
  }

  @keyframes cbPopIn {
    from {
      opacity: 0;
      transform: translateY(-4px) scale(0.97);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .lang-popover {
    width: 224px;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .lang-search {
    width: 100%;
    padding: 5px 8px;
    border-radius: 6px;
    border: 1px solid rgba(var(--ink-rgb), 0.09);
    background: rgba(0, 0, 0, 0.28);
    color: var(--text-primary);
    font-size: 12px;
    outline: none;
  }

  .lang-search:focus {
    border-color: rgba(96, 165, 250, 0.55);
  }

  .lang-list {
    max-height: 240px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .lang-empty {
    padding: 8px;
    font-size: 12px;
    color: var(--text-muted);
    text-align: center;
  }

  .lang-option {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 5px 8px;
    border-radius: 6px;
    font-size: 12.5px;
    color: var(--text-primary);
    text-align: left;
  }

  .lang-option:hover {
    background: rgba(var(--ink-rgb), 0.08);
  }

  .lang-option.selected {
    background: rgba(59, 130, 246, 0.18);
    color: #93c5fd;
  }

  .lang-opt-name {
    flex: 1;
    min-width: 0;
  }

  .lang-opt-short {
    font-family: var(--font-mono);
    font-size: 10px;
    color: var(--text-muted);
  }

  /* Mermaid header variant */
  .variant-mermaid .lang-trigger {
    border: 1px solid transparent;
    background: transparent;
    color: var(--cb-fg);
    font-weight: 550;
    cursor: pointer;
    transition:
      background-color var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out);
  }

  .variant-mermaid .lang-trigger:hover,
  .variant-mermaid .lang-trigger.active {
    background: rgba(var(--ink-rgb), 0.07);
    border-color: rgba(var(--ink-rgb), 0.1);
  }

  .variant-mermaid .cb-popover {
    z-index: 40;
    width: 224px;
    padding: 6px;
    border-radius: 10px;
    background: #1d1e24;
    border: 1px solid rgba(var(--ink-rgb), 0.12);
    box-shadow: 0 14px 34px rgba(0, 0, 0, 0.48);
    animation: none;
    transform-origin: initial;
  }

  .variant-mermaid .lang-popover {
    gap: 0;
  }

  .variant-mermaid .lang-search {
    height: 28px;
    padding: 0 8px;
    margin-bottom: 6px;
    background: rgba(0, 0, 0, 0.25);
  }

  .variant-mermaid .lang-search:focus {
    border-color: rgba(var(--ink-rgb), 0.09);
  }

  .variant-mermaid .lang-empty {
    padding: 10px 8px;
  }

  .variant-mermaid .lang-option {
    padding: 6px 8px;
    border: 0;
    background: transparent;
    color: var(--text-secondary);
    font-size: 12px;
    cursor: pointer;
  }

  .variant-mermaid .lang-option:hover,
  .variant-mermaid .lang-option.selected {
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-primary);
  }
</style>
