<script lang="ts">
  import {
    THEME_MODES,
    appSettings,
    themeState,
    updateSettings,
  } from "$lib/settings.svelte";
</script>

          <div class="page-heading">
            <h2>Appearance</h2>
            <p class="page-desc">
              Choose how karsabase looks, or let it match your device automatically.
            </p>
          </div>

          <section class="section">
            <div class="section-head">
              <h3>Theme</h3>
            </div>
            <p class="section-desc">
              Currently using <strong>{themeState.resolved === "light" ? "Light" : "Dark"}</strong>
              {#if appSettings.themeMode === "system"}
                (matching your device)
              {/if}
            </p>
            <div class="appearance-grid">
              {#each THEME_MODES as mode (mode.id)}
                <button
                  type="button"
                  class="appearance-card"
                  class:selected={appSettings.themeMode === mode.id}
                  onclick={() => updateSettings({ themeMode: mode.id })}
                >
                  <span class={`appearance-preview is-${mode.id}`} aria-hidden="true">
                    <span class="ap-bar"></span>
                    <span class="ap-body">
                      <span class="ap-side"></span>
                      <span class="ap-main">
                        <span class="ap-line wide"></span>
                        <span class="ap-line"></span>
                      </span>
                    </span>
                  </span>
                  <span class="appearance-meta">
                    <span class="appearance-label">{mode.label}</span>
                    <span class="appearance-desc">{mode.desc}</span>
                  </span>
                </button>
              {/each}
            </div>
          </section>

<style>
  .appearance-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
  }

  .appearance-card {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-card);
    text-align: left;
  }

  .appearance-card:hover {
    border-color: var(--border-strong);
    background: var(--bg-surface-hover);
  }

  .appearance-card.selected {
    border-color: var(--accent-blue);
    box-shadow: 0 0 0 1px var(--accent-blue);
  }

  .appearance-preview {
    display: flex;
    flex-direction: column;
    height: 76px;
    border-radius: 8px;
    overflow: hidden;
    border: 1px solid rgba(var(--ink-rgb), 0.12);
  }

  .appearance-preview.is-dark {
    background: #141416;
  }

  .appearance-preview.is-dark .ap-bar {
    background: #101012;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  }

  .appearance-preview.is-dark .ap-side {
    background: #18181b;
    border-right: 1px solid rgba(255, 255, 255, 0.07);
  }

  .appearance-preview.is-dark .ap-line {
    background: rgba(255, 255, 255, 0.22);
  }

  .appearance-preview.is-light {
    background: #ffffff;
  }

  .appearance-preview.is-light .ap-bar {
    background: #f0f0f2;
    border-bottom: 1px solid rgba(15, 23, 42, 0.08);
  }

  .appearance-preview.is-light .ap-side {
    background: #f4f4f5;
    border-right: 1px solid rgba(15, 23, 42, 0.08);
  }

  .appearance-preview.is-light .ap-line {
    background: rgba(15, 23, 42, 0.18);
  }

  .appearance-preview.is-system {
    background: linear-gradient(125deg, #141416 50%, #ffffff 50%);
  }

  .appearance-preview.is-system .ap-bar {
    background: linear-gradient(125deg, #101012 50%, #f0f0f2 50%);
    border-bottom: 1px solid rgba(var(--ink-rgb), 0.1);
  }

  .appearance-preview.is-system .ap-side {
    background: rgba(128, 128, 140, 0.16);
    border-right: 1px solid rgba(var(--ink-rgb), 0.08);
  }

  .appearance-preview.is-system .ap-line {
    background: rgba(128, 128, 140, 0.45);
  }

  .ap-bar {
    height: 14px;
    flex-shrink: 0;
  }

  .ap-body {
    flex: 1;
    display: flex;
  }

  .ap-side {
    width: 30%;
  }

  .ap-main {
    flex: 1;
    padding: 12px 10px;
    display: flex;
    flex-direction: column;
    gap: 7px;
  }

  .ap-line {
    height: 6px;
    width: 55%;
    border-radius: 999px;
  }

  .ap-line.wide {
    width: 82%;
  }

  .appearance-meta {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .appearance-label {
    font-size: 15px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .appearance-desc {
    font-size: 13px;
    color: var(--text-secondary);
  }
</style>
