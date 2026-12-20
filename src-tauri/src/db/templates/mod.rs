mod blank;
mod engineering;
mod finance_ops;
mod hr_hiring;
mod product_pm;

use crate::board_ops::{apply_board_ops, BoardMutationOp};
use crate::db::{
    invalid_input, parse_markdown_to_blocks, save_board, seed_space_defaults, set_property_value,
    sync_object_fts, SaveBoardInput, SetPropertyValueInput,
};
use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpaceTemplateInfo {
    pub key: String,
    pub name: String,
    pub tagline: String,
    pub icon: String,
    pub recommended_for: String,
    pub default_space_name: String,
    pub landing_type_key: Option<String>,
    pub object_type_names: Vec<String>,
    pub view_names: Vec<String>,
    pub folders: Vec<String>,
    pub sample_doc_titles: Vec<String>,
    pub sample_board_title: Option<String>,
}

pub(super) struct TemplatePropSpec {
    pub key: &'static str,
    pub name: &'static str,
    pub data_type: &'static str,
    pub options_json: &'static str,
}

pub(super) struct TemplateTypeSpec {
    pub key: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub layout: &'static str,
    pub default_prop_keys: &'static [&'static str],
}

pub(super) struct TemplateViewSpec {
    pub name: &'static str,
    pub source_type_key: &'static str,
    pub view_type: &'static str,
    pub group_by_key: Option<&'static str>,
    pub sort_by_key: Option<&'static str>,
    pub sort_dir: Option<&'static str>,
    pub visible_prop_keys: &'static [&'static str],
}

pub(super) struct TemplateDocSpec {
    pub title: &'static str,
    pub icon: &'static str,
    pub type_key: &'static str,
    pub folder_path: &'static str,
    pub markdown: &'static str,
    pub props: &'static [(&'static str, &'static str)], // (prop_key, raw value_json)
}

pub(super) struct TemplateBoardSpec {
    pub title: &'static str,
    pub folder_path: &'static str,
    pub ops: fn() -> Vec<BoardMutationOp>,
}

pub(super) struct SpaceTemplateSpec {
    pub key: &'static str,
    pub name: &'static str,
    pub tagline: &'static str,
    pub icon: &'static str,
    pub recommended_for: &'static str,
    pub default_space_name: &'static str,
    pub landing_type_key: Option<&'static str>,
    pub properties: &'static [TemplatePropSpec],
    pub object_types: &'static [TemplateTypeSpec],
    pub views: &'static [TemplateViewSpec],
    pub folders: &'static [&'static str],
    pub sample_docs: &'static [TemplateDocSpec],
    pub sample_board: Option<TemplateBoardSpec>,
}

fn find_spec(key: &str) -> Option<SpaceTemplateSpec> {
    match key {
        "engineering" => Some(engineering::spec()),
        "product_pm" => Some(product_pm::spec()),
        "hr_hiring" => Some(hr_hiring::spec()),
        "finance_ops" => Some(finance_ops::spec()),
        _ => None,
    }
}

fn info_from_spec(spec: &SpaceTemplateSpec) -> SpaceTemplateInfo {
    SpaceTemplateInfo {
        key: spec.key.to_string(),
        name: spec.name.to_string(),
        tagline: spec.tagline.to_string(),
        icon: spec.icon.to_string(),
        recommended_for: spec.recommended_for.to_string(),
        default_space_name: spec.default_space_name.to_string(),
        landing_type_key: spec.landing_type_key.map(str::to_string),
        object_type_names: spec
            .object_types
            .iter()
            .map(|t| t.name.to_string())
            .collect(),
        view_names: spec
            .views
            .iter()
            .map(|v| format!("{} ({})", v.name, v.view_type))
            .collect(),
        folders: spec.folders.iter().map(|f| (*f).to_string()).collect(),
        sample_doc_titles: spec
            .sample_docs
            .iter()
            .map(|d| d.title.to_string())
            .collect(),
        sample_board_title: spec.sample_board.as_ref().map(|b| b.title.to_string()),
    }
}

/// Lists all built-in starter space templates for the Create Space UI.
pub fn list_space_templates() -> Vec<SpaceTemplateInfo> {
    vec![
        blank::info(),
        info_from_spec(&engineering::spec()),
        info_from_spec(&product_pm::spec()),
        info_from_spec(&hr_hiring::spec()),
        info_from_spec(&finance_ops::spec()),
    ]
}

#[allow(clippy::too_many_arguments)]
fn insert_doc_on_tx(
    conn: &Connection,
    space_id: &str,
    type_id: &str,
    title: &str,
    icon: &str,
    folder_path: &str,
    markdown: &str,
    now: i64,
) -> Result<String> {
    let object_id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO objects (id, space_id, type_id, title, icon, folder_path, is_archived, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7, ?8)",
        params![object_id, space_id, type_id, title, icon, folder_path, now, now],
    )?;

    let blocks = parse_markdown_to_blocks(markdown);
    for (pos, b) in blocks.into_iter().enumerate() {
        conn.execute(
            "INSERT INTO blocks (id, object_id, parent_block_id, position, block_type, content_json, props_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                Uuid::new_v4().to_string(),
                object_id,
                b.parent_block_id,
                pos as i64,
                b.block_type,
                b.content_json,
                b.props_json
            ],
        )?;
    }

    sync_object_fts(conn, &object_id)?;
    Ok(object_id)
}

