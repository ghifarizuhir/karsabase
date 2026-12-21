<script lang="ts">
  import type { ObjectSummary } from "$lib/domain/types";

  interface Props {
    items: ObjectSummary[];
    selectedIndex: number;
    onSelect: (obj: ObjectSummary) => void;
  }

  let { items, selectedIndex, onSelect }: Props = $props();
  let optionRefs: (HTMLButtonElement | null)[] = [];

  $effect(() => {
    const el = optionRefs[selectedIndex];
    el?.scrollIntoView({ block: "nearest" });
  });
</script>

<div class="mention-menu" role="listbox" aria-label="Mention object">
  <div class="menu-header">Link to object</div>
  {#if items.length === 0}
    <div class="menu-empty">No matching objects</div>
  {:else}
    {#each items as obj, idx (obj.id)}
      <button
        bind:this={optionRefs[idx]}
        type="button"
        role="option"
        aria-selected={idx === selectedIndex}
        class="menu-option"
        class:active={idx === selectedIndex}
        onmousedown={(e) => {
          e.preventDefault();
          onSelect(obj);
        }}
      >
        <span class="at-icon">@</span>
        <span class="title">{obj.title || "Untitled"}</span>
      </button>
    {/each}
  {/if}
</div>

<style>
  .mention-menu {
    position: absolute;
    top: calc(100% + 4px);
    left: 28px;
    z-index: 40;
    width: 260px;
    max-height: 240px;
    overflow-y: auto;
    background: var(--bg-surface);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-md);
    padding: 6px;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.5);
    display: flex;
    flex-direction: column;
    gap: 2px;
    transform-origin: top left;
    animation: mentionPopIn var(--dur-fast) var(--ease-out);
  }

  @keyframes mentionPopIn {
    from {
      opacity: 0;
      transform: translateY(-4px) scale(0.97);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .menu-header {
    font-size: 10px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
    padding: 4px 8px;
  }

  .menu-empty {
    padding: 8px;
    font-size: 12px;
    color: var(--text-muted);
  }

  .menu-option {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 6px 8px;
    border-radius: var(--radius-sm);
    text-align: left;
    color: var(--text-primary);
  }

  .menu-option:hover,
  .menu-option.active {
    background: var(--bg-surface-hover);
  }

  .at-icon {
    width: 20px;
    height: 20px;
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 999px;
    background: rgba(96, 165, 250, 0.16);
    color: var(--accent-blue);
    font-size: 12px;
    font-weight: 600;
  }

  .title {
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
