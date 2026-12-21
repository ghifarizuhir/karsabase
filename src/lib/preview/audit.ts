import type { AuditLogEntry, AuditLogFilter } from "../domain/types";

export async function previewListAuditLog(
  filter: AuditLogFilter = {}
): Promise<AuditLogEntry[]> {
  return [];
}

export async function previewExportAuditLog(
  format: "json" | "csv",
  filter: Pick<AuditLogFilter, "actionPrefix" | "result"> = {}
): Promise<string> {
  return format === "json"
    ? "[]"
    : "id,ts,actor_kind,actor_id,actor_name,action,space_id,object_id,result,detail_json\n";
}
