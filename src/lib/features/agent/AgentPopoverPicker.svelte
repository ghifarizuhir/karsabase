<script lang="ts">
  import Icon from "$lib/shared/Icon.svelte";

  export interface PopoverOption {
    value: string;
    label: string;
    detail?: string;
    dot?: "ok" | "warn" | "info" | "danger" | "muted";
    badge?: string;
    disabled?: boolean;
  }

  interface Props {
    value: string;
    displayLabel: string;
    displayDot?: "ok" | "warn" | "info" | "danger" | "muted" | null;
    options: PopoverOption[];
    ariaLabel: string;
    direction?: "up" | "down";
    align?: "left" | "right";
    searchable?: boolean;
    searchPlaceholder?: string;
    disabled?: boolean;
    variant?: "pill" | "header";
    footerActionLabel?: string;
    onFooterAction?: () => void;
    onSelect: (value: string) => void;
  }

  let {
    value,
    displayLabel,
    displayDot = null,
    options,
    ariaLabel,
    direction = "up",
    align = "left",
    searchable = false,
    searchPlaceholder = "Filter…",
    disabled = false,
    variant = "pill",
    footerActionLabel,
    onFooterAction,
    onSelect,
  }: Props = $props();

  let open = $state(false);
  let query = $state("");
  let rootEl = $state<HTMLDivElement | null>(null);
  let searchEl = $state<HTMLInputElement | null>(null);

  let showSearch = $derived(searchable || options.length > 6);

  let filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q) return options;
    return options.filter(
      (o) =>
        o.label.toLowerCase().includes(q) ||
        o.value.toLowerCase().includes(q) ||
        (o.detail?.toLowerCase().includes(q) ?? false)
    );
  });

  function toggle() {
    if (disabled) return;
    open = !open;
    if (open) {
      query = "";
      queueMicrotask(() => searchEl?.focus());
    }
  }

  function close() {
    open = false;
    query = "";
  }

  function pick(opt: PopoverOption) {
    if (opt.disabled) return;
    onSelect(opt.value);
    close();
  }

  function handleWindowPointerDown(e: PointerEvent) {
    if (!open) return;
    if (rootEl && !rootEl.contains(e.target as Node)) {
      close();
    }
  }

  function handleWindowKeydown(e: KeyboardEvent) {
    if (open && e.key === "Escape") {
      e.stopPropagation();
      close();
    }
  }
</script>

<svelte:window onpointerdown={handleWindowPointerDown} onkeydown={handleWindowKeydown} />

