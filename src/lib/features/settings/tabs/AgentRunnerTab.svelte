<script lang="ts">
  import { onMount } from "svelte";
  import {
    deleteAgentSecret,
    detectAgentAdapters,
    listAgentSecrets,
    setAgentSecret,
  } from "$lib/api/agentRunner";
  import { getSetting, setSetting } from "$lib/api/settings";
  import type {
    AgentAdapterInfo,
    AgentRunnerConfig,
    AgentSecretStatus,
  } from "$lib/domain/types";

  const AGENT_RUNNER_CONFIG_KEY = "agent_runner_config";

  let adapters = $state<AgentAdapterInfo[]>([]);
  let scanning = $state(false);
  let config = $state<AgentRunnerConfig>({ default_adapter: "opencode", models: {} });
  let modelDrafts = $state<Record<string, string>>({});

  let secrets = $state<AgentSecretStatus[]>([]);
  let secretDrafts = $state<Record<string, string>>({});
  let busyKey = $state<string | null>(null);
  let notice = $state<string | null>(null);
  let errorMsg = $state<string | null>(null);

  async function refreshAdapters() {
    scanning = true;
    errorMsg = null;
    try {
      adapters = await detectAgentAdapters();
    } catch (err) {
      errorMsg = String(err);
    } finally {
      scanning = false;
    }
  }

  async function loadAll() {
    await refreshAdapters();
    try {
      const raw = await getSetting(AGENT_RUNNER_CONFIG_KEY);
      if (raw) {
        const parsed = JSON.parse(raw) as Partial<AgentRunnerConfig>;
        const defaultAdapter =
          typeof parsed.default_adapter === "string" && parsed.default_adapter.trim()
            ? parsed.default_adapter.trim()
            : "opencode";
        const models =
          parsed.models && typeof parsed.models === "object" ? parsed.models : {};
        config = { default_adapter: defaultAdapter, models };
        modelDrafts = { ...models };
      }
    } catch {
      // keep defaults
    }
    try {
      secrets = await listAgentSecrets();
    } catch (err) {
      errorMsg = String(err);
    }
  }

  async function saveConfig(next: AgentRunnerConfig, msg: string) {
    errorMsg = null;
    try {
      await setSetting(AGENT_RUNNER_CONFIG_KEY, JSON.stringify(next));
      config = next;
      notice = msg;
      setTimeout(() => {
        if (notice === msg) notice = null;
      }, 2000);
    } catch (err) {
      errorMsg = String(err);
    }
  }

  async function handleSaveModel(adapterId: string) {
    const val = (modelDrafts[adapterId] ?? "").trim();
    const models = { ...config.models };
    if (val) models[adapterId] = val;
    else delete models[adapterId];
    await saveConfig({ ...config, models }, `Saved model for ${adapterId}`);
  }

  async function handleSaveSecret(key: string) {
    const val = (secretDrafts[key] ?? "").trim();
    if (!val) return;
    busyKey = key;
    errorMsg = null;
    try {
      secrets = await setAgentSecret(key, val);
      secretDrafts = { ...secretDrafts, [key]: "" };
      notice = `Saved ${key}`;
      setTimeout(() => {
        if (notice === `Saved ${key}`) notice = null;
      }, 2000);
    } catch (err) {
      errorMsg = String(err);
    } finally {
      busyKey = null;
    }
  }

  async function handleDeleteSecret(key: string) {
    busyKey = key;
    errorMsg = null;
    try {
      secrets = await deleteAgentSecret(key);
      notice = `Removed ${key}`;
      setTimeout(() => {
        if (notice === `Removed ${key}`) notice = null;
      }, 2000);
    } catch (err) {
      errorMsg = String(err);
    } finally {
      busyKey = null;
    }
  }

  onMount(() => {
    void loadAll();
  });
</script>

<div class="page-heading page-heading-row">
  <div>
    <h2>Agent Runner</h2>
    <p class="page-desc">
      Configure local coding CLIs, default models, and optional BYOK provider keys.
    </p>
  </div>
  <button
    type="button"
    class="secondary-btn"
    disabled={scanning}
    onclick={() => void refreshAdapters()}
  >
    {scanning ? "Scanning…" : "Re-scan CLIs"}
  </button>
</div>

