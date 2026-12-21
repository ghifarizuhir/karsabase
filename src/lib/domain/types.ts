export type PropertyDataType =
  | "text"
  | "number"
  | "checkbox"
  | "select"
  | "multi_select"
  | "date"
  | "url"
  | "relation";

export interface Space {
  id: string;
  name: string;
  icon: string;
  source_kind: "db" | "folder" | string;
  root_path: string | null;
  created_at: number;
  updated_at: number;
}

export interface ObjectType {
  id: string;
  space_id: string;
  key: string;
  name: string;
  icon: string;
  default_properties_json: string;
  layout: string;
}

export interface PropertyDef {
  id: string;
  space_id: string;
  key: string;
  name: string;
  data_type: PropertyDataType | string;
  options_json: string;
}

export interface ObjectSummary {
  id: string;
  space_id: string;
  type_id: string;
  title: string;
  icon: string;
  folder_path: string;
  file_rel_path: string | null;
  is_archived: boolean;
  created_at: number;
  updated_at: number;
}

export interface PropertyValue {
  object_id: string;
  property_id: string;
  value_json: string;
}

export type BlockType =
  | "paragraph"
  | "heading_1"
  | "heading_2"
  | "heading_3"
  | "todo"
  | "bullet_list"
  | "numbered_list"
  | "quote"
  | "code"
  | "divider"
  | "table"
  | "image";

export interface BlockTypeMeta {
  id: BlockType;
  label: string;
  shortcut: string;
  description: string;
}

export interface TextSpan {
  text: string;
}

export interface MentionSpan {
  type: "mention";
  object_id: string;
  label: string;
}

export type ContentSpan = TextSpan | MentionSpan;

export interface Block {
  id: string;
  object_id: string;
  parent_block_id: string | null;
  position: number;
  block_type: BlockType | string;
  content_json: string;
  props_json: string;
}

export interface BlockInput {
  id?: string | null;
  parent_block_id?: string | null;
  block_type: BlockType;
  content_json: string;
  props_json: string;
}

export interface SaveBlocksInput {
  object_id: string;
  blocks: BlockInput[];
  expected_hash?: string | null;
  force_overwrite?: boolean;
}

export interface OpenLinkedFolderInput {
  root_path: string;
  name?: string;
  icon?: string;
}

export interface LinkedSyncResult {
  space: Space;
  added: number;
  updated: number;
  removed: number;
  skipped_count: number;
  truncated: boolean;
  first_object_id: string | null;
}

export interface ObjectDiskStatus {
  status: "db" | "unchanged" | "modified" | "missing" | string;
  file_rel_path: string | null;
  disk_mtime_ms: number | null;
  db_mtime_ms: number | null;
}

export type ViewType = "table" | "kanban" | "list" | "gallery";

export interface SearchResult {
  object_id: string;
  title: string;
  type_id: string;
  icon: string;
  snippet: string;
  updated_at: number;
}

export interface ObjectWithProperties {
  object: ObjectSummary;
  property_values: PropertyValue[];
}

export interface ViewDef {
  id: string;
  space_id: string;
  source_type_id: string | null;
  name: string;
  view_type: ViewType | string;
  filters_json: string;
  sorts_json: string;
  group_by_property_id: string | null;
  visible_properties_json: string;
}

export interface CreateViewInput {
  space_id: string;
  source_type_id?: string | null;
  name: string;
  view_type: ViewType;
  filters_json?: string;
  sorts_json?: string;
  group_by_property_id?: string | null;
  visible_properties_json?: string;
}

export interface UpdateViewInput {
  id: string;
  name?: string;
  view_type?: ViewType;
  filters_json?: string;
  sorts_json?: string;
  group_by_property_id?: string | null;
  visible_properties_json?: string;
}

export interface CreateSpaceInput {
  name: string;
  icon?: string;
}

export interface UpdateSpaceInput {
  id: string;
  name?: string;
  icon?: string;
}

export interface ImportMarkdownInput {
  space_id: string;
  type_id: string;
  title: string;
  markdown: string;
}

export interface BacklinkItem {
  source_object_id: string;
  source_title: string;
  source_type_id: string;
  source_block_id: string;
  snippet: string;
}

export interface ObjectDetail {
  object: ObjectSummary;
  property_values: PropertyValue[];
  blocks: Block[];
  file_mtime_ms: number | null;
  file_hash: string | null;
  has_frontmatter: boolean;
}

