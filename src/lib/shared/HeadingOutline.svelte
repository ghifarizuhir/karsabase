<script lang="ts" module>
  export interface HeadingOutlineItem {
    id: string;
    level: 1 | 2 | 3;
    text: string;
  }
</script>

<script lang="ts">
  interface Props {
    headings: HeadingOutlineItem[];
    activeId: string | null;
    onSelect: (id: string) => void;
  }

  let { headings, activeId, onSelect }: Props = $props();
  let hovered = $state(false);
  let focusedWithin = $state(false);
  const expanded = $derived(hovered || focusedWithin);

  function tickWidth(level: 1 | 2 | 3): number {
    if (level === 1) return 18;
    if (level === 2) return 12;
    return 8;
  }
</script>

{#if headings.length > 0}
  <nav
    class="heading-outline"
    class:expanded
    aria-label="Page outline"
    onmouseenter={() => (hovered = true)}
    onmouseleave={() => (hovered = false)}
    onfocusin={() => (focusedWithin = true)}
    onfocusout={(e) => {
      const next = e.relatedTarget as Node | null;
      if (!next || !(e.currentTarget as HTMLElement).contains(next)) {
        focusedWithin = false;
      }
    }}
  >
    <div class="outline-ticks" aria-hidden={expanded}>
      {#each headings as h (h.id)}
        <button
          type="button"
          class="tick-btn"
          class:active={activeId === h.id}
          title={h.text}
          tabindex={expanded ? -1 : 0}
          onclick={() => onSelect(h.id)}
        >
          <span
            class="tick-bar"
            class:h1={h.level === 1}
            class:h2={h.level === 2}
            class:h3={h.level === 3}
            style={`width: ${tickWidth(h.level)}px`}
          ></span>
        </button>
      {/each}
    </div>

    <div class="outline-popover" aria-hidden={!expanded}>
      <div class="outline-list">
        {#each headings as h (h.id)}
          <button
            type="button"
            class="outline-item level-{h.level}"
            class:active={activeId === h.id}
            tabindex={expanded ? 0 : -1}
            title={h.text}
            onclick={() => onSelect(h.id)}
          >
            <span class="outline-level">H{h.level}</span>
            <span class="outline-text">{h.text}</span>
          </button>
        {/each}
      </div>
    </div>
  </nav>
{/if}

<style>
  .heading-outline {
    position: absolute;
    right: 12px;
    top: 50%;
    transform: translateY(-50%);
    z-index: 20;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    max-height: min(60vh, 420px);
    user-select: none;
  }

  .outline-ticks {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 2px;
    padding: 6px 2px;
    max-height: min(60vh, 420px);
    overflow-y: auto;
    scrollbar-width: none;
    transition: opacity 140ms var(--ease-out);
  }

  .outline-ticks::-webkit-scrollbar {
    display: none;
  }

  .heading-outline.expanded .outline-ticks {
    opacity: 0;
    pointer-events: none;
  }

  .tick-btn {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding: 4px 2px;
    border-radius: 999px;
    cursor: pointer;
    transform: none;
  }

  .tick-btn:active:not(:disabled) {
    transform: none;
  }

  .tick-bar {
    display: block;
    height: 2px;
    border-radius: 999px;
    background: rgba(var(--ink-rgb), 0.2);
    transition:
      background-color 140ms var(--ease-out),
      opacity 140ms var(--ease-out),
      transform 140ms var(--ease-out);
  }

  .tick-btn:hover .tick-bar {
    background: rgba(255, 255, 255, 0.65);
  }

  .tick-btn.active .tick-bar {
    background: var(--text-primary);
    height: 2.5px;
  }

  .outline-popover {
    position: absolute;
    right: 0;
    top: 50%;
    transform: translateY(-50%) translateX(6px) scale(0.97);
    transform-origin: right center;
    width: 224px;
    max-height: min(56vh, 380px);
    overflow-y: auto;
    padding: 6px;
    border-radius: var(--radius-md);
    background: rgba(28, 28, 30, 0.94);
    border: 1px solid var(--border-strong);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.5);
    backdrop-filter: blur(10px);
    opacity: 0;
    pointer-events: none;
    transition:
      opacity 150ms var(--ease-out),
      transform 160ms var(--ease-out);
  }

  .heading-outline.expanded .outline-popover {
    opacity: 1;
    pointer-events: auto;
    transform: translateY(-50%) translateX(0) scale(1);
  }

  .outline-list {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .outline-item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    text-align: left;
    padding: 4px 8px;
    border-radius: var(--radius-sm);
    font-size: 11.5px;
    line-height: 1.35;
    color: var(--text-secondary);
    cursor: pointer;
    transform: none;
  }

  .outline-item:active:not(:disabled) {
    transform: scale(0.99);
  }

  .outline-item.level-1 {
    font-weight: 550;
    color: rgba(236, 236, 236, 0.85);
    padding-left: 8px;
  }

  .outline-item.level-2 {
    padding-left: 16px;
    font-size: 11px;
  }

  .outline-item.level-3 {
    padding-left: 24px;
    font-size: 10.5px;
    color: var(--text-muted);
  }

  .outline-item:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .outline-item.active {
    color: var(--text-primary);
    background: rgba(var(--ink-rgb), 0.08);
  }

  .outline-level {
    flex-shrink: 0;
    font-family: var(--font-mono);
    font-size: 9.5px;
    font-weight: 600;
    letter-spacing: -0.02em;
    color: var(--text-muted);
    opacity: 0.85;
    line-height: 1;
    transition: color 140ms var(--ease-out), opacity 140ms var(--ease-out);
  }

  .outline-item:hover .outline-level {
    color: var(--text-secondary);
    opacity: 1;
  }

  .outline-item.active .outline-level {
    color: var(--accent-blue);
    opacity: 1;
  }

  .outline-text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
