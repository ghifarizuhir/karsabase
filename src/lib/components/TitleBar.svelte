<script lang="ts" module>
  import type { IconName } from "./Icon.svelte";

  export interface TitleBarTab {
    id: string;
    title: string;
    emoji?: string | null;
    iconName?: IconName | null;
    iconColor?: string;
  }
</script>

<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import { themeState } from "$lib/settings.svelte";
  import Icon, { iconNameForTypeKey } from "./Icon.svelte";
  import SpacesMenu from "./SpacesMenu.svelte";
  import {
    typeColorForKey,
    type CreateSpaceInput,
    type ObjectType,
    type Space,
  } from "$lib/workspace";
  import { getCurrentWindow } from "@tauri-apps/api/window";

  interface Props {
    canGoBack: boolean;
    canGoForward: boolean;
    showSidebar: boolean;
    tabOffsetPx?: number;
    tabs?: TitleBarTab[];
    activeTabId?: string | null;
    objectTypes?: ObjectType[];
    spaces?: Space[];
    activeSpaceId?: string;
    addMenuOpen?: boolean;
    spacesMenuOpen?: boolean;
    onToggleSidebar: () => void;
    onSelectSpace?: (spaceId: string) => void | Promise<void>;
    onCreateSpace?: (input: CreateSpaceInput) => Promise<Space | null>;
    onOpenCreateSpaceModal?: () => void;
    onOpenLinkedFolder?: (
      preferredName?: string,
      preferredIcon?: string
    ) => Promise<boolean>;
    onImportSpaceFolder?: (
      files: FileList,
      preferredName?: string,
      preferredIcon?: string
    ) => Promise<boolean>;
    onDeleteSpace?: (spaceId: string) => Promise<void>;
    onNavigateBack: () => void;
    onNavigateForward: () => void;
    onOpenSearch: () => void;
    onOpenSettings?: () => void;
    onSelectTab?: (tabId: string) => void;
    onCloseTab?: (tabId: string) => void;
    onCreateObject?: (typeId: string) => void;
    onOpenAllObjects?: () => void;
    onSetAddMenuOpen?: (open: boolean) => void;
    onSetSpacesMenuOpen?: (open: boolean) => void;
  }

  let {
    canGoBack,
    canGoForward,
    showSidebar,
    tabOffsetPx = 264,
    tabs = [],
    activeTabId = null,
    objectTypes = [],
    spaces = [],
    activeSpaceId = "",
    addMenuOpen = false,
    spacesMenuOpen = false,
    onToggleSidebar,
    onSelectSpace,
    onCreateSpace,
    onOpenCreateSpaceModal,
    onOpenLinkedFolder,
    onImportSpaceFolder,
    onDeleteSpace,
    onNavigateBack,
    onNavigateForward,
    onOpenSearch,
    onOpenSettings,
    onSelectTab,
    onCloseTab,
    onCreateObject,
    onOpenAllObjects,
    onSetAddMenuOpen,
    onSetSpacesMenuOpen,
  }: Props = $props();

  const isTauri =
    typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

  let isMaximized = $state(false);
  let unlistenResize: (() => void) | null = null;
  let addMenuWrapEl = $state<HTMLDivElement | null>(null);
  let brandWrapEl = $state<HTMLDivElement | null>(null);
  let tabStripEl = $state<HTMLDivElement | null>(null);

  function setMenuOpen(open: boolean) {
    if (open) onSetSpacesMenuOpen?.(false);
    onSetAddMenuOpen?.(open);
  }

  function setSpacesMenuOpen(open: boolean) {
    if (open) onSetAddMenuOpen?.(false);
    onSetSpacesMenuOpen?.(open);
  }

  function handleWindowPointerDown(e: PointerEvent) {
    const target = e.target as Node | null;
    if (addMenuOpen && target && addMenuWrapEl && !addMenuWrapEl.contains(target)) {
      setMenuOpen(false);
    }
    if (spacesMenuOpen && target && brandWrapEl && !brandWrapEl.contains(target)) {
      setSpacesMenuOpen(false);
    }
  }

  $effect(() => {
    const id = activeTabId;
    if (!id || !tabStripEl) return;
    void tick().then(() => {
      const el = tabStripEl?.querySelector(
        `[data-tab-id="${CSS.escape(id)}"]`
      ) as HTMLElement | null;
      el?.scrollIntoView({ behavior: "smooth", block: "nearest", inline: "nearest" });
    });
  });

  onMount(async () => {
    window.addEventListener("pointerdown", handleWindowPointerDown);
    if (!isTauri) return;
    try {
      const appWindow = getCurrentWindow();
      isMaximized = await appWindow.isMaximized();
      unlistenResize = await appWindow.onResized(async () => {
        try {
          isMaximized = await appWindow.isMaximized();
        } catch {
          // ignore transient resize state error
        }
      });
    } catch {
      // ignore if window handle unavailable
    }
  });

  onDestroy(() => {
    if (typeof window !== "undefined") {
      window.removeEventListener("pointerdown", handleWindowPointerDown);
    }
    unlistenResize?.();
  });

  async function handleMinimize() {
    if (!isTauri) return;
    await getCurrentWindow().minimize();
  }

  async function handleToggleMaximize() {
    if (!isTauri) return;
    const appWindow = getCurrentWindow();
    await appWindow.toggleMaximize();
    isMaximized = await appWindow.isMaximized();
  }

  async function handleClose() {
    if (!isTauri) return;
    await getCurrentWindow().close();
  }

  function handleDoubleClick(e: MouseEvent) {
    if (!isTauri) return;
    const target = e.target as HTMLElement | null;
    if (target?.closest("button, .tab-item, .add-tab-wrap, .brand-wrap")) return;
    void handleToggleMaximize();
  }

  function handleTabAuxClick(e: MouseEvent, tabId: string) {
    if (e.button === 1 && tabs.length > 1) {
      e.preventDefault();
      onCloseTab?.(tabId);
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<header
  class="titlebar"
  style={`--tab-offset: ${tabOffsetPx}px`}
  data-tauri-drag-region
  ondblclick={handleDoubleClick}
>
  <div class="tb-left" data-tauri-drag-region>
    <div class="brand-wrap" bind:this={brandWrapEl}>
      <button
        type="button"
        class="brand-btn"
        class:open={spacesMenuOpen}
        title="karsabase — Switch or manage spaces"
        aria-haspopup="menu"
        aria-expanded={spacesMenuOpen}
        onclick={() => setSpacesMenuOpen(!spacesMenuOpen)}
      >
        <svg class="brand-logo" viewBox="20 18 60 64" width="20" height="20" fill="none" aria-hidden="true">
          <defs>
            <linearGradient id="tb-kb-face" x1="20" y1="18" x2="80" y2="82" gradientUnits="userSpaceOnUse">
              {#if themeState.resolved === "light"}
                <stop offset="0%" stop-color="#18181B"/>
                <stop offset="55%" stop-color="#27272A"/>
                <stop offset="100%" stop-color="#52525B"/>
              {:else}
                <stop offset="0%" stop-color="#FFFFFF"/>
                <stop offset="55%" stop-color="#E4E4E7"/>
                <stop offset="100%" stop-color="#9F9FA8"/>
              {/if}
            </linearGradient>
            <linearGradient id="tb-kb-top" x1="0" y1="20" x2="0" y2="42" gradientUnits="userSpaceOnUse">
              <stop offset="0%" stop-color="#FFFFFF" stop-opacity={themeState.resolved === "light" ? 0.35 : 0.9}/>
              <stop offset="100%" stop-color="#FFFFFF" stop-opacity="0"/>
            </linearGradient>
          </defs>
          <path d="M25.5 22 L35.5 22 C32 40 32 60 35.5 78 L25.5 78 C24.6 78 24 77.4 24 76.5 L24 23.5 C24 22.6 24.6 22 25.5 22 Z" fill="url(#tb-kb-face)"/>
          <path d="M46.5 22 L72 22 C74.2 22 76 23.8 76 26 L76 35.8 C76 37.3 75.2 38.6 73.9 39.3 L57 48.3 C55.6 49 55.6 51 57 51.7 L73.9 60.7 C75.2 61.4 76 62.7 76 64.2 L76 74 C76 76.2 74.2 78 72 78 L46.5 78 C45.4 78 44.4 77.2 44.1 76.1 C40.5 59 40.5 41 44.1 23.9 C44.4 22.8 45.4 22 46.5 22 Z" fill="url(#tb-kb-face)"/>
          <path d="M25.5 22 L35.5 22 C32 40 32 60 35.5 78 L25.5 78 C24.6 78 24 77.4 24 76.5 L24 23.5 C24 22.6 24.6 22 25.5 22 Z" fill="none" stroke="url(#tb-kb-top)" stroke-width="1.2"/>
          <path d="M46.5 22 L72 22 C74.2 22 76 23.8 76 26 L76 35.8 C76 37.3 75.2 38.6 73.9 39.3 L57 48.3 C55.6 49 55.6 51 57 51.7 L73.9 60.7 C75.2 61.4 76 62.7 76 64.2 L76 74 C76 76.2 74.2 78 72 78 L46.5 78 C45.4 78 44.4 77.2 44.1 76.1 C40.5 59 40.5 41 44.1 23.9 C44.4 22.8 45.4 22 46.5 22 Z" fill="none" stroke="url(#tb-kb-top)" stroke-width="1.2"/>
        </svg>
        <svg class="brand-chevron" class:open={spacesMenuOpen} viewBox="0 0 12 12" width="11" height="11" fill="none" aria-hidden="true">
          <path d="M3 4.5L6 7.5L9 4.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
        </svg>
      </button>

      {#if spacesMenuOpen && onSelectSpace && (onOpenCreateSpaceModal || onCreateSpace) && onDeleteSpace}
        <SpacesMenu
          {spaces}
          {activeSpaceId}
          {onSelectSpace}
          {onCreateSpace}
          {onOpenCreateSpaceModal}
          {onOpenLinkedFolder}
          {onImportSpaceFolder}
          {onDeleteSpace}
          onClose={() => setSpacesMenuOpen(false)}
        />
      {/if}
    </div>

    <button
      type="button"
      class="tb-icon-btn"
      class:active={showSidebar}
      title={showSidebar ? "Hide sidebar" : "Show sidebar"}
      onclick={onToggleSidebar}
    >
      <Icon name="sidebar" size={15} />
    </button>

    <div class="nav-pair">
      <button
        type="button"
        class="tb-icon-btn"
        title="Back"
        disabled={!canGoBack}
        onclick={onNavigateBack}
      >
        <Icon name="chevron-left" size={16} />
      </button>
      <button
        type="button"
        class="tb-icon-btn"
        title="Forward"
        disabled={!canGoForward}
        onclick={onNavigateForward}
      >
        <Icon name="chevron-right" size={16} />
      </button>
    </div>

    <button
      type="button"
      class="tb-icon-btn search-btn"
      aria-label="Search workspace"
      title="Search workspace (Ctrl+K)"
      onclick={onOpenSearch}
    >
      <Icon name="search" size={14} />
    </button>

    {#if onOpenSettings}
      <button
        type="button"
        class="tb-icon-btn settings-btn"
        aria-label="Open settings"
        title="Settings (Ctrl+,)"
        onclick={onOpenSettings}
      >
        <Icon name="settings" size={14} />
      </button>
    {/if}
  </div>

  <div class="tb-center" data-tauri-drag-region>
    <div class="tab-bar" role="tablist" aria-label="Open tabs" data-tauri-drag-region>
      <div class="tab-strip" bind:this={tabStripEl} data-tauri-drag-region>
        {#each tabs as tab (tab.id)}
          {@const isActive = tab.id === activeTabId}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            class="tab-item"
            class:active={isActive}
            data-tab-id={tab.id}
            title={tab.title || "Untitled"}
            onauxclick={(e) => handleTabAuxClick(e, tab.id)}
          >
            <button
              type="button"
              class="tab-select"
              role="tab"
              aria-selected={isActive}
              onclick={() => onSelectTab?.(tab.id)}
            >
              {#if tab.emoji}
                <span class="tab-emoji" aria-hidden="true">{tab.emoji}</span>
              {:else if tab.iconName}
                <span class="tab-icon" aria-hidden="true">
                  <Icon
                    name={tab.iconName}
                    size={13}
                    color={tab.iconColor ?? "var(--text-secondary)"}
                  />
                </span>
              {/if}
              <span class="tab-title">{tab.title || "Untitled"}</span>
            </button>
            {#if tabs.length > 1}
              <button
                type="button"
                class="tab-close"
                aria-label={`Close ${tab.title || "Untitled"}`}
                title="Close tab (Ctrl+W)"
                onclick={(e) => {
                  e.stopPropagation();
                  onCloseTab?.(tab.id);
                }}
              >
                <Icon name="x" size={11} />
              </button>
            {/if}
          </div>
        {/each}
      </div>

      <div class="add-tab-wrap" bind:this={addMenuWrapEl}>
        <button
          type="button"
          class="tb-icon-btn add-tab-btn"
          class:active={addMenuOpen}
          aria-label="Add object in new tab"
          aria-haspopup="menu"
          aria-expanded={addMenuOpen}
          title="New object / tab (Ctrl+T)"
          onclick={() => setMenuOpen(!addMenuOpen)}
        >
          <Icon name="plus" size={14} />
        </button>

        {#if addMenuOpen}
          <div class="add-tab-menu" role="menu" aria-label="Create new object">
            <div class="add-tab-menu-label">New object</div>
            {#each objectTypes as type (type.id)}
              <button
                type="button"
                class="add-tab-menu-item"
                role="menuitem"
                onclick={() => {
                  setMenuOpen(false);
                  onCreateObject?.(type.id);
                }}
              >
                <Icon
                  name={iconNameForTypeKey(type.key)}
                  size={14}
                  color={typeColorForKey(type.key)}
                />
                <span>{type.name}</span>
              </button>
            {/each}
          </div>
        {/if}
      </div>
    </div>
  </div>

  <div class="tb-right" data-tauri-drag-region>
    {#if isTauri}
      <div class="win-controls">
        <button
          type="button"
          class="win-btn"
          aria-label="Minimize window"
          title="Minimize"
          onclick={handleMinimize}
        >
          <Icon name="win-minimize" size={12} />
        </button>
        <button
          type="button"
          class="win-btn"
          aria-label={isMaximized ? "Restore window" : "Maximize window"}
          title={isMaximized ? "Restore" : "Maximize"}
          onclick={handleToggleMaximize}
        >
          <Icon name={isMaximized ? "win-restore" : "win-maximize"} size={11} />
        </button>
        <button
          type="button"
          class="win-btn close-btn"
          aria-label="Close window"
          title="Close"
          onclick={handleClose}
        >
          <Icon name="win-close" size={12} />
        </button>
      </div>
    {/if}
  </div>
</header>

<style>
  .titlebar {
    height: 42px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    background: var(--bg-frame);
    padding-left: 0;
    gap: 0;
    user-select: none;
    -webkit-user-select: none;
  }

  .tb-left {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 100%;
    padding-left: 14px;
    padding-right: 10px;
    width: var(--tab-offset, 332px);
    min-width: max-content;
    flex-shrink: 0;
    transition: width var(--dur-slow) var(--ease-out);
  }

  .brand-wrap {
    position: relative;
    display: inline-flex;
    align-items: center;
    margin-right: 4px;
  }

  .brand-btn {
    padding: 4px 5px;
    border-radius: 7px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 3px;
    color: var(--text-tertiary, #71717a);
  }

  .brand-btn:hover,
  .brand-btn.open {
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-secondary, #d4d4d8);
  }

  .brand-logo {
    width: 20px;
    height: 20px;
    display: block;
  }

  .brand-chevron {
    width: 11px;
    height: 11px;
    display: block;
    flex-shrink: 0;
    transition: transform var(--dur-fast, 140ms) var(--ease-out, ease);
  }

  .brand-chevron.open {
    transform: rotate(180deg);
  }

  .nav-pair {
    display: flex;
    align-items: center;
    gap: 1px;
    margin-left: 6px;
  }

  .tb-icon-btn {
    width: 28px;
    height: 28px;
    border-radius: var(--radius-sm);
    color: var(--text-secondary);
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .tb-icon-btn:hover:not(:disabled) {
    background: rgba(var(--ink-rgb), 0.07);
    color: var(--text-primary);
  }

  .tb-icon-btn.active {
    color: var(--text-primary);
  }

  .tb-icon-btn:disabled {
    opacity: 0.28;
    cursor: default;
  }

  .search-btn {
    margin-left: 2px;
  }

  .tb-center {
    display: flex;
    align-items: center;
    justify-content: flex-start;
    flex: 1 1 auto;
    height: 100%;
    min-width: 0;
    padding-right: 8px;
  }

  .tab-bar {
    display: flex;
    align-items: center;
    gap: 4px;
    width: 100%;
    height: 100%;
    min-width: 0;
  }

  .tab-strip {
    display: flex;
    align-items: center;
    gap: 4px;
    flex: 0 1 auto;
    min-width: 0;
    height: 100%;
    overflow-x: auto;
    overflow-y: hidden;
    scrollbar-width: none;
    padding: 0;
  }

  .tab-strip::-webkit-scrollbar {
    display: none;
  }

  .tab-item {
    display: inline-flex;
    align-items: center;
    flex: 0 1 180px;
    min-width: 92px;
    max-width: 210px;
    height: 30px;
    border-radius: 8px;
    background: transparent;
    border: 1px solid transparent;
    color: var(--text-secondary);
    transition:
      background-color var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }

  .tab-item:hover {
    background: rgba(var(--ink-rgb), 0.05);
    color: var(--text-primary);
  }

  .tab-item.active {
    background: rgba(var(--ink-rgb), 0.09);
    border-color: var(--border-strong);
    color: var(--text-primary);
  }

  .tab-select {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    flex: 1 1 auto;
    min-width: 0;
    height: 100%;
    padding: 0 6px 0 9px;
    border-radius: 7px 0 0 7px;
    text-align: left;
    font-size: 12.5px;
    font-weight: 500;
  }

  .tab-select:active:not(:disabled) {
    transform: none;
  }

  .tab-emoji {
    font-size: 13px;
    line-height: 1;
    flex-shrink: 0;
  }

  .tab-icon {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .tab-title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tab-close {
    width: 20px;
    height: 20px;
    margin-right: 4px;
    border-radius: 5px;
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
    opacity: 0;
    transition:
      opacity var(--dur-fast) var(--ease-out),
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }

  .tab-item:hover .tab-close,
  .tab-item.active .tab-close,
  .tab-close:focus-visible {
    opacity: 1;
  }

  .tab-close:hover {
    background: rgba(var(--ink-rgb), 0.12);
    color: var(--text-primary);
  }

  .add-tab-wrap {
    position: relative;
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
  }

  .add-tab-btn.active {
    background: rgba(var(--ink-rgb), 0.1);
    color: var(--text-primary);
  }

  .add-tab-menu {
    position: absolute;
    top: calc(100% + 6px);
    left: 0;
    min-width: 190px;
    padding: 4px;
    border-radius: 10px;
    background: var(--bg-elevated);
    border: 1px solid var(--border-strong);
    box-shadow: 0 14px 36px rgba(0, 0, 0, 0.55);
    z-index: 60;
    display: flex;
    flex-direction: column;
    gap: 0;
  }

  .add-tab-menu-label {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--text-muted);
    padding: 3px 8px 2px;
  }

  .add-tab-menu-item {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 4px 8px;
    border-radius: 6px;
    font-size: 13px;
    line-height: 1.35;
    color: var(--text-primary);
    text-align: left;
  }

  .add-tab-menu-item:hover {
    background: rgba(var(--ink-rgb), 0.08);
  }

  .tb-right {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
    height: 100%;
    min-width: 0;
  }

  .win-controls {
    display: flex;
    align-items: stretch;
    height: 100%;
  }

  .win-btn {
    width: 44px;
    height: 42px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
    border-radius: 0;
  }

  .win-btn:hover {
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-primary);
  }

  .close-btn:hover {
    background: #c42b1c;
    color: #ffffff;
  }
</style>
