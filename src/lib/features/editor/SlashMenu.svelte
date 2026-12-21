<script lang="ts" module>
  import type { BlockType, BlockTypeMeta } from "$lib/domain/types";
  import type { CodeProps } from "$lib/codeHighlight";

  export interface SlashMenuItem extends BlockTypeMeta {
    key?: string;
    codePreset?: Partial<CodeProps>;
  }
</script>

<script lang="ts">
  interface Props {
    items: SlashMenuItem[];
    selectedIndex: number;
    onSelect: (blockType: BlockType, codePreset?: Partial<CodeProps>) => void;
  }

  let { items, selectedIndex, onSelect }: Props = $props();
  let optionRefs: (HTMLButtonElement | null)[] = [];

  $effect(() => {
    const el = optionRefs[selectedIndex];
    el?.scrollIntoView({ block: "nearest" });
  });
</script>

<div class="slash-menu" role="listbox" aria-label="Block types">
  <div class="menu-header">Turn into block</div>
  {#if items.length === 0}
    <div class="menu-empty">No matching block types</div>
  {:else}
    {#each items as item, idx (item.key ?? item.id)}
      <button
        bind:this={optionRefs[idx]}
        type="button"
        role="option"
        aria-selected={idx === selectedIndex}
        class="menu-option"
        class:active={idx === selectedIndex}
        onmousedown={(e) => {
          e.preventDefault();
          onSelect(item.id, item.codePreset);
        }}
      >
        <span class="badge">{item.shortcut}</span>
        <span class="meta">
          <span class="label">{item.label}</span>
          <span class="desc">{item.description}</span>
        </span>
      </button>
    {/each}
  {/if}
</div>

<style>
  .slash-menu {
    position: absolute;
    top: calc(100% + 4px);
    left: 28px;
    z-index: 40;
    width: 260px;
    max-height: 296px;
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
    animation: slashPopIn var(--dur-fast) var(--ease-out);
  }

  @keyframes slashPopIn {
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
    gap: 10px;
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

  .badge {
    width: 28px;
    height: 26px;
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 5px;
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    font-family: var(--font-mono);
    font-size: 11px;
    font-weight: 600;
    color: var(--accent-violet);
  }

  .meta {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .label {
    font-size: 13px;
    font-weight: 500;
    line-height: 1.25;
  }

  .desc {
    font-size: 11px;
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