export interface WorkspaceSnapshot {
  spaces: Space[];
  active_space_id: string;
  object_types: ObjectType[];
  property_defs: PropertyDef[];
  objects: ObjectSummary[];
  folders: string[];
}

export interface CreateObjectInput {
  space_id: string;
  type_id: string;
  title?: string;
  icon?: string;
  folder_path?: string;
}

export interface UpdateObjectInput {
  id: string;
  title?: string;
  icon?: string;
  type_id?: string;
  folder_path?: string;
}

export interface FolderPathInput {
  space_id: string;
  path: string;
}

export interface RenameFolderInput {
  space_id: string;
  old_path: string;
  new_path: string;
}

export interface FolderTreeNode {
  kind: "folder";
  name: string;
  path: string;
  children: FolderTreeNode[];
  objects: ObjectSummary[];
  objectCount: number;
}

export interface SetPropertyValueInput {
  object_id: string;
  property_id: string;
  value_json: string;
}

export interface CreateObjectTypeInput {
  space_id: string;
  key?: string;
  name: string;
  icon?: string;
  layout?: string;
  default_properties_json?: string;
}

export interface CreatePropertyDefInput {
  space_id: string;
  key?: string;
  name: string;
  data_type: PropertyDataType;
  options_json?: string;
  attach_to_type_id?: string;
}

export type ViewFilterOp =
  | "equals"
  | "not_equals"
  | "contains"
  | "is_empty"
  | "is_not_empty"
  | "gt"
  | "lt";

export interface ViewFilterRule {
  propertyId: string;
  op: ViewFilterOp;
  value?: string | number | boolean | null;
}

export interface ViewSortRule {
  propertyId: string;
  direction: "asc" | "desc";
}

export interface TableData {
  headers: string[];
  rows: string[][];
}

export interface InlineToken {
  kind: "text" | "bold" | "italic" | "code" | "strike";
  text: string;
}

export interface BoardData {
  object_id: string;
  doc_json: string;
  schema_version: number;
  updated_at: number;
}

export interface FolderImportFile {
  relative_path: string;
  content: string;
}

export interface ImportSpaceFromFolderInput {
  space_name: string;
  icon?: string;
  files: FolderImportFile[];
}

export interface ImportSpaceFromFolderResult {
  space: Space;
  imported_count: number;
  skipped_count: number;
  first_object_id: string | null;
}

export interface PreparedFolderImport {
  folderName: string;
  files: FolderImportFile[];
  skippedCount: number;
}

export interface AttachmentRecord {
  id: string;
  space_id: string;
  object_id: string;
  file_name: string;
  mime_type: string;
  size_bytes: number;
  sha256: string;
  created_at: number;
}

export interface VaultFsChangedPayload {
  space_id: string;
  rel_paths: string[];
}

export interface ApiKeyRecord {
  id: string;
  name: string;
  key_prefix: string;
  allowed_space_ids: string[];
  access: "read" | "read_write" | string;
  expires_at: number | null;
  last_used_at: number | null;
  revoked_at: number | null;
  created_at: number;
}

export interface CreatedApiKey {
  key: ApiKeyRecord;
  plaintext_key: string;
}

export interface CreateApiKeyInput {
  name: string;
  allowed_space_ids: string[];
  access: "read" | "read_write";
  expires_in_days: number | null;
}

export interface AuditLogEntry {
  id: string;
  ts: number;
  actor_kind: string;
  actor_id: string | null;
  actor_name: string | null;
  action: string;
  space_id: string | null;
  object_id: string | null;
  result: "ok" | "denied" | "error" | string;
  detail: unknown;
}

export interface AuditLogFilter {
  limit?: number;
  beforeTs?: number | null;
  beforeId?: string | null;
  actionPrefix?: string | null;
  result?: string | null;
}

export interface PendingPairingView {
  id: string;
  app_name: string;
  code: string;
  created_at: number;
  expires_at: number;
  status: "pending" | "approved" | "rejected" | string;
}

export interface LocalApiStatus {
  enabled: boolean;
  port: number;
  address: string;
  pending_pairings: PendingPairingView[];
}

export interface ApprovePairingInput {
  request_id: string;
  allowed_space_ids: string[];
  access: "read" | "read_write";
  expires_in_days: number | null;
}

export interface UpdateCheckResult {
  available: boolean;
  current_version: string;
  latest_version: string | null;
  release_url: string | null;
  last_checked_at: number | null;
  from_cache: boolean;
}

export interface LocalApiDataChangedPayload {
  space_id: string;
  object_id: string;
}