<div class="picker-root" class:header-variant={variant === "header"} bind:this={rootEl}>
  <button
    type="button"
    class="picker-trigger"
    class:header={variant === "header"}
    class:open
    aria-label={ariaLabel}
    aria-haspopup="listbox"
    aria-expanded={open}
    {disabled}
    onclick={toggle}
  >
    {#if displayDot}
      <span class={`p-dot ${displayDot}`} aria-hidden="true"></span>
    {/if}
    <span class="trigger-label">{displayLabel}</span>
    <span class="trigger-chev" aria-hidden="true">
      <Icon name="chevron-down" size={11} />
    </span>
  </button>

  {#if open}
    <div
      class="picker-menu"
      class:dir-up={direction === "up"}
      class:dir-down={direction === "down"}
      class:align-right={align === "right"}
      role="listbox"
      aria-label={ariaLabel}
    >
      {#if showSearch}
        <div class="picker-search-wrap">
          <Icon name="search" size={12} color="var(--text-muted)" />
          <input
            bind:this={searchEl}
            type="text"
            class="picker-search"
            placeholder={searchPlaceholder}
            bind:value={query}
          />
        </div>
      {/if}

      <div class="picker-list">
        {#each filtered as opt (opt.value)}
          <button
            type="button"
            role="option"
            aria-selected={opt.value === value}
            class="picker-option"
            class:selected={opt.value === value}
            disabled={opt.disabled}
            onclick={() => pick(opt)}
          >
            {#if opt.dot}
              <span class={`p-dot ${opt.dot}`} aria-hidden="true"></span>
            {/if}
            <span class="opt-main">
              <span class="opt-label">{opt.label}</span>
              {#if opt.detail}
                <span class="opt-detail">{opt.detail}</span>
              {/if}
            </span>
            {#if opt.badge}
              <span class="opt-badge">{opt.badge}</span>
            {/if}
            {#if opt.value === value}
              <span class="opt-check" aria-hidden="true">
                <Icon name="check" size={12} />
              </span>
            {/if}
          </button>
        {:else}
          <div class="picker-empty">No matches</div>
        {/each}
      </div>

      {#if footerActionLabel && onFooterAction}
        <div class="picker-footer">
          <button
            type="button"
            class="picker-footer-btn"
            onclick={() => {
              onFooterAction();
              close();
            }}
          >
            <Icon name="refresh" size={11} />
            <span>{footerActionLabel}</span>
          </button>
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .picker-root {
    position: relative;
    min-width: 0;
    max-width: 100%;
  }

  .picker-root.header-variant {
    flex: 1;
  }

  .picker-trigger {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 24px;
    max-width: 100%;
    padding: 0 7px;
    border-radius: 6px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-secondary);
    font-size: 11.5px;
    font-weight: 500;
    font-family: inherit;
    cursor: pointer;
    min-width: 0;
  }

  .picker-trigger:hover:not(:disabled),
  .picker-trigger.open {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .picker-trigger:disabled {
    opacity: 0.48;
    cursor: not-allowed;
  }

  .picker-trigger.header {
    width: 100%;
    height: 28px;
    padding: 0 7px;
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text-primary);
    justify-content: flex-start;
  }

  .trigger-label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    min-width: 0;
  }

  .trigger-chev {
    display: inline-flex;
    opacity: 0.65;
    flex-shrink: 0;
  }

  .picker-menu {
    position: absolute;
    left: 0;
    min-width: 215px;
    max-width: 280px;
    border-radius: 10px;
    border: 1px solid var(--border-strong);
    background: var(--bg-elevated);
    box-shadow: var(--shadow-panel);
    z-index: 60;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .picker-menu.dir-up {
    bottom: calc(100% + 6px);
  }

  .picker-menu.dir-down {
    top: calc(100% + 5px);
  }

  .picker-menu.align-right {
    left: auto;
    right: 0;
  }

  .picker-search-wrap {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 8px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .picker-search {
    flex: 1;
    min-width: 0;
    border: none;
    background: transparent;
    color: var(--text-primary);
    font-size: 11.5px;
    font-family: inherit;
    outline: none;
  }

  .picker-search::placeholder {
    color: var(--text-muted);
  }

  .picker-list {
    max-height: 230px;
    overflow-y: auto;
    padding: 4px;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .picker-option {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 6px 8px;
    border-radius: 6px;
    text-align: left;
    font-size: 12px;
    color: var(--text-secondary);
    cursor: pointer;
    min-width: 0;
  }

  .picker-option:hover:not(:disabled) {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .picker-option.selected {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .picker-option:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .opt-main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .opt-label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 500;
  }

  .opt-detail {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 10.5px;
    color: var(--text-muted);
  }

  .opt-badge {
    font-size: 10px;
    font-weight: 600;
    padding: 1px 5px;
    border-radius: 4px;
    background: rgba(var(--ink-rgb), 0.06);
    color: var(--text-secondary);
    flex-shrink: 0;
  }

  .opt-check {
    display: inline-flex;
    color: var(--accent-blue);
    flex-shrink: 0;
  }

  .picker-empty {
    padding: 12px 8px;
    text-align: center;
    font-size: 11.5px;
    color: var(--text-muted);
  }

  .picker-footer {
    border-top: 1px solid var(--border-subtle);
    padding: 4px;
  }

  .picker-footer-btn {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 5px 8px;
    border-radius: 6px;
    font-size: 11.5px;
    color: var(--text-secondary);
  }

  .picker-footer-btn:hover {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .p-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .p-dot.ok {
    background: var(--accent-green);
  }

  .p-dot.info {
    background: var(--accent-blue);
    animation: agentPulse 1.4s ease-in-out infinite;
  }

  .p-dot.warn {
    background: var(--status-warn-fg);
  }

  .p-dot.danger {
    background: var(--status-danger-fg);
  }

  .p-dot.muted {
    background: var(--text-muted);
    opacity: 0.65;
  }
</style>