{#if errorMsg}
  <div class="runner-error">{errorMsg}</div>
{/if}
{#if notice}
  <div class="runner-notice">{notice}</div>
{/if}

<section class="section">
  <div class="section-head">
    <h3>Detected CLI Harnesses</h3>
  </div>
  <div class="adapter-list">
    {#each adapters as ad (ad.id)}
      <div class="adapter-card">
        <div class="adapter-top">
          <div class="adapter-info">
            <div class="adapter-title-row">
              <span class="adapter-name">{ad.label}</span>
              <code class="adapter-id">{ad.id}</code>
              <span class="adapter-badge" class:ready={ad.available}>
                {ad.available ? (ad.version ? `Ready · ${ad.version}` : "Ready") : "Not found"}
              </span>
            </div>
            {#if ad.binary_path}
              <div class="adapter-sub" title={ad.binary_path}>{ad.binary_path}</div>
            {:else}
              <div class="adapter-sub">{ad.install_hint}</div>
            {/if}
          </div>
          <button
            type="button"
            class={config.default_adapter === ad.id ? "primary-btn compact" : "secondary-btn compact"}
            onclick={() => void saveConfig({ ...config, default_adapter: ad.id }, `${ad.label} set as default`)}
          >
            {config.default_adapter === ad.id ? "Default" : "Set default"}
          </button>
        </div>

        <div class="model-row">
          <input
            type="text"
            class="text-input model-input"
            placeholder="Optional default model override (leave blank for CLI default)"
            value={modelDrafts[ad.id] ?? ""}
            oninput={(e) =>
              (modelDrafts = {
                ...modelDrafts,
                [ad.id]: (e.currentTarget as HTMLInputElement).value,
              })}
            onkeydown={(e) => {
              if (e.key === "Enter") void handleSaveModel(ad.id);
            }}
          />
          <button
            type="button"
            class="secondary-btn compact"
            onclick={() => void handleSaveModel(ad.id)}
          >
            Save model
          </button>
        </div>
      </div>
    {/each}
  </div>
</section>

<section class="section">
  <div class="section-head">
    <h3>Optional BYOK API Keys</h3>
  </div>
  <p class="section-desc">
    Optional — only needed if you prefer pay-as-you-go API keys instead of your CLI&apos;s built-in login.
    Stored outside SQLite in an owner-only local file (<code>agent_secrets.json</code>) and never returned in plaintext.
  </p>

  <div class="secrets-list">
    {#each secrets as sec (sec.key)}
      <div class="secret-row">
        <div class="secret-meta">
          <div class="secret-key-row">
            <code class="secret-key">{sec.key}</code>
            {#if sec.is_set}
              <span class="secret-set-pill">Set · {sec.preview}</span>
            {/if}
          </div>
          <span class="secret-label">{sec.label}</span>
        </div>
        <div class="secret-controls">
          <input
            type="password"
            class="text-input secret-input"
            placeholder={sec.is_set ? "Enter new key to rotate…" : "Paste API key…"}
            value={secretDrafts[sec.key] ?? ""}
            oninput={(e) =>
              (secretDrafts = {
                ...secretDrafts,
                [sec.key]: (e.currentTarget as HTMLInputElement).value,
              })}
            onkeydown={(e) => {
              if (e.key === "Enter") void handleSaveSecret(sec.key);
            }}
          />
          <button
            type="button"
            class="secondary-btn compact"
            disabled={busyKey === sec.key || !(secretDrafts[sec.key] ?? "").trim()}
            onclick={() => void handleSaveSecret(sec.key)}
          >
            Save
          </button>
          {#if sec.is_set}
            <button
              type="button"
              class="ghost-btn danger compact"
              disabled={busyKey === sec.key}
              onclick={() => void handleDeleteSecret(sec.key)}
            >
              Remove
            </button>
          {/if}
        </div>
      </div>
    {/each}
  </div>
</section>

<style>
  .adapter-list,
  .secrets-list {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin-top: 10px;
  }

  .adapter-card,
  .secret-row {
    padding: 12px 14px;
    border-radius: 10px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-card);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .adapter-top {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px;
  }

  .adapter-info {
    min-width: 0;
  }

  .adapter-title-row,
  .secret-key-row {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .adapter-name {
    font-size: 13.5px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .adapter-id,
  .secret-key {
    font-family: var(--font-mono);
    font-size: 11px;
    padding: 1px 6px;
    border-radius: 5px;
    background: rgba(var(--ink-rgb), 0.06);
    color: var(--text-secondary);
  }

  .adapter-badge {
    font-size: 10.5px;
    font-weight: 600;
    padding: 2px 7px;
    border-radius: 99px;
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-secondary);
  }

  .adapter-badge.ready,
  .secret-set-pill {
    font-size: 10.5px;
    font-weight: 600;
    padding: 2px 7px;
    border-radius: 99px;
    background: rgba(74, 222, 128, 0.14);
    color: #86efac;
  }

  .adapter-sub,
  .secret-label {
    margin-top: 3px;
    font-size: 11.5px;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .model-row,
  .secret-controls {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .model-input,
  .secret-input {
    flex: 1;
    min-width: 0;
  }

  .runner-error {
    margin-top: 10px;
    padding: 8px 12px;
    border-radius: 8px;
    border: 1px solid rgba(248, 113, 113, 0.35);
    background: rgba(248, 113, 113, 0.1);
    color: #fecaca;
    font-size: 12px;
  }

  .runner-notice {
    margin-top: 10px;
    padding: 8px 12px;
    border-radius: 8px;
    border: 1px solid rgba(74, 222, 128, 0.3);
    background: rgba(74, 222, 128, 0.08);
    color: #86efac;
    font-size: 12px;
  }
</style>
