<script lang="ts">
  import { onMount } from "svelte";
  import { clearAuditLog, exportAuditLog, listAuditLog } from "$lib/api/audit";
  import type { AuditLogEntry } from "$lib/domain/types";

  const AUDIT_PAGE_SIZE = 100;

  let auditLog = $state<AuditLogEntry[]>([]);
  let auditLogLoading = $state(false);
  let auditLoadingMore = $state(false);
  let auditLogError = $state<string | null>(null);
  let auditActionFilter = $state("");
  let auditResultFilter = $state("");
  let auditHasMore = $state(false);

  onMount(() => {
    void loadAuditLog(true);
  });

  async function loadAuditLog(reset = true) {
    if (!reset && auditLog.length === 0) return;
    if (reset) {
      auditLogLoading = true;
    } else {
      auditLoadingMore = true;
    }
    auditLogError = null;
    try {
      const last = reset ? null : auditLog[auditLog.length - 1];
      const page = await listAuditLog({
        limit: AUDIT_PAGE_SIZE,
        actionPrefix: auditActionFilter || null,
        result: auditResultFilter || null,
        beforeTs: last?.ts ?? null,
        beforeId: last?.id ?? null,
      });
      auditLog = reset ? page : [...auditLog, ...page];
      auditHasMore = page.length === AUDIT_PAGE_SIZE;
    } catch (err) {
      auditLogError = err instanceof Error ? err.message : String(err);
    } finally {
      auditLogLoading = false;
      auditLoadingMore = false;
    }
  }

  async function handleClearAuditLog() {
    auditLogError = null;
    try {
      await clearAuditLog();
      auditLog = [];
      auditHasMore = false;
    } catch (err) {
      auditLogError = err instanceof Error ? err.message : String(err);
    }
  }

  async function handleExportAuditLog(format: "json" | "csv") {
    auditLogError = null;
    try {
      const data = await exportAuditLog(format, {
        actionPrefix: auditActionFilter || null,
        result: auditResultFilter || null,
      });
      const blob = new Blob([data], {
        type:
          format === "json"
            ? "application/json;charset=utf-8"
            : "text/csv;charset=utf-8",
      });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = `karsabase-audit-log.${format}`;
      a.click();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
    } catch (err) {
      auditLogError = err instanceof Error ? err.message : String(err);
    }
  }

  function formatAuditTime(epochSecs: number): string {
    return new Date(epochSecs * 1000).toLocaleString();
  }

  function formatAuditDetail(entry: AuditLogEntry): string {
    if (!entry.detail || typeof entry.detail !== "object") return "";
    const detail = entry.detail as Record<string, unknown>;
    if (typeof detail.reason === "string") return detail.reason;
    if (typeof detail.error === "string") return detail.error;
    return "";
  }
</script>

          <div class="page-heading page-heading-row">
            <div>
              <h2>Audit log</h2>
              <p class="page-desc">
                Recent agent, API, and pairing activity. Secrets are never stored.
              </p>
            </div>
            <div class="audit-panel-actions">
              <button
                type="button"
                class="secondary-btn compact"
                disabled={auditLogLoading}
                onclick={() => void loadAuditLog(true)}
              >
                {auditLogLoading ? "Refreshing..." : "Refresh"}
              </button>
              <button
                type="button"
                class="secondary-btn compact"
                onclick={() => void handleExportAuditLog("json")}
              >
                Export JSON
              </button>
              <button
                type="button"
                class="secondary-btn compact"
                onclick={() => void handleExportAuditLog("csv")}
              >
                Export CSV
              </button>
              <button
                type="button"
                class="ghost-btn compact"
                disabled={auditLog.length === 0}
                onclick={() => void handleClearAuditLog()}
              >
                Clear
              </button>
            </div>
          </div>

          <section class="section">
            <div class="audit-toolbar">
              <select
                class="select-input audit-filter-select"
                value={auditActionFilter}
                aria-label="Filter audit log by action"
                onchange={(e) => {
                  auditActionFilter = (e.currentTarget as HTMLSelectElement).value;
                  void loadAuditLog(true);
                }}
              >
                <option value="">All actions</option>
                <option value="auth.">Auth failures</option>
                <option value="pairing.">Pairing</option>
                <option value="apikey.">API keys</option>
                <option value="agent.">Agent connections</option>
                <option value="local_api.">Local API</option>
                <option value="doc.">Documents</option>
                <option value="board.">Boards</option>
                <option value="object.">Object deletes</option>
              </select>
              <select
                class="select-input audit-filter-select"
                value={auditResultFilter}
                aria-label="Filter audit log by result"
                onchange={(e) => {
                  auditResultFilter = (e.currentTarget as HTMLSelectElement).value;
                  void loadAuditLog(true);
                }}
              >
                <option value="">All results</option>
                <option value="ok">ok</option>
                <option value="denied">denied</option>
                <option value="error">error</option>
              </select>
            </div>
            {#if auditLogError}
              <div class="api-error">{auditLogError}</div>
            {/if}
            {#if auditLog.length === 0}
              <div class="keys-empty">No audit entries yet.</div>
            {:else}
              <div class="audit-list">
                {#each auditLog as entry (entry.id)}
                  {@const reason = formatAuditDetail(entry)}
                  <div class="audit-row">
                    <span class="audit-time">{formatAuditTime(entry.ts)}</span>
                    <span class="audit-actor">
                      {entry.actor_name || entry.actor_kind}
                    </span>
                    <code class="audit-action">{entry.action}</code>
                    <span
                      class="audit-result"
                      class:ok={entry.result === "ok"}
                      class:denied={entry.result === "denied"}
                      class:error={entry.result === "error"}
                    >
                      {entry.result}
                    </span>
                    <span class="audit-target" title={reason}>
                      {entry.object_id ?? entry.space_id ?? "—"}{#if reason}
                        · {reason}{/if}
                    </span>
                  </div>
                {/each}
              </div>
              {#if auditHasMore}
                <div class="audit-footer">
                  <button
                    type="button"
                    class="secondary-btn compact"
                    disabled={auditLoadingMore}
                    onclick={() => void loadAuditLog(false)}
                  >
                    {auditLoadingMore ? "Loading..." : "Load more"}
                  </button>
                </div>
              {/if}
            {/if}
          </section>

<style>
  .audit-panel-actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 6px;
    flex-shrink: 0;
  }

  .audit-toolbar {
    display: flex;
    gap: 8px;
    margin-bottom: 10px;
  }

  .audit-filter-select {
    max-width: 190px;
    height: 30px;
    font-size: 12px;
  }

  .audit-footer {
    display: flex;
    justify-content: center;
    margin-top: 8px;
  }

  .audit-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 260px;
    overflow-y: auto;
  }

  .audit-row {
    display: grid;
    grid-template-columns: 140px 110px 120px 56px minmax(0, 1fr);
    gap: 8px;
    align-items: center;
    padding: 6px 8px;
    border-radius: 6px;
    font-size: 12px;
  }

  .audit-row:hover {
    background: var(--bg-surface-hover);
  }

  .audit-time {
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .audit-actor {
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .audit-action {
    color: var(--text-primary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .audit-result {
    font-weight: 600;
    text-transform: uppercase;
    font-size: 10.5px;
    letter-spacing: 0.03em;
    color: var(--text-secondary);
  }

  .audit-result.ok {
    color: #86efac;
  }

  .audit-result.denied {
    color: #fcd34d;
  }

  .audit-result.error {
    color: #fca5a5;
  }

  .audit-target {
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
