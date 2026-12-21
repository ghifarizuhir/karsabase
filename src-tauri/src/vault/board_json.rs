/// Converts a board document JSON string into deterministic, Git-friendly canonical JSON
/// (keys sorted alphabetically via serde_json::Map/BTreeMap, pretty-printed, trailing newline)
/// with `viewport` stripped out so camera pan/zoom never dirties Git history.
///
/// Returns `(canonical_doc_json, extracted_viewport_json)`.
pub fn canonicalize_board_disk_json(
    doc_json: &str,
    title: &str,
    schema_version: i64,
) -> Result<(String, Option<String>), String> {
    let mut map = serde_json::Map::new();
    let mut viewport_json: Option<String> = None;

    if doc_json.trim().is_empty() {
        map.insert("v".to_string(), serde_json::json!(schema_version));
        map.insert("title".to_string(), serde_json::json!(title));
        map.insert(
            "elements".to_string(),
            serde_json::Value::Object(serde_json::Map::new()),
        );
    } else {
        let value: serde_json::Value =
            serde_json::from_str(doc_json).map_err(|err| format!("invalid board JSON: {}", err))?;
        let obj = value
            .as_object()
            .ok_or_else(|| "board JSON must be an object".to_string())?;

        if let Some(vp) = obj.get("viewport") {
            if vp.is_object() {
                viewport_json = Some(serde_json::to_string(vp).unwrap_or_default());
            }
        }

        let v = obj
            .get("v")
            .and_then(|val| val.as_i64())
            .unwrap_or(schema_version);
        let effective_title = if !title.trim().is_empty() {
            title.trim().to_string()
        } else {
            obj.get("title")
                .and_then(|val| val.as_str())
                .unwrap_or("Untitled")
                .to_string()
        };
        let elements = obj
            .get("elements")
            .cloned()
            .filter(|val| val.is_object())
            .unwrap_or_else(|| serde_json::Value::Object(serde_json::Map::new()));

        map.insert("v".to_string(), serde_json::json!(v));
        map.insert("title".to_string(), serde_json::json!(effective_title));
        map.insert("elements".to_string(), elements);
    }

    let mut pretty = serde_json::to_string_pretty(&serde_json::Value::Object(map))
        .map_err(|err| format!("failed to serialize board JSON: {}", err))?;
    pretty.push('\n');
    Ok((pretty, viewport_json))
}

/// Re-attaches the local-only `viewport` object onto a canonical board JSON string for the UI.
pub fn merge_board_disk_json_with_viewport(disk_json: &str, viewport_json: &str) -> String {
    if disk_json.trim().is_empty() {
        return String::new();
    }
    let Ok(mut value) = serde_json::from_str::<serde_json::Value>(disk_json) else {
        return disk_json.to_string();
    };
    let Some(obj) = value.as_object_mut() else {
        return disk_json.to_string();
    };
    if !viewport_json.trim().is_empty() {
        if let Ok(vp) = serde_json::from_str::<serde_json::Value>(viewport_json) {
            if vp.is_object() {
                obj.insert("viewport".to_string(), vp);
            }
        }
    }
    serde_json::to_string(&value).unwrap_or_else(|_| disk_json.to_string())
}

/// Extracts optional `title` and `v` fields from a `.kboard.json` file on disk.
pub fn parse_board_disk_metadata(
    raw_json: &str,
    fallback_title: &str,
) -> Result<(String, i64, String), String> {
    let value: serde_json::Value =
        serde_json::from_str(raw_json).map_err(|err| format!("invalid board JSON: {}", err))?;
    let obj = value
        .as_object()
        .ok_or_else(|| "board JSON must be an object".to_string())?;
    let schema_version = obj.get("v").and_then(|v| v.as_i64()).unwrap_or(1);
    let title = obj
        .get("title")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_title)
        .to_string();
    let (canonical, _) = canonicalize_board_disk_json(raw_json, &title, schema_version)?;
    Ok((title, schema_version, canonical))
}
