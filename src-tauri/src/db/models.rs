use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Space {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub source_kind: String,
    pub root_path: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectType {
    pub id: String,
    pub space_id: String,
    pub key: String,
    pub name: String,
    pub icon: String,
    pub default_properties_json: String,
    pub layout: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardData {
    pub object_id: String,
    pub doc_json: String,
    pub schema_version: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveBoardInput {
    pub object_id: String,
    pub doc_json: String,
    pub schema_version: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyDef {
    pub id: String,
    pub space_id: String,
    pub key: String,
    pub name: String,
    pub data_type: String,
    pub options_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectSummary {
    pub id: String,
    pub space_id: String,
    pub type_id: String,
    pub title: String,
    pub icon: String,
    pub folder_path: String,
    pub file_rel_path: Option<String>,
    pub is_archived: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyValue {
    pub object_id: String,
    pub property_id: String,
    pub value_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub id: String,
    pub object_id: String,
    pub parent_block_id: Option<String>,
    pub position: i64,
    pub block_type: String,
    pub content_json: String,
    pub props_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectDetail {
    pub object: ObjectSummary,
    pub cover: String,
    pub property_values: Vec<PropertyValue>,
    pub blocks: Vec<Block>,
    pub file_mtime_ms: Option<i64>,
    pub file_hash: Option<String>,
    pub has_frontmatter: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateObjectInput {
    pub space_id: String,
    pub type_id: String,
    pub title: Option<String>,
    pub icon: Option<String>,
    pub folder_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateObjectInput {
    pub id: String,
    pub title: Option<String>,
    pub icon: Option<String>,
    pub cover: Option<String>,
    pub type_id: Option<String>,
    pub folder_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetPropertyValueInput {
    pub object_id: String,
    pub property_id: String,
    pub value_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateObjectTypeInput {
    pub space_id: String,
    pub key: Option<String>,
    pub name: String,
    pub icon: Option<String>,
    pub layout: Option<String>,
    pub default_properties_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePropertyDefInput {
    pub space_id: String,
    pub key: Option<String>,
    pub name: String,
    pub data_type: String,
    pub options_json: Option<String>,
    pub attach_to_type_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockInput {
    pub id: Option<String>,
    pub parent_block_id: Option<String>,
    pub block_type: String,
    pub content_json: String,
    pub props_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveBlocksInput {
    pub object_id: String,
    pub blocks: Vec<BlockInput>,
    #[serde(default)]
    pub expected_hash: Option<String>,
    #[serde(default)]
    pub force_overwrite: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenLinkedFolderInput {
    pub root_path: String,
    pub name: Option<String>,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkedSyncResult {
    pub space: Space,
    pub added: usize,
    pub updated: usize,
    pub removed: usize,
    pub skipped_count: usize,
    pub truncated: bool,
    pub first_object_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectDiskStatus {
    pub status: String,
    pub file_rel_path: Option<String>,
    pub disk_mtime_ms: Option<i64>,
    pub db_mtime_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacklinkItem {
    pub source_object_id: String,
    pub source_title: String,
    pub source_type_id: String,
    pub source_block_id: String,
    pub snippet: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub id: String,
    pub object_id: String,
    pub space_id: String,
    pub title: String,
    pub type_id: String,
    pub type_key: String,
    pub type_name: String,
    pub layout: String,
    pub icon: String,
    pub folder_path: String,
    pub snippet: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectWithProperties {
    pub object: ObjectSummary,
    pub cover: String,
    pub property_values: Vec<PropertyValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViewDef {
    pub id: String,
    pub space_id: String,
    pub source_type_id: Option<String>,
    pub name: String,
    pub view_type: String,
    pub filters_json: String,
    pub sorts_json: String,
    pub group_by_property_id: Option<String>,
    pub visible_properties_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateViewInput {
    pub space_id: String,
    pub source_type_id: Option<String>,
    pub name: String,
    pub view_type: String,
    pub filters_json: Option<String>,
    pub sorts_json: Option<String>,
    pub group_by_property_id: Option<String>,
    pub visible_properties_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateViewInput {
    pub id: String,
    pub name: Option<String>,
    pub view_type: Option<String>,
    pub filters_json: Option<String>,
    pub sorts_json: Option<String>,
    pub group_by_property_id: Option<String>,
    pub visible_properties_json: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CreateSpaceInput {
    pub name: String,
    pub icon: Option<String>,
    #[serde(default)]
    pub template_key: Option<String>,
    #[serde(default)]
    pub include_samples: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSpaceInput {
    pub id: String,
    pub name: Option<String>,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportMarkdownInput {
    pub space_id: String,
    pub type_id: String,
    pub title: String,
    pub markdown: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FolderImportFile {
    pub relative_path: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportSpaceFromFolderInput {
    pub space_name: String,
    pub icon: Option<String>,
    pub files: Vec<FolderImportFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportSpaceFromFolderResult {
    pub space: Space,
    pub imported_count: usize,
    pub skipped_count: usize,
    pub first_object_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceSnapshot {
    pub spaces: Vec<Space>,
    pub active_space_id: String,
    pub object_types: Vec<ObjectType>,
    pub property_defs: Vec<PropertyDef>,
    pub objects: Vec<ObjectSummary>,
    pub folders: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FolderPathInput {
    pub space_id: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenameFolderInput {
    pub space_id: String,
    pub old_path: String,
    pub new_path: String,
}
