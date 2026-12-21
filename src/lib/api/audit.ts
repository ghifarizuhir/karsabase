import { invoke } from "@tauri-apps/api/core";
import type { AuditLogEntry, AuditLogFilter } from "../domain/types";
import { isTauriRuntime } from "./client";

const loadAudit = () => import("../preview/audit");

export async function listAuditLog(
  filter: AuditLogFilter = {}
): Promise<AuditLogEntry[]> {
  if (isTauriRuntime()) {
    return await invoke<AuditLogEntry[]>("list_audit_log_cmd", {
      limit: filter.limit ?? 100,
      beforeTs: filter.beforeTs ?? null,
      beforeId: filter.beforeId ?? null,
      actionPrefix: filter.actionPrefix ?? null,
      resultFilter: filter.result ?? null,
    });
  }
  return await (await loadAudit()).previewListAuditLog(filter);
}

export async function exportAuditLog(
  format: "json" | "csv",
  filter: Pick<AuditLogFilter, "actionPrefix" | "result"> = {}
): Promise<string> {
  if (isTauriRuntime()) {
    return await invoke<string>("export_audit_log_cmd", {
      format,
      actionPrefix: filter.actionPrefix ?? null,
      resultFilter: filter.result ?? null,
    });
  }
  return await (await loadAudit()).previewExportAuditLog(format, filter);
}

export async function clearAuditLog(): Promise<void> {
  if (isTauriRuntime()) {
    await invoke("clear_audit_log_cmd");
  }
}

// ---------------------------------------------------------------------------
// Local HTTP API & Interactive Pairing
// ---------------------------------------------------------------------------
