<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "$lib/components/Icon.svelte";
  import type { Space } from "$lib/domain/types";
  import type { LocalApiState } from "../localApiState.svelte";

  interface Props {
    spaces?: Space[];
    api: LocalApiState;
  }

  let { spaces = [], api }: Props = $props();

  onMount(() => {
    api.ensureLoaded(spaces);
  });
</script>

          <div class="page-heading page-heading-row">
            <div>
              <h2>AI &amp; Integrations</h2>
              <p class="page-desc">
                Create keys to let apps on this computer access selected spaces.
              </p>
            </div>
            <button type="button" class="primary-btn" onclick={() => api.openCreateKeyForm(spaces)}>
              New API key
            </button>
          </div>

          <section class="section">
            <div class="api-status-bar">
              <div class="api-addr-group">
                <span class="api-addr-label">API address</span>
                <span class="api-dot" class:on={api.localApiStatus.enabled}></span>
                {#if api.editingPort}
                  <span class="api-addr-prefix">127.0.0.1:</span>
                  <input
                    type="number"
                    class="api-port-input"
                    min="1024"
                    max="65535"
                    bind:value={api.portDraft}
                    onkeydown={(e) => {
                      if (e.key === "Enter") void api.savePort();
                      if (e.key === "Escape") api.cancelEditPort();
                    }}
                  />
                  <button
                    type="button"
                    class="secondary-btn compact"
                    disabled={api.togglingLocalApi}
                    onclick={() => void api.savePort()}
                  >
                    Save
                  </button>
                  <button
                    type="button"
                    class="ghost-btn compact"
                    onclick={() => api.cancelEditPort()}
                  >
                    Cancel
                  </button>
                {:else}
                  <code class="api-addr-value">{api.localApiStatus.address}</code>
                  <button
                    type="button"
                    class="secondary-btn compact"
                    title="Only change this if another app uses the same port"
                    onclick={() => api.startEditPort()}
                  >
                    Change
                  </button>
                {/if}
              </div>
              <button
                type="button"
                class="api-toggle-wrap"
                disabled={api.togglingLocalApi}
                onclick={() => void api.handleToggleLocalApi()}
              >
                <span class="api-toggle-text">{api.localApiStatus.enabled ? "Enabled" : "Disabled"}</span>
                <span class="api-switch" class:on={api.localApiStatus.enabled}>
                  <span class="api-switch-thumb"></span>
                </span>
              </button>
            </div>

            <div class="agent-connect-card">
              <div class="agent-connect-copy">
                <div class="agent-connect-title">Let AI agents connect</div>
                <div class="agent-connect-desc">
                  Codex, Gemini CLI, Claude Code, and other agents can connect on their own. Paste this prompt into the agent: karsabase will ask you which spaces it may use and show a code to enter in the agent.
                </div>
              </div>
              <div class="agent-connect-actions">
                <button
                  type="button"
                  class="secondary-btn"
                  onclick={() => void api.copyText(api.buildAgentPrompt(), "prompt")}
                >
                  {api.copiedHint === "prompt" ? "Copied" : "Copy prompt"}
                </button>
              </div>
            </div>

            {#if api.localApiStatus.pending_pairings.length > 0}
              <div class="pairing-requests-list">
                {#each api.localApiStatus.pending_pairings as p (p.id)}
                  {@const sel = api.pairingSelections[p.id] ?? { allowAll: false, spaceIds: [], access: "read" }}
                  <div class="pairing-card">
                    <div class="pairing-head">
                      <div>
                        <div class="pairing-title">Pairing request: {p.app_name}</div>
                        <div class="pairing-sub">Enter this code in the agent after choosing which spaces it may use.</div>
                      </div>
                      <div class="pairing-code-pill">{p.code}</div>
                    </div>
                    <div class="space-check-list">
                      {#each spaces as sp (sp.id)}
                        <label class="space-check-item" class:disabled={sel.allowAll}>
                          <input
                            type="checkbox"
                            disabled={sel.allowAll}
                            checked={sel.allowAll || sel.spaceIds.includes(sp.id)}
                            onchange={() => api.togglePairingSpace(p.id, sp.id, spaces)}
                          />
                          <span>{sp.name}</span>
                        </label>
                      {/each}
                      <label class="space-check-item allow-all">
                        <input
                          type="checkbox"
                          checked={sel.allowAll}
                          onchange={(e) =>
                            api.updatePairingField(p.id, {
                              allowAll: (e.currentTarget as HTMLInputElement).checked,
                            }, spaces)}
                        />
                        <span>All spaces (including future spaces)</span>
                      </label>
                    </div>
                    <div class="pairing-footer">
                      <select
                        class="select-input pairing-select"
                        value={sel.access}
                        onchange={(e) =>
                          api.updatePairingField(p.id, {
                            access: (e.currentTarget as HTMLSelectElement).value as "read" | "read_write",
                          }, spaces)}
                      >
                        <option value="read">Read only</option>
                        <option value="read_write">Read and write</option>
                      </select>
                      <div class="pairing-btns">
                        <button
                          type="button"
                          class="ghost-btn danger"
                          onclick={() => void api.handleRejectPairing(p.id)}
                        >
                          Reject
                        </button>
                        <button
                          type="button"
                          class="primary-btn"
                          onclick={() => void api.handleApprovePairing(p, spaces)}
                        >
                          Approve
                        </button>
                      </div>
                    </div>
                  </div>
                {/each}
              </div>
            {/if}

            {#if api.apiKeyError}
              <div class="api-error">{api.apiKeyError}</div>
            {/if}

            {#if api.revealedPlaintext}
              <div class="key-reveal-banner">
                <div class="key-reveal-head">
                  <strong>Save key for “{api.revealedKeyName}”</strong>
                  <span>Shown only once. Copy and store it somewhere safe.</span>
                </div>
                <div class="key-reveal-row">
                  <code class="key-reveal-code">{api.revealedPlaintext}</code>
                  <button
                    type="button"
                    class="secondary-btn"
                    onclick={() => void api.copyText(api.revealedPlaintext!, "reveal")}
                  >
                    {api.copiedHint === "reveal" ? "Copied" : "Copy"}
                  </button>
                  <button
                    type="button"
                    class="ghost-btn"
                    onclick={() => (api.revealedPlaintext = null)}
                  >
                    Done
                  </button>
                </div>
              </div>
            {/if}

            {#if api.showCreateKeyForm}
              <div class="create-key-panel">
                <div class="create-key-title">Create API key</div>
                <label class="field-label">
                  <span>Name</span>
                  <input
                    type="text"
                    class="text-input"
                    placeholder="e.g. Claude Code, Antigravity"
                    bind:value={api.newKeyName}
                  />
                </label>

                <div class="field-group">
                  <div class="field-label-text">Spaces</div>
                  <div class="space-check-list">
                    {#each spaces as sp (sp.id)}
                      <label class="space-check-item" class:disabled={api.newKeyAllowAll}>
                        <input
                          type="checkbox"
                          disabled={api.newKeyAllowAll}
                          checked={api.newKeyAllowAll || api.newKeySpaceIds.includes(sp.id)}
                          onchange={() => api.toggleNewKeySpace(sp.id)}
                        />
                        <span>{sp.name}</span>
                      </label>
                    {/each}
                    <label class="space-check-item allow-all">
                      <input type="checkbox" bind:checked={api.newKeyAllowAll} />
                      <span>All spaces (including future spaces)</span>
                    </label>
                  </div>
                </div>

                <div class="form-row-2">
                  <label class="field-label">
                    <span>Access</span>
                    <select class="select-input" bind:value={api.newKeyAccess}>
                      <option value="read">Read only</option>
                      <option value="read_write">Read and write</option>
                    </select>
                  </label>
                  <label class="field-label">
                    <span>Expires</span>
                    <select
                      class="select-input"
                      value={api.newKeyExpiresDays === null ? "never" : String(api.newKeyExpiresDays)}
                      onchange={(e) => {
                        const v = (e.currentTarget as HTMLSelectElement).value;
                        api.newKeyExpiresDays = v === "never" ? null : Number(v);
                      }}
                    >
                      <option value="never">Never</option>
                      <option value="7">7 days</option>
                      <option value="30">30 days</option>
                      <option value="90">90 days</option>
                    </select>
                  </label>
                </div>

                <div class="create-key-actions">
                  <button
                    type="button"
                    class="ghost-btn"
                    onclick={() => (api.showCreateKeyForm = false)}
                  >
                    Cancel
                  </button>
                  <button
                    type="button"
                    class="primary-btn"
                    disabled={api.creatingKey}
                    onclick={() => void api.handleCreateKey()}
                  >
                    {api.creatingKey ? "Creating..." : "Create key"}
                  </button>
                </div>
              </div>
            {/if}

            <div class="keys-table-wrap">
              {#if api.apiKeysLoading}
                <div class="keys-empty">Loading keys...</div>
              {:else if api.apiKeys.length === 0}
                <div class="keys-empty">
                  No API keys yet. Create one to connect an app or script.
                </div>
              {:else}
                <div class="keys-table-header">
                  <span>Name</span>
                  <span>Key</span>
                  <span>Created</span>
                  <span>Last used</span>
                  <span>Expires</span>
                  <span>Access</span>
                  <span></span>
                </div>
                {#each api.apiKeys as k (k.id)}
                  {@const expired = api.isKeyExpired(k)}
                  {@const revoked = k.revoked_at !== null}
                  <div class="keys-table-row" class:inactive={revoked || expired}>
                    <div class="kt-name-cell">
                      <span class="key-name">{k.name}</span>
                      {#if revoked}
                        <span class="status-badge revoked">Revoked</span>
                      {:else if expired}
                        <span class="status-badge expired">Expired</span>
                      {/if}
                    </div>
                    <code class="kt-key-cell">{k.key_prefix}</code>
                    <span class="kt-date-cell">{api.formatEpochDate(k.created_at)}</span>
                    <span class="kt-date-cell">{api.formatRelativeDate(k.last_used_at)}</span>
                    <span class="kt-date-cell">{api.formatEpochDate(k.expires_at)}</span>
                    <div class="kt-access-cell">
                      <div class="key-access-label">
                        {k.access === "read_write" ? "Read and write" : "Read only"}
                      </div>
                      <div class="key-scope-label">{api.formatSpaceScope(k.allowed_space_ids, spaces)}</div>
                    </div>
                    <div class="kt-menu-cell">
                      <button
                        type="button"
                        class="key-more-btn"
                        aria-label={`Actions for ${k.name}`}
                        onclick={() => (api.openKeyMenuId = api.openKeyMenuId === k.id ? null : k.id)}
                      >
                        <Icon name="more" size={16} />
                      </button>
                      {#if api.openKeyMenuId === k.id}
                        <div class="key-menu-popover">
                          {#if !revoked}
                            <button
                              type="button"
                              class="key-menu-item"
                              title="Stops access immediately while keeping key history"
                              onclick={() => {
                                api.openKeyMenuId = null;
                                void api.handleRevokeKey(k.id);
                              }}
                            >
                              Revoke key
                            </button>
                          {/if}
                          <button
                            type="button"
                            class="key-menu-item danger"
                            title="Permanently removes this key record"
                            onclick={() => {
                              api.openKeyMenuId = null;
                              void api.handleDeleteKey(k.id);
                            }}
                          >
                            Delete
                          </button>
                        </div>
                      {/if}
                    </div>
                  </div>
                {/each}
              {/if}
            </div>
          </section>

<style>
  .api-status-bar {
    margin-top: 12px;
    padding: 10px 14px;
    border-radius: 10px;
    border: 1px solid var(--border-subtle);
    background: rgba(var(--ink-rgb), 0.025);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .api-addr-group {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }

  .api-addr-label {
    font-size: 12.5px;
    color: var(--text-secondary);
  }

  .api-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: rgba(var(--ink-rgb), 0.25);
  }

  .api-dot.on {
    background: #4ade80;
    box-shadow: 0 0 8px rgba(74, 222, 128, 0.65);
  }

  .api-addr-value {
    font-size: 12px;
    padding: 2px 7px;
    border-radius: 5px;
    background: rgba(var(--ink-rgb), 0.06);
    color: var(--text-primary);
  }

  .api-toggle-wrap {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
    color: var(--text-primary);
  }

  .api-toggle-text {
    font-size: 12px;
    color: var(--text-secondary);
  }

  .api-switch {
    width: 34px;
    height: 20px;
    border-radius: 99px;
    background: rgba(var(--ink-rgb), 0.14);
    padding: 2px;
    display: inline-flex;
    align-items: center;
    transition: background 140ms ease;
  }

  .api-switch.on {
    background: #60a5fa;
  }

  .api-switch-thumb {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
    transition: transform 140ms ease;
  }

  .api-switch.on .api-switch-thumb {
    transform: translateX(14px);
  }

  .pairing-requests-list {
    margin-top: 12px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .pairing-card {
    padding: 12px 14px;
    border-radius: 10px;
    border: 1px solid rgba(96, 165, 250, 0.45);
    background: rgba(96, 165, 250, 0.07);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .pairing-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .pairing-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .pairing-sub {
    font-size: 11.5px;
    color: var(--text-secondary);
    margin-top: 2px;
  }

  .pairing-code-pill {
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 20px;
    font-weight: 700;
    letter-spacing: 0.16em;
    padding: 6px 12px;
    border-radius: 8px;
    background: var(--bg-input);
    border: 1px solid rgba(96, 165, 250, 0.5);
    color: #93c5fd;
    flex-shrink: 0;
  }

  .pairing-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .pairing-select {
    height: 30px;
    font-size: 12px;
  }

  .pairing-btns {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }

  .agent-connect-card {
    margin-top: 12px;
    padding: 12px 14px;
    border-radius: 10px;
    border: 1px solid var(--border-subtle);
    background: rgba(var(--ink-rgb), 0.03);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }

  .agent-connect-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .agent-connect-desc {
    font-size: 12px;
    color: var(--text-secondary);
    margin-top: 2px;
  }

  .agent-connect-actions {
    display: inline-flex;
    gap: 8px;
  }

  .primary-btn {
    background: var(--text-primary);
    color: #141517;
  }

  .primary-btn:hover:not(:disabled) {
    opacity: 0.9;
  }

  .primary-btn:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .key-reveal-banner {
    margin-top: 12px;
    padding: 12px 14px;
    border-radius: 10px;
    border: 1px solid rgba(74, 222, 128, 0.35);
    background: rgba(74, 222, 128, 0.08);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .key-reveal-head {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 8px;
    font-size: 12px;
    color: var(--text-secondary);
  }

  .key-reveal-head strong {
    color: #86efac;
    font-size: 12.5px;
  }

  .key-reveal-row {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .key-reveal-code {
    flex: 1;
    min-width: 180px;
    padding: 6px 8px;
    border-radius: 6px;
    background: rgba(0, 0, 0, 0.35);
    color: var(--text-primary);
    font-size: 11.5px;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .create-key-panel {
    margin-top: 12px;
    padding: 14px;
    border-radius: 10px;
    border: 1px solid var(--border-strong);
    background: rgba(var(--ink-rgb), 0.025);
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .create-key-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .field-label {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
    color: var(--text-secondary);
  }

  .field-label-text {
    font-size: 12px;
    color: var(--text-secondary);
    margin-bottom: 6px;
  }

  .space-check-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px;
    border-radius: 8px;
    border: 1px solid var(--border-subtle);
    background: var(--bg-input);
  }

  .space-check-item {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12.5px;
    color: var(--text-primary);
    cursor: pointer;
  }

  .space-check-item.disabled {
    opacity: 0.5;
  }

  .space-check-item.allow-all {
    margin-top: 4px;
    padding-top: 6px;
    border-top: 1px solid var(--border-subtle);
    color: var(--text-secondary);
    font-size: 12px;
  }

  .form-row-2 {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }

  .create-key-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }

  .key-name {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-primary);
  }

  .status-badge {
    font-size: 10px;
    font-weight: 600;
    padding: 1px 6px;
    border-radius: 99px;
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }

  .status-badge.revoked {
    background: rgba(248, 113, 113, 0.16);
    color: #fca5a5;
  }

  .status-badge.expired {
    background: rgba(251, 191, 36, 0.16);
    color: #fde68a;
  }

  .key-access-label {
    font-size: 12px;
    font-weight: 500;
    color: var(--text-primary);
  }

  .key-scope-label {
    font-size: 11px;
    color: var(--text-muted);
  }

  .api-addr-prefix {
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 12px;
    color: var(--text-secondary);
  }

  .api-port-input {
    width: 78px;
    height: 26px;
    padding: 0 8px;
    border-radius: 6px;
    border: 1px solid var(--border-strong);
    background: var(--bg-card);
    color: var(--text-primary);
    font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
    font-size: 12px;
  }

  .keys-table-wrap {
    margin-top: 16px;
  }

  .keys-table-header {
    display: grid;
    grid-template-columns: minmax(140px, 1.5fr) minmax(90px, 0.9fr) minmax(88px, 0.85fr) minmax(74px, 0.7fr) minmax(66px, 0.65fr) minmax(110px, 1fr) 36px;
    gap: 10px;
    padding: 0 8px 8px;
    font-size: 11.5px;
    color: var(--text-muted);
    border-bottom: 1px solid var(--border-subtle);
  }

  .keys-table-row {
    display: grid;
    grid-template-columns: minmax(140px, 1.5fr) minmax(90px, 0.9fr) minmax(88px, 0.85fr) minmax(74px, 0.7fr) minmax(66px, 0.65fr) minmax(110px, 1fr) 36px;
    gap: 10px;
    align-items: center;
    padding: 12px 8px;
    border-bottom: 1px solid var(--border-subtle);
  }

  .keys-table-row.inactive {
    opacity: 0.55;
  }

  .kt-name-cell {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
  }

  .kt-key-cell {
    font-size: 12px;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .kt-date-cell {
    font-size: 12px;
    color: var(--text-secondary);
    white-space: nowrap;
  }

  .kt-access-cell {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .kt-menu-cell {
    position: relative;
    display: flex;
    justify-content: flex-end;
  }

  .key-more-btn {
    width: 28px;
    height: 28px;
    border-radius: 7px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
  }

  .key-more-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .key-menu-popover {
    position: absolute;
    top: calc(100% + 4px);
    right: 0;
    min-width: 128px;
    padding: 4px;
    border-radius: 9px;
    border: 1px solid var(--border-strong);
    background: var(--bg-frame);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.4);
    z-index: 40;
    display: flex;
    flex-direction: column;
  }

  .key-menu-item {
    width: 100%;
    text-align: left;
    padding: 7px 10px;
    border-radius: 6px;
    font-size: 12.5px;
    color: var(--text-primary);
  }

  .key-menu-item:hover {
    background: var(--bg-surface-hover);
  }

  .key-menu-item.danger {
    color: #fca5a5;
  }

  .key-menu-item.danger:hover {
    background: rgba(239, 68, 68, 0.14);
  }
</style>
