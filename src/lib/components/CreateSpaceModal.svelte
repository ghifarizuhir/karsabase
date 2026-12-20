<script lang="ts">
  import { onMount } from "svelte";
  import { fade, fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import Icon from "./Icon.svelte";
  import {
    OBJECT_ICON_PRESETS,
    listSpaceTemplates,
    type CreateSpaceInput,
    type Space,
    type SpaceTemplateInfo,
  } from "$lib/workspace";

  interface Props {
    onCreateSpace: (
      input: CreateSpaceInput,
      landingTypeKey: string | null
    ) => Promise<Space | null>;
    onOpenLinkedFolder?: (
      preferredName?: string,
      preferredIcon?: string
    ) => Promise<boolean>;
    onImportSpaceFolder?: (
      files: FileList,
      preferredName?: string,
      preferredIcon?: string
    ) => Promise<boolean>;
    onClose: () => void;
  }

  let {
    onCreateSpace,
    onOpenLinkedFolder,
    onImportSpaceFolder,
    onClose,
  }: Props = $props();

  type LibraryCategory = "all" | "starter" | "team";
  type ModalView = "gallery" | "detail";

  let templates = $state<SpaceTemplateInfo[]>([]);
  let selectedKey = $state("blank");
  let activeCategory = $state<LibraryCategory>("all");
  let searchQuery = $state("");
  let modalView = $state<ModalView>("gallery");

  let spaceName = $state("");
  let spaceIcon = $state("✨");
  let nameTouched = $state(false);
  let iconTouched = $state(false);
  let includeSamples = $state(true);

  let isLoadingTemplates = $state(true);
  let isCreating = $state(false);
  let isOpeningLinked = $state(false);
  let isImportingFolder = $state(false);
  let folderInputEl = $state<HTMLInputElement | null>(null);
  let nameInputEl = $state<HTMLInputElement | null>(null);

  let selectedTemplate = $derived(
    templates.find((t) => t.key === selectedKey) ?? templates[0] ?? null
  );

  let filteredTemplates = $derived.by(() => {
    const q = searchQuery.trim().toLowerCase();
    return templates.filter((tpl) => {
      if (activeCategory === "starter" && tpl.key !== "blank") return false;
      if (activeCategory === "team" && tpl.key === "blank") return false;
      if (!q) return true;
      const haystack = [
        tpl.name,
        tpl.tagline,
        tpl.recommended_for,
        ...tpl.object_type_names,
        ...tpl.view_names,
        ...tpl.folders,
      ]
        .join(" ")
        .toLowerCase();
      return haystack.includes(q);
    });
  });

  let starterCount = $derived(templates.filter((t) => t.key === "blank").length);
  let teamCount = $derived(templates.filter((t) => t.key !== "blank").length);

  $effect(() => {
    if (folderInputEl) {
      folderInputEl.setAttribute("webkitdirectory", "");
      folderInputEl.setAttribute("directory", "");
    }
  });

  onMount(async () => {
    try {
      const list = await listSpaceTemplates();
      templates = list;
      const first = list[0];
      if (first) {
        selectedKey = first.key;
        if (!nameTouched) spaceName = first.default_space_name;
        if (!iconTouched) spaceIcon = first.icon;
      }
    } finally {
      isLoadingTemplates = false;
    }
  });

  function selectTemplate(tpl: SpaceTemplateInfo, openDetail = true) {
    selectedKey = tpl.key;
    if (!nameTouched) {
      spaceName = tpl.default_space_name;
    }
    if (!iconTouched) {
      spaceIcon = tpl.icon;
    }
    if (openDetail) {
      modalView = "detail";
      requestAnimationFrame(() => nameInputEl?.select());
    }
  }

  function handleBackToGallery() {
    modalView = "gallery";
  }

  function handleCategoryChange(cat: LibraryCategory) {
    activeCategory = cat;
    if (modalView === "detail") {
      modalView = "gallery";
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      if (modalView === "detail") {
        modalView = "gallery";
      } else {
        onClose();
      }
    }
  }

  function accentForKey(key: string): { primary: string; soft: string; badge: string } {
    switch (key) {
      case "engineering":
        return {
          primary: "#60a5fa",
          soft: "rgba(96, 165, 250, 0.14)",
          badge: "Technical",
        };
      case "product_pm":
        return {
          primary: "#f472b6",
          soft: "rgba(244, 114, 182, 0.14)",
          badge: "Product",
        };
      case "hr_hiring":
        return {
          primary: "#a78bfa",
          soft: "rgba(167, 139, 250, 0.15)",
          badge: "People",
        };
      case "finance_ops":
        return {
          primary: "#fbbf24",
          soft: "rgba(251, 191, 36, 0.14)",
          badge: "Operations",
        };
      default:
        return {
          primary: "#c084fc",
          soft: "rgba(192, 132, 252, 0.14)",
          badge: "Starter",
        };
    }
  }

  async function handleSubmit(e: SubmitEvent) {
    e.preventDefault();
    const trimmed = spaceName.trim();
    if (!trimmed || isCreating) return;
    isCreating = true;
    try {
      const created = await onCreateSpace(
        {
          name: trimmed,
          icon: spaceIcon,
          template_key: selectedTemplate?.key ?? "blank",
          include_samples: includeSamples,
        },
        selectedTemplate?.landing_type_key ?? null
      );
      if (created) {
        onClose();
      }
    } finally {
      isCreating = false;
    }
  }

  async function handleOpenLinkedClick() {
    if (!onOpenLinkedFolder || isOpeningLinked) return;
    isOpeningLinked = true;
    try {
      const ok = await onOpenLinkedFolder(
        nameTouched ? spaceName.trim() || undefined : undefined,
        iconTouched ? spaceIcon : undefined
      );
      if (ok) onClose();
    } finally {
      isOpeningLinked = false;
    }
  }

  async function handleFolderPicked(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const files = input.files;
    if (!files || files.length === 0 || !onImportSpaceFolder) {
      input.value = "";
      return;
    }
    isImportingFolder = true;
    try {
      const ok = await onImportSpaceFolder(
        files,
        nameTouched ? spaceName.trim() || undefined : undefined,
        iconTouched ? spaceIcon : undefined
      );
      if (ok) onClose();
    } finally {
      isImportingFolder = false;
      input.value = "";
    }
  }

  const iconChoices = ["✨", "🛠️", "🚀", "👥", "💰", ...OBJECT_ICON_PRESETS.slice(0, 7)];
</script>

<svelte:window onkeydown={handleKeydown} />

{#snippet templateMockup(tpl: SpaceTemplateInfo, large = false)}
  {@const accent = accentForKey(tpl.key)}
  <div
    class="mockup-frame"
    class:large
    style="--tpl-accent: {accent.primary}; --tpl-soft: {accent.soft};"
  >
    <div class="mockup-window">
      <div class="mockup-sidebar">
        <div class="mockup-brand">
          <span class="mockup-dot"></span>
          <span class="mockup-bar short"></span>
        </div>
        <div class="mockup-nav active"></div>
        <div class="mockup-nav"></div>
        <div class="mockup-nav shorter"></div>
        {#if large}
          <div class="mockup-nav-sep"></div>
          <div class="mockup-nav shorter"></div>
          <div class="mockup-nav"></div>
        {/if}
      </div>

      <div class="mockup-main">
        <div class="mockup-header">
          <span class="mockup-emoji">{tpl.icon}</span>
          <span class="mockup-title-bar"></span>
          <span class="mockup-pill"></span>
        </div>

        {#if tpl.key === "engineering"}
          <div class="mockup-board-cols">
            <div class="mockup-col">
              <div class="mockup-col-head"></div>
              <div class="mockup-mini-card accent"></div>
              <div class="mockup-mini-card"></div>
            </div>
            <div class="mockup-col">
              <div class="mockup-col-head"></div>
              <div class="mockup-mini-card"></div>
              <div class="mockup-mini-card accent-soft"></div>
            </div>
            <div class="mockup-col">
              <div class="mockup-col-head"></div>
              <div class="mockup-mini-card"></div>
            </div>
          </div>
        {:else if tpl.key === "product_pm"}
          <div class="mockup-roadmap">
            <div class="mockup-track">
              <div class="mockup-gantt w55 accent"></div>
            </div>
            <div class="mockup-track">
              <div class="mockup-gantt off20 w45"></div>
            </div>
            <div class="mockup-track">
              <div class="mockup-gantt off10 w65 accent-soft"></div>
            </div>
            <div class="mockup-track">
              <div class="mockup-gantt off35 w40"></div>
            </div>
          </div>
        {:else if tpl.key === "hr_hiring"}
          <div class="mockup-pipeline">
            <div class="mockup-person">
              <span class="mockup-avatar"></span>
              <span class="mockup-lines"><span></span><span class="dim"></span></span>
              <span class="mockup-status accent"></span>
            </div>
            <div class="mockup-person">
              <span class="mockup-avatar alt"></span>
              <span class="mockup-lines"><span></span><span class="dim"></span></span>
              <span class="mockup-status"></span>
            </div>
            <div class="mockup-person">
              <span class="mockup-avatar"></span>
              <span class="mockup-lines"><span></span><span class="dim"></span></span>
              <span class="mockup-status accent-soft"></span>
            </div>
          </div>
        {:else if tpl.key === "finance_ops"}
          <div class="mockup-table">
            <div class="mockup-tr head">
              <span></span><span></span><span></span>
            </div>
            <div class="mockup-tr">
              <span></span><span class="dim"></span><span class="num accent"></span>
            </div>
            <div class="mockup-tr">
              <span></span><span class="dim"></span><span class="num"></span>
            </div>
            <div class="mockup-tr">
              <span></span><span class="dim"></span><span class="num accent-soft"></span>
            </div>
          </div>
        {:else}
          <div class="mockup-doc">
            <div class="mockup-doc-line w80"></div>
            <div class="mockup-doc-line w60 dim"></div>
            <div class="mockup-doc-cards">
              <div class="mockup-doc-tile"></div>
              <div class="mockup-doc-tile"></div>
              <div class="mockup-doc-tile accent-tile"></div>
            </div>
          </div>
        {/if}
      </div>
    </div>
  </div>
{/snippet}

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="modal-backdrop"
  onclick={onClose}
  in:fade={{ duration: 140 }}
  out:fade={{ duration: 110 }}
>
  <div
    class="library-modal"
    role="dialog"
    aria-modal="true"
    aria-label="Create a Space"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    in:fly={{ y: 12, duration: 190, easing: cubicOut }}
    out:fly={{ y: 6, opacity: 0, duration: 120, easing: cubicOut }}
  >
    <!-- Left Navigation Rail -->
    <aside class="library-sidebar">
      <div class="sidebar-top">
        <div class="sidebar-heading">
          <Icon name="layers" size={15} color="var(--accent-violet)" />
          <span>Space Library</span>
        </div>
        <span class="sidebar-caption">Templates &amp; starters</span>
      </div>

      <nav class="category-nav" aria-label="Template categories">
        <div class="nav-group-label">Discover</div>
        <button
          type="button"
          class="nav-item"
          class:active={activeCategory === "all" && modalView === "gallery"}
          onclick={() => handleCategoryChange("all")}
        >
          <span class="nav-item-left">
            <Icon name="sparkles" size={14} />
            <span>All templates</span>
          </span>
          <span class="nav-count">{templates.length}</span>
        </button>
        <button
          type="button"
          class="nav-item"
          class:active={activeCategory === "starter" && modalView === "gallery"}
          onclick={() => handleCategoryChange("starter")}
        >
          <span class="nav-item-left">
            <Icon name="page" size={14} />
            <span>Starter</span>
          </span>
          <span class="nav-count">{starterCount}</span>
        </button>
        <button
          type="button"
          class="nav-item"
          class:active={activeCategory === "team" && modalView === "gallery"}
          onclick={() => handleCategoryChange("team")}
        >
          <span class="nav-item-left">
            <Icon name="columns" size={14} />
            <span>Teams &amp; Ops</span>
          </span>
          <span class="nav-count">{teamCount}</span>
        </button>
      </nav>

      <div class="sidebar-divider"></div>

      <div class="quick-jump">
        <div class="nav-group-label">Templates</div>
        {#each templates as tpl (tpl.key)}
          <button
            type="button"
            class="nav-item tpl-jump"
            class:active={modalView === "detail" && selectedKey === tpl.key}
            onclick={() => selectTemplate(tpl, true)}
          >
            <span class="nav-item-left">
              <span class="jump-emoji">{tpl.icon}</span>
              <span class="jump-name">{tpl.name}</span>
            </span>
          </button>
        {/each}
      </div>

      {#if onOpenLinkedFolder || onImportSpaceFolder}
        <div class="local-folder-box">
          <div class="nav-group-label">Local folder</div>
          {#if onOpenLinkedFolder}
            <button
              type="button"
              class="folder-btn"
              disabled={isOpeningLinked || isCreating}
              onclick={handleOpenLinkedClick}
            >
              <Icon name="folder-open" size={14} color="var(--accent-green)" />
              <span>{isOpeningLinked ? "Opening…" : "Open live folder…"}</span>
            </button>
          {/if}
          {#if onImportSpaceFolder}
            <input
              bind:this={folderInputEl}
              type="file"
              multiple
              class="hidden-file-input"
              onchange={handleFolderPicked}
            />
            <button
              type="button"
              class="folder-btn"
              disabled={isImportingFolder || isCreating}
              onclick={() => folderInputEl?.click()}
            >
              <Icon name="folder" size={14} />
              <span>{isImportingFolder ? "Importing…" : "Import folder copy…"}</span>
            </button>
          {/if}
        </div>
      {/if}
    </aside>

    <!-- Main Content Area -->
    <div class="library-main">
      {#if modalView === "gallery"}
        <header class="main-header">
          <div class="header-left">
            <h2 class="main-title">
              {#if activeCategory === "starter"}
                Starter Spaces
              {:else if activeCategory === "team"}
                Teams &amp; Ops Templates
              {:else}
                Create a Space
              {/if}
            </h2>
            <p class="main-subtitle">
              Pick a template to set up your types, views, and starter content. Everything stays editable.
            </p>
          </div>
          <div class="header-actions">
            <div class="search-box">
              <Icon name="search" size={13} color="var(--text-muted)" />
              <input
                type="text"
                class="search-input"
                placeholder="Search templates…"
                bind:value={searchQuery}
              />
              {#if searchQuery}
                <button
                  type="button"
                  class="search-clear"
                  aria-label="Clear search"
                  onclick={() => (searchQuery = "")}
                >
                  <Icon name="x" size={12} />
                </button>
              {/if}
            </div>
            <button type="button" class="close-btn" aria-label="Close" onclick={onClose}>
              <Icon name="x" size={16} />
            </button>
          </div>
        </header>

        <div class="gallery-scroll">
          {#if isLoadingTemplates}
            <div class="empty-state">Loading templates…</div>
          {:else if filteredTemplates.length === 0}
            <div class="empty-state">
              <Icon name="search" size={22} color="var(--text-muted)" />
              <span>No templates match “{searchQuery}”.</span>
              <button type="button" class="link-btn" onclick={() => (searchQuery = "")}>
                Clear search
              </button>
            </div>
          {:else}
            <div class="template-grid" role="list" aria-label="Space templates">
              {#each filteredTemplates as tpl (tpl.key)}
                {@const accent = accentForKey(tpl.key)}
                <button
                  type="button"
                  class="gallery-card"
                  class:selected={selectedKey === tpl.key}
                  style="--card-accent: {accent.primary}; --card-soft: {accent.soft};"
                  onclick={() => selectTemplate(tpl, true)}
                >
                  <div class="card-preview">
                    {@render templateMockup(tpl, false)}
                    <span class="card-badge">{accent.badge}</span>
                  </div>
                  <div class="card-body">
                    <div class="card-title-row">
                      <span class="card-emoji">{tpl.icon}</span>
                      <span class="card-title">{tpl.name}</span>
                    </div>
                    <p class="card-tagline">{tpl.tagline}</p>
                    <div class="card-meta">
                      <span>{tpl.object_type_names.length} types</span>
                      <span class="meta-dot">·</span>
                      <span>{tpl.view_names.length} view{tpl.view_names.length === 1 ? "" : "s"}</span>
                      {#if tpl.sample_board_title}
                        <span class="meta-dot">·</span>
                        <span>Board</span>
                      {/if}
                      <span class="card-cta">Use →</span>
                    </div>
                  </div>
                </button>
              {/each}
            </div>
          {/if}
        </div>
      {:else if selectedTemplate}
        {@const accent = accentForKey(selectedTemplate.key)}
        <form class="detail-form" onsubmit={handleSubmit}>
          <header class="detail-header">
            <button type="button" class="back-btn" onclick={handleBackToGallery}>
              <Icon name="chevron-left" size={15} />
              <span>All templates</span>
            </button>
            <button type="button" class="close-btn" aria-label="Close" onclick={onClose}>
              <Icon name="x" size={16} />
            </button>
          </header>

          <div class="detail-scroll" in:fly={{ x: 10, duration: 150, easing: cubicOut }}>
            <div
              class="hero-banner"
              style="--card-accent: {accent.primary}; --card-soft: {accent.soft};"
            >
              <div class="hero-copy">
                <span class="hero-badge">{accent.badge} Template</span>
                <div class="hero-title-row">
                  <span class="hero-emoji">{selectedTemplate.icon}</span>
                  <h2 class="hero-title">{selectedTemplate.name}</h2>
                </div>
                <p class="hero-tagline">{selectedTemplate.tagline}</p>
                <div class="hero-rec">Best for: {selectedTemplate.recommended_for}</div>
              </div>
              <div class="hero-preview">
                {@render templateMockup(selectedTemplate, true)}
              </div>
            </div>

            <div class="detail-columns">
              <!-- What's included -->
              <section class="included-panel">
                <h3 class="panel-title">What’s included</h3>

                <div class="info-block">
                  <span class="info-label">Object types</span>
                  <div class="chip-row">
                    {#each selectedTemplate.object_type_names as tn}
                      <span class="chip">{tn}</span>
                    {/each}
                  </div>
                </div>

                {#if selectedTemplate.view_names.length > 0}
                  <div class="info-block">
                    <span class="info-label">Views</span>
                    <div class="info-list">
                      {#each selectedTemplate.view_names as vn}
                        <div class="info-list-item">
                          <Icon name="columns" size={12} color="var(--text-muted)" />
                          <span>{vn}</span>
                        </div>
                      {/each}
                    </div>
                  </div>
                {/if}

                {#if selectedTemplate.folders.length > 0}
                  <div class="info-block">
                    <span class="info-label">Folders</span>
                    <div class="chip-row">
                      {#each selectedTemplate.folders as f}
                        <span class="chip mono">{f}</span>
                      {/each}
                    </div>
                  </div>
                {/if}

                {#if includeSamples && (selectedTemplate.sample_doc_titles.length > 0 || selectedTemplate.sample_board_title)}
                  <div class="info-block">
                    <span class="info-label">Starter content</span>
                    <div class="info-list">
                      {#each selectedTemplate.sample_doc_titles as dt}
                        <div class="info-list-item">
                          <Icon name="page" size={12} color="var(--text-muted)" />
                          <span>{dt}</span>
                        </div>
                      {/each}
                      {#if selectedTemplate.sample_board_title}
                        <div class="info-list-item">
                          <Icon name="board" size={12} color="var(--text-muted)" />
                          <span>{selectedTemplate.sample_board_title}</span>
                        </div>
                      {/if}
                    </div>
                  </div>
                {/if}
              </section>

              <!-- Customize form -->
              <section class="customize-panel">
                <h3 class="panel-title">Customize space</h3>

                <label class="field">
                  <span class="field-label">Space name</span>
                  <input
                    bind:this={nameInputEl}
                    class="text-input"
                    type="text"
                    placeholder="Space name..."
                    value={spaceName}
                    oninput={(e) => {
                      spaceName = (e.currentTarget as HTMLInputElement).value;
                      nameTouched = true;
                    }}
                    required
                  />
                </label>

                <div class="field">
                  <span class="field-label">Icon</span>
                  <div class="emoji-grid">
                    {#each iconChoices as em}
                      <button
                        type="button"
                        class="emoji-pick"
                        class:selected={spaceIcon === em}
                        onclick={() => {
                          spaceIcon = em;
                          iconTouched = true;
                        }}
                      >
                        {em}
                      </button>
                    {/each}
                  </div>
                </div>

                <label class="sample-toggle">
                  <input type="checkbox" bind:checked={includeSamples} />
                  <span>Include Getting Started guide &amp; starter samples</span>
                </label>

                <p class="zero-lock-hint">
                  Templates only set up the starting structure. You can rename, reorganize, or delete anything later.
                </p>
              </section>
            </div>
          </div>

          <footer class="detail-footer">
            <button type="button" class="cancel-btn" onclick={handleBackToGallery}>
              Back
            </button>
            <div class="footer-right">
              <button type="button" class="cancel-btn" onclick={onClose}>
                Cancel
              </button>
              <button
                type="submit"
                class="primary-btn"
                disabled={isCreating || !spaceName.trim()}
              >
                {isCreating ? "Creating…" : "Create Space"}
              </button>
            </div>
          </footer>
        </form>
      {/if}
    </div>
  </div>
</div>

<style>
  .modal-backdrop {
    position: fixed;
    inset: 0;
    background: var(--bg-backdrop, rgba(0, 0, 0, 0.58));
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 95;
    padding: 20px;
    backdrop-filter: blur(2px);
  }

  .library-modal {
    width: min(980px, 95vw);
    height: min(670px, 88vh);
    background: var(--bg-canvas);
    border: 1px solid var(--border-strong);
    border-radius: 14px;
    box-shadow: 0 28px 80px rgba(0, 0, 0, 0.58);
    display: grid;
    grid-template-columns: 224px 1fr;
    overflow: hidden;
  }

  /* ── Left Sidebar ── */
  .library-sidebar {
    background: var(--bg-sidebar);
    border-right: 1px solid var(--border-subtle);
    padding: 16px 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
    overflow-y: auto;
  }

  .sidebar-top {
    padding: 2px 6px 6px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .sidebar-heading {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 13.5px;
    font-weight: 650;
    color: var(--text-primary);
    letter-spacing: -0.01em;
  }

  .sidebar-caption {
    font-size: 11px;
    color: var(--text-muted);
    padding-left: 22px;
  }

  .nav-group-label {
    font-size: 10.5px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
    padding: 0 8px 4px;
  }

  .category-nav,
  .quick-jump {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .nav-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    width: 100%;
    padding: 6px 8px;
    border-radius: 7px;
    font-size: 12.5px;
    color: var(--text-secondary);
    text-align: left;
  }

  .nav-item:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .nav-item.active {
    background: var(--bg-surface);
    color: var(--text-primary);
    font-weight: 550;
  }

  .nav-item-left {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .nav-count {
    font-size: 11px;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .jump-emoji {
    font-size: 13px;
    line-height: 1;
    flex-shrink: 0;
  }

  .jump-name {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .sidebar-divider {
    height: 1px;
    background: var(--border-subtle);
    margin: 2px 4px;
  }

  .local-folder-box {
    margin-top: auto;
    padding-top: 10px;
    border-top: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .folder-btn {
    display: flex;
    align-items: center;
    gap: 7px;
    width: 100%;
    padding: 7px 9px;
    border-radius: 8px;
    font-size: 12px;
    color: var(--text-secondary);
    background: var(--bg-elevated);
    border: 1px solid var(--border-subtle);
    text-align: left;
  }

  .folder-btn:hover:not(:disabled) {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
    border-color: var(--border-strong);
  }

  .folder-btn:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }

  .hidden-file-input {
    display: none;
  }

  /* ── Right Main Panel ── */
  .library-main {
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
    background: var(--bg-canvas);
  }

  .main-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 16px;
    padding: 20px 24px 16px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .header-left {
    display: flex;
    flex-direction: column;
    gap: 3px;
    min-width: 0;
  }

  .main-title {
    margin: 0;
    font-size: 18px;
    font-weight: 650;
    color: var(--text-primary);
    letter-spacing: -0.02em;
  }

  .main-subtitle {
    margin: 0;
    font-size: 12.5px;
    color: var(--text-secondary);
  }

  .header-actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
  }

  .search-box {
    display: flex;
    align-items: center;
    gap: 7px;
    width: 196px;
    padding: 6px 10px;
    border-radius: 8px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-input);
  }

  .search-box:focus-within {
    border-color: var(--accent-violet);
  }

  .search-input {
    width: 100%;
    border: none;
    background: transparent;
    color: var(--text-primary);
    font: inherit;
    font-size: 12.5px;
    outline: none;
  }

  .search-input::placeholder {
    color: var(--text-muted);
  }

  .search-clear {
    color: var(--text-muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 1px;
    border-radius: 4px;
  }

  .search-clear:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .close-btn {
    width: 28px;
    height: 28px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
    border-radius: 7px;
    flex-shrink: 0;
  }

  .close-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  /* ── Gallery Grid ── */
  .gallery-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 20px 24px 24px;
  }

  .empty-state {
    height: 260px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    color: var(--text-muted);
    font-size: 13px;
  }

  .link-btn {
    font-size: 12.5px;
    color: var(--accent-violet);
    padding: 4px 10px;
    border-radius: 6px;
  }

  .link-btn:hover {
    background: rgba(167, 139, 250, 0.12);
  }

  .template-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 14px;
  }

  .gallery-card {
    display: flex;
    flex-direction: column;
    text-align: left;
    border-radius: 12px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-card);
    overflow: hidden;
    transition:
      border-color 140ms ease,
      background-color 140ms ease,
      transform 140ms ease,
      box-shadow 140ms ease;
  }

  .gallery-card:hover {
    border-color: var(--border-strong);
    background: var(--bg-elevated);
    transform: translateY(-2px);
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.22);
  }

  .gallery-card.selected {
    border-color: var(--card-accent, var(--accent-violet));
  }

  .card-preview {
    position: relative;
    padding: 12px 12px 0;
    background:
      radial-gradient(circle at 85% 0%, var(--card-soft), transparent 65%),
      var(--bg-sidebar);
    border-bottom: 1px solid var(--border-subtle);
  }

  .card-badge {
    position: absolute;
    top: 8px;
    right: 8px;
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.02em;
    color: var(--card-accent);
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-radius: 999px;
    padding: 2px 7px;
  }

  .card-body {
    padding: 12px 13px 13px;
    display: flex;
    flex-direction: column;
    gap: 5px;
    flex: 1;
  }

  .card-title-row {
    display: flex;
    align-items: center;
    gap: 7px;
  }

  .card-emoji {
    font-size: 16px;
    line-height: 1;
  }

  .card-title {
    font-size: 13.5px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .card-tagline {
    margin: 0;
    font-size: 12px;
    line-height: 1.42;
    color: var(--text-secondary);
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .card-meta {
    margin-top: auto;
    padding-top: 8px;
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: 11px;
    color: var(--text-muted);
  }

  .meta-dot {
    opacity: 0.6;
  }

  .card-cta {
    margin-left: auto;
    color: var(--card-accent, var(--accent-violet));
    font-weight: 600;
    opacity: 0;
    transform: translateX(-3px);
    transition: opacity 140ms ease, transform 140ms ease;
  }

  .gallery-card:hover .card-cta,
  .gallery-card:focus-visible .card-cta {
    opacity: 1;
    transform: translateX(0);
  }

  /* ── Mini Workspace Mockup ── */
  .mockup-frame {
    width: 100%;
    height: 104px;
    display: flex;
    align-items: flex-end;
  }

  .mockup-frame.large {
    height: 146px;
  }

  .mockup-window {
    width: 100%;
    height: 100%;
    background: var(--bg-canvas);
    border: 1px solid var(--border-subtle);
    border-bottom: none;
    border-radius: 8px 8px 0 0;
    display: grid;
    grid-template-columns: 28% 1fr;
    overflow: hidden;
  }

  .mockup-frame.large .mockup-window {
    border-bottom: 1px solid var(--border-subtle);
    border-radius: 9px;
    box-shadow: 0 12px 28px rgba(0, 0, 0, 0.28);
  }

  .mockup-sidebar {
    background: rgba(var(--ink-rgb), 0.03);
    border-right: 1px solid var(--border-subtle);
    padding: 8px 7px;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .mockup-brand {
    display: flex;
    align-items: center;
    gap: 4px;
    margin-bottom: 3px;
  }

  .mockup-dot {
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background: var(--tpl-accent);
    flex-shrink: 0;
  }

  .mockup-bar {
    height: 4px;
    border-radius: 2px;
    background: rgba(var(--ink-rgb), 0.24);
    flex: 1;
  }

  .mockup-bar.short {
    max-width: 65%;
  }

  .mockup-nav {
    height: 5px;
    width: 82%;
    border-radius: 3px;
    background: rgba(var(--ink-rgb), 0.11);
  }

  .mockup-nav.shorter {
    width: 58%;
  }

  .mockup-nav.active {
    background: var(--tpl-soft);
    border-left: 2px solid var(--tpl-accent);
    width: 92%;
  }

  .mockup-nav-sep {
    height: 1px;
    background: var(--border-subtle);
    margin: 2px 0;
  }

  .mockup-main {
    padding: 9px 10px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }

  .mockup-header {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .mockup-emoji {
    font-size: 10px;
    line-height: 1;
  }

  .mockup-title-bar {
    height: 6px;
    width: 44%;
    border-radius: 3px;
    background: rgba(var(--ink-rgb), 0.28);
  }

  .mockup-pill {
    margin-left: auto;
    height: 8px;
    width: 24px;
    border-radius: 999px;
    background: var(--tpl-soft);
  }

  .mockup-board-cols {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 5px;
    flex: 1;
  }

  .mockup-col {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .mockup-col-head {
    height: 4px;
    width: 60%;
    border-radius: 2px;
    background: rgba(var(--ink-rgb), 0.16);
  }

  .mockup-mini-card {
    height: 18px;
    border-radius: 4px;
    background: rgba(var(--ink-rgb), 0.06);
    border: 1px solid var(--border-subtle);
  }

  .mockup-mini-card.accent {
    background: var(--tpl-soft);
    border-color: var(--tpl-accent);
  }

  .mockup-mini-card.accent-soft {
    background: var(--tpl-soft);
  }

  .mockup-roadmap {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 2px;
  }

  .mockup-track {
    height: 9px;
    border-radius: 999px;
    background: rgba(var(--ink-rgb), 0.05);
    position: relative;
    overflow: hidden;
  }

  .mockup-gantt {
    position: absolute;
    top: 0;
    bottom: 0;
    border-radius: 999px;
    background: rgba(var(--ink-rgb), 0.2);
  }

  .mockup-gantt.accent {
    background: var(--tpl-accent);
    opacity: 0.85;
  }

  .mockup-gantt.accent-soft {
    background: var(--tpl-accent);
    opacity: 0.45;
  }

  .w40 { width: 40%; }
  .w45 { width: 45%; }
  .w55 { width: 55%; }
  .w65 { width: 65%; }
  .off10 { left: 10%; }
  .off20 { left: 20%; }
  .off35 { left: 35%; }

  .mockup-pipeline {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .mockup-person {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 5px;
    border-radius: 5px;
    background: rgba(var(--ink-rgb), 0.04);
  }

  .mockup-avatar {
    width: 11px;
    height: 11px;
    border-radius: 999px;
    background: var(--tpl-accent);
    opacity: 0.75;
    flex-shrink: 0;
  }

  .mockup-avatar.alt {
    background: rgba(var(--ink-rgb), 0.25);
  }

  .mockup-lines {
    display: flex;
    flex-direction: column;
    gap: 3px;
    flex: 1;
  }

  .mockup-lines span {
    height: 3.5px;
    width: 68%;
    border-radius: 2px;
    background: rgba(var(--ink-rgb), 0.22);
  }

  .mockup-lines span.dim {
    width: 42%;
    background: rgba(var(--ink-rgb), 0.1);
  }

  .mockup-status {
    width: 16px;
    height: 6px;
    border-radius: 999px;
    background: rgba(var(--ink-rgb), 0.14);
  }

  .mockup-status.accent {
    background: var(--tpl-accent);
    opacity: 0.85;
  }

  .mockup-status.accent-soft {
    background: var(--tpl-soft);
    border: 1px solid var(--tpl-accent);
  }

  .mockup-table {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .mockup-tr {
    display: grid;
    grid-template-columns: 1.4fr 1fr 0.7fr;
    gap: 6px;
    padding: 4px 0;
    border-bottom: 1px solid var(--border-subtle);
  }

  .mockup-tr.head span {
    height: 4px;
    background: rgba(var(--ink-rgb), 0.24);
  }

  .mockup-tr span {
    height: 5px;
    border-radius: 2px;
    background: rgba(var(--ink-rgb), 0.15);
  }

  .mockup-tr span.dim {
    background: rgba(var(--ink-rgb), 0.08);
  }

  .mockup-tr span.num.accent {
    background: var(--tpl-accent);
    opacity: 0.8;
  }

  .mockup-tr span.num.accent-soft {
    background: var(--tpl-accent);
    opacity: 0.45;
  }

  .mockup-doc {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .mockup-doc-line {
    height: 5px;
    border-radius: 2px;
    background: rgba(var(--ink-rgb), 0.18);
  }

  .mockup-doc-line.dim {
    background: rgba(var(--ink-rgb), 0.09);
  }

  .w80 { width: 80%; }
  .w60 { width: 60%; }

  .mockup-doc-cards {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 5px;
    margin-top: 4px;
  }

  .mockup-doc-tile {
    height: 28px;
    border-radius: 5px;
    background: rgba(var(--ink-rgb), 0.05);
    border: 1px solid var(--border-subtle);
  }

  .mockup-doc-tile.accent-tile {
    background: var(--tpl-soft);
    border-color: var(--tpl-accent);
  }

  /* ── Detail / Customize View ── */
  .detail-form {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
  }

  .detail-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 20px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .back-btn {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 5px 9px 5px 5px;
    border-radius: 7px;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text-secondary);
  }

  .back-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .detail-scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 20px 24px 24px;
    display: flex;
    flex-direction: column;
    gap: 20px;
  }

  .hero-banner {
    display: grid;
    grid-template-columns: 1.15fr 1fr;
    gap: 20px;
    align-items: center;
    padding: 18px 20px;
    border-radius: 12px;
    border: 1px solid var(--border-subtle);
    background:
      radial-gradient(circle at 90% 10%, var(--card-soft), transparent 60%),
      var(--bg-sidebar);
  }

  .hero-copy {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }

  .hero-badge {
    align-self: flex-start;
    font-size: 10.5px;
    font-weight: 600;
    color: var(--card-accent);
    background: var(--card-soft);
    border-radius: 999px;
    padding: 2px 8px;
  }

  .hero-title-row {
    display: flex;
    align-items: center;
    gap: 9px;
  }

  .hero-emoji {
    font-size: 26px;
    line-height: 1;
  }

  .hero-title {
    margin: 0;
    font-size: 20px;
    font-weight: 650;
    color: var(--text-primary);
    letter-spacing: -0.02em;
  }

  .hero-tagline {
    margin: 0;
    font-size: 13px;
    line-height: 1.45;
    color: var(--text-secondary);
  }

  .hero-rec {
    font-size: 11.5px;
    color: var(--text-muted);
  }

  .detail-columns {
    display: grid;
    grid-template-columns: 1fr 1.05fr;
    gap: 18px;
    align-items: start;
  }

  .included-panel,
  .customize-panel {
    background: var(--bg-card);
    border: 1px solid var(--border-subtle);
    border-radius: 11px;
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 13px;
  }

  .panel-title {
    margin: 0;
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .info-block {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .info-label {
    font-size: 11px;
    font-weight: 600;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  .chip-row {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .chip {
    font-size: 11.5px;
    color: var(--text-primary);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: 999px;
    padding: 2px 9px;
  }

  .chip.mono {
    font-family: var(--font-mono);
    font-size: 11px;
  }

  .info-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .info-list-item {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 12px;
    color: var(--text-secondary);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .field-label {
    font-size: 12px;
    font-weight: 500;
    color: var(--text-secondary);
  }

  .text-input {
    width: 100%;
    padding: 8px 11px;
    border-radius: 8px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-input);
    color: var(--text-primary);
    font: inherit;
    font-size: 13px;
    outline: none;
  }

  .text-input:focus {
    border-color: var(--accent-violet);
  }

  .emoji-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .emoji-pick {
    width: 32px;
    height: 32px;
    border-radius: 7px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-input);
    font-size: 15px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .emoji-pick:hover {
    background: var(--bg-surface-hover);
  }

  .emoji-pick.selected {
    border-color: var(--accent-violet);
    background: rgba(167, 139, 250, 0.16);
  }

  .sample-toggle {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12.5px;
    color: var(--text-primary);
    cursor: pointer;
    margin-top: 2px;
  }

  .sample-toggle input {
    accent-color: var(--accent-violet);
  }

  .zero-lock-hint {
    margin: 0;
    font-size: 11px;
    color: var(--text-muted);
    line-height: 1.45;
  }

  .detail-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 24px;
    border-top: 1px solid var(--border-subtle);
    background: var(--bg-sidebar);
  }

  .footer-right {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .cancel-btn {
    padding: 7px 14px;
    border-radius: 8px;
    font-size: 13px;
    color: var(--text-secondary);
    border: 1px solid var(--border-subtle);
    background: var(--bg-surface);
  }

  .cancel-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .primary-btn {
    padding: 7px 18px;
    border-radius: 8px;
    font-size: 13px;
    font-weight: 600;
    background: var(--accent-violet);
    color: #0d0f14;
  }

  .primary-btn:hover:not(:disabled) {
    filter: brightness(1.08);
  }

  .primary-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
</style>