/// Seeds a newly created space according to `template_key` (must be called inside a transaction).
/// `template_key = None | Some("blank")` preserves `seed_space_defaults` behavior; when
/// `include_samples == Some(true)` on blank, seeds a single general Getting Started doc.
pub(crate) fn apply_space_template(
    conn: &Connection,
    space_id: &str,
    template_key: Option<&str>,
    include_samples: Option<bool>,
    now: i64,
) -> Result<()> {
    let key = template_key
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("blank");

    if key == "blank" {
        let page_type_id = seed_space_defaults(conn, space_id)?;
        if include_samples == Some(true) {
            insert_doc_on_tx(
                conn,
                space_id,
                &page_type_id,
                "Getting Started",
                "sparkles",
                "",
                blank::GETTING_STARTED_MD,
                now,
            )?;
        }
        return Ok(());
    }

    let spec =
        find_spec(key).ok_or_else(|| invalid_input(format!("unknown space template '{}'", key)))?;

    let mut prop_ids: HashMap<&str, String> = HashMap::new();
    for prop in spec.properties {
        let id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO property_defs (id, space_id, key, name, data_type, options_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id,
                space_id,
                prop.key,
                prop.name,
                prop.data_type,
                prop.options_json
            ],
        )?;
        prop_ids.insert(prop.key, id);
    }

    let mut type_ids: HashMap<&str, String> = HashMap::new();
    for ty in spec.object_types {
        let id = Uuid::new_v4().to_string();
        let default_ids: Vec<&str> = ty
            .default_prop_keys
            .iter()
            .filter_map(|pk| prop_ids.get(pk).map(String::as_str))
            .collect();
        let default_json = serde_json::to_string(&default_ids).unwrap_or_else(|_| "[]".to_string());
        conn.execute(
            "INSERT INTO object_types (id, space_id, key, name, icon, default_properties_json, layout)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id, space_id, ty.key, ty.name, ty.icon, default_json, ty.layout],
        )?;
        type_ids.insert(ty.key, id);
    }

    for view in spec.views {
        let Some(source_type_id) = type_ids.get(view.source_type_key) else {
            continue;
        };
        let group_by = view
            .group_by_key
            .and_then(|k| prop_ids.get(k))
            .map(String::as_str);
        let visible_ids: Vec<&str> = view
            .visible_prop_keys
            .iter()
            .filter_map(|pk| prop_ids.get(pk).map(String::as_str))
            .collect();
        let visible_json = serde_json::to_string(&visible_ids).unwrap_or_else(|_| "[]".to_string());
        let sorts_json = view
            .sort_by_key
            .and_then(|k| prop_ids.get(k))
            .map(|pid| {
                let dir = view.sort_dir.unwrap_or("asc");
                serde_json::json!([{ "propertyId": pid, "direction": dir }]).to_string()
            })
            .unwrap_or_else(|| "[]".to_string());
        conn.execute(
            "INSERT INTO views (id, space_id, source_type_id, name, view_type, filters_json, sorts_json, group_by_property_id, visible_properties_json)
             VALUES (?1, ?2, ?3, ?4, ?5, '[]', ?6, ?7, ?8)",
            params![
                Uuid::new_v4().to_string(),
                space_id,
                source_type_id,
                view.name,
                view.view_type,
                sorts_json,
                group_by,
                visible_json
            ],
        )?;
    }

    for folder in spec.folders {
        conn.execute(
            "INSERT OR IGNORE INTO folders (id, space_id, path, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![Uuid::new_v4().to_string(), space_id, folder, now],
        )?;
    }

    if include_samples.unwrap_or(true) {
        if let Some(ref board_spec) = spec.sample_board {
            if let Some(board_type_id) = type_ids.get("board") {
                let board_id = Uuid::new_v4().to_string();
                conn.execute(
                    "INSERT INTO objects (id, space_id, type_id, title, icon, folder_path, is_archived, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, 'layout-dashboard', ?5, 0, ?6, ?7)",
                    params![
                        board_id,
                        space_id,
                        board_type_id,
                        board_spec.title,
                        board_spec.folder_path,
                        now,
                        now
                    ],
                )?;
                let ops = (board_spec.ops)();
                let (doc_json, _) =
                    apply_board_ops("", board_spec.title, 1, &ops).map_err(invalid_input)?;
                save_board(
                    conn,
                    SaveBoardInput {
                        object_id: board_id.clone(),
                        doc_json,
                        schema_version: Some(1),
                    },
                )?;
                sync_object_fts(conn, &board_id)?;
            }
        }

        // Insert sample docs with monotonically increasing timestamps so the last doc
        // (`Getting Started — <Role>`) deterministically lands first in `objects`.
        for (idx, doc) in spec.sample_docs.iter().enumerate() {
            let Some(type_id) = type_ids.get(doc.type_key) else {
                continue;
            };
            let ts = now + 1 + idx as i64;
            let obj_id = insert_doc_on_tx(
                conn,
                space_id,
                type_id,
                doc.title,
                doc.icon,
                doc.folder_path,
                doc.markdown,
                ts,
            )?;
            for (pk, raw_val) in doc.props {
                if let Some(pid) = prop_ids.get(pk) {
                    if serde_json::from_str::<Value>(raw_val).is_ok() {
                        set_property_value(
                            conn,
                            SetPropertyValueInput {
                                object_id: obj_id.clone(),
                                property_id: pid.clone(),
                                value_json: (*raw_val).to_string(),
                            },
                        )?;
                    }
                }
            }
        }
    }

    Ok(())
}
