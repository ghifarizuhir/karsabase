<script lang="ts">
  import Icon from "$lib/shared/Icon.svelte";
  import type { Space } from "$lib/domain/types";
  import type { SettingsTab } from "../settingsTabs";

  interface Props {
    activeSpaceId: string;
    objectCount: number;
    activeSpace: Space | null;
    onNavigate: (tab: SettingsTab) => void;
  }

  let { activeSpaceId, objectCount, activeSpace, onNavigate }: Props = $props();

  let copiedHint = $state<string | null>(null);

  let spaceInitial = $derived.by(() => {
    if (!activeSpace) return "K";
    const name = activeSpace.name.trim();
    return name ? name.charAt(0).toUpperCase() : "K";
  });

  async function copyText(text: string, hint: string) {
    try {
      await navigator.clipboard.writeText(text);
      copiedHint = hint;
      setTimeout(() => {
        if (copiedHint === hint) copiedHint = null;
      }, 1800);
    } catch {
      // clipboard unavailable; ignore
    }
  }
</script>

          <div class="page-heading">
            <h2>Space settings</h2>
            <p class="page-desc">
              See where this space is stored and jump to related settings.
            </p>
          </div>

          <div class="identity-card">
            <div class="identity-avatar square" aria-hidden="true">
              {spaceInitial}
            </div>
            <div class="identity-info">
              <div class="identity-name-row">
                <span class="identity-name">{activeSpace?.name ?? "karsabase"}</span>
                {#if activeSpace?.id === activeSpaceId}
                  <span class="status-pill active">Active</span>
                {/if}
              </div>
              <span class="identity-sub">
                {#if activeSpace?.source_kind === "folder" && activeSpace.repo_root}
                  Project repository blueprint
                {:else if activeSpace?.source_kind === "folder" && activeSpace.root_path}
                  Folder on your computer
                {:else}
                  Local blueprint (in-app)
                {/if}
              </span>
            </div>
          </div>

          <section class="section">
            <div class="section-head">
              <h3>Details</h3>
            </div>
            <div class="kv-card">
              <div class="kv-row">
                <span class="kv-label">Storage</span>
                <span class="kv-value">
                  {activeSpace?.source_kind === "folder"
                    ? activeSpace.repo_root
                      ? "Project repository (.karsabase/)"
                      : "Folder on your computer"
                    : "Local blueprint (in-app)"}
                </span>
              </div>
              {#if activeSpace?.repo_root}
                <div class="kv-row">
                  <span class="kv-label">Repo Root</span>
                  <code class="kv-code">{activeSpace.repo_root}</code>
                </div>
              {/if}
              {#if activeSpace?.source_kind === "folder" && activeSpace.root_path}
                <div class="kv-row">
                  <span class="kv-label">{activeSpace.repo_root ? "Blueprint Folder" : "Location"}</span>
                  <code class="kv-code">{activeSpace.root_path}</code>
                </div>
              {/if}
              <div class="kv-row">
                <span class="kv-label">Space ID</span>
                <span class="kv-value-row">
                  <code class="kv-code">{activeSpace?.id ?? "—"}</code>
                  {#if activeSpace?.id}
                    <button
                      type="button"
                      class="copy-id-btn"
                      onclick={() => void copyText(activeSpace.id, "space-id")}
                    >
                      {copiedHint === "space-id" ? "Copied" : "Copy"}
                    </button>
                  {/if}
                </span>
              </div>
              {#if activeSpace?.id === activeSpaceId}
                <div class="kv-row">
                  <span class="kv-label">Objects</span>
                  <span class="kv-value">{objectCount} {objectCount === 1 ? "object" : "objects"}</span>
                </div>
              {/if}
            </div>
          </section>

          <section class="section">
            <div class="section-head">
              <h3>Quick shortcuts</h3>
            </div>
            <p class="section-desc">
              These preferences apply across all your spaces.
            </p>
            <div class="quick-links-row">
              <button
                type="button"
                class="pill-btn"
                onclick={() => onNavigate("appearance")}
              >
                Appearance
              </button>
              <button
                type="button"
                class="pill-btn"
                onclick={() => onNavigate("local_api")}
              >
                AI &amp; Integrations
              </button>
            </div>
          </section>

<style>
  .kv-card {
    display: flex;
    flex-direction: column;
    border-radius: 12px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-card);
    overflow: hidden;
  }

  .kv-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 12px 16px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .kv-row:last-child {
    border-bottom: none;
  }

  .kv-label {
    font-size: 13px;
    font-weight: 500;
    color: var(--text-secondary);
    flex-shrink: 0;
  }

  .kv-value {
    font-size: 13.5px;
    font-weight: 500;
    color: var(--text-primary);
    text-align: right;
  }

  .kv-value-row {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .kv-code {
    font-family: var(--font-mono);
    font-size: 12px;
    color: var(--text-primary);
    background: rgba(var(--ink-rgb), 0.06);
    padding: 3px 7px;
    border-radius: 6px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .quick-links-row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .copy-id-btn {
    height: 28px;
    padding: 0 11px;
    border-radius: 6px;
    font-size: 12px;
    font-weight: 500;
    color: var(--text-secondary);
    background: rgba(var(--ink-rgb), 0.06);
    flex-shrink: 0;
  }

  .copy-id-btn:hover {
    background: rgba(var(--ink-rgb), 0.11);
    color: var(--text-primary);
  }

  .pill-btn {
    height: 36px;
    padding: 0 18px;
    border-radius: 999px;
    border: 1px solid rgba(var(--ink-rgb), 0.12);
    background: rgba(var(--ink-rgb), 0.02);
    font-size: 13px;
    font-weight: 500;
    color: var(--text-primary);
  }

  .pill-btn:hover {
    background: rgba(var(--ink-rgb), 0.07);
    border-color: rgba(var(--ink-rgb), 0.2);
  }
</style>
