use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardSummary {
    pub title: String,
    pub schema_version: i64,
    pub cards: Vec<Value>,
    pub groups: Vec<Value>,
    pub object_refs: Vec<Value>,
    pub edges: Vec<Value>,
    pub stroke_count: usize,
    pub other_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum BoardMutationOp {
    AddCard {
        #[serde(default)]
        id: Option<String>,
        text: String,
        #[serde(default)]
        group_id: Option<String>,
        #[serde(default)]
        x: Option<f64>,
        #[serde(default)]
        y: Option<f64>,
        #[serde(default)]
        w: Option<f64>,
        #[serde(default)]
        h: Option<f64>,
        #[serde(default)]
        variant: Option<String>,
        #[serde(default)]
        color: Option<String>,
        #[serde(default)]
        label: Option<String>,
    },
    AddGroup {
        #[serde(default)]
        id: Option<String>,
        label: String,
        #[serde(default)]
        x: Option<f64>,
        #[serde(default)]
        y: Option<f64>,
        #[serde(default)]
        w: Option<f64>,
        #[serde(default)]
        h: Option<f64>,
        #[serde(default)]
        color: Option<String>,
    },
    AddRef {
        #[serde(default)]
        id: Option<String>,
        object_id: String,
        #[serde(default)]
        group_id: Option<String>,
        #[serde(default)]
        x: Option<f64>,
        #[serde(default)]
        y: Option<f64>,
        #[serde(default)]
        w: Option<f64>,
        #[serde(default)]
        h: Option<f64>,
        #[serde(default)]
        color: Option<String>,
    },
    Connect {
        #[serde(default)]
        id: Option<String>,
        from_id: String,
        #[serde(default)]
        from_side: Option<String>,
        to_id: String,
        #[serde(default)]
        to_side: Option<String>,
        #[serde(default)]
        label: Option<String>,
        #[serde(default)]
        color: Option<String>,
    },
    UpdateEl {
        id: String,
        #[serde(default)]
        text: Option<String>,
        #[serde(default)]
        label: Option<String>,
        #[serde(default)]
        x: Option<f64>,
        #[serde(default)]
        y: Option<f64>,
        #[serde(default)]
        w: Option<f64>,
        #[serde(default)]
        h: Option<f64>,
        #[serde(default)]
        color: Option<String>,
        #[serde(default)]
        variant: Option<String>,
    },
    RemoveEl {
        id: String,
    },
}

/// Returns a compact semantic summary of a board document, omitting raw freehand stroke `points`
/// arrays so AI agents don't waste thousands of tokens on coordinate streams.
pub fn inspect_board_summary(
    doc_json: &str,
    fallback_title: &str,
    fallback_version: i64,
) -> Result<BoardSummary, String> {
    let mut cards = Vec::new();
    let mut groups = Vec::new();
    let mut object_refs = Vec::new();
    let mut edges = Vec::new();
    let mut stroke_count = 0usize;
    let mut other_count = 0usize;

    if doc_json.trim().is_empty() {
        return Ok(BoardSummary {
            title: fallback_title.to_string(),
            schema_version: fallback_version,
            cards,
            groups,
            object_refs,
            edges,
            stroke_count,
            other_count,
        });
    }

    let val: Value =
        serde_json::from_str(doc_json).map_err(|err| format!("invalid board JSON: {}", err))?;
    let obj = val
        .as_object()
        .ok_or_else(|| "board JSON must be an object".to_string())?;

    let schema_version = obj
        .get("v")
        .and_then(|v| v.as_i64())
        .unwrap_or(fallback_version);
    let title = obj
        .get("title")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(fallback_title)
        .to_string();

    if let Some(elements) = obj.get("elements").and_then(|v| v.as_object()) {
        for (id, el) in elements {
            let Some(el_obj) = el.as_object() else {
                other_count += 1;
                continue;
            };
            let el_type = el_obj.get("type").and_then(|v| v.as_str()).unwrap_or("");
            let mut copy = el_obj.clone();
            copy.entry("id".to_string())
                .or_insert_with(|| Value::String(id.clone()));
            match el_type {
                "card" => cards.push(Value::Object(copy)),
                "group" => groups.push(Value::Object(copy)),
                "object" => object_refs.push(Value::Object(copy)),
                "edge" => edges.push(Value::Object(copy)),
                "stroke" => stroke_count += 1,
                _ => other_count += 1,
            }
        }
    }

    Ok(BoardSummary {
        title,
        schema_version,
        cards,
        groups,
        object_refs,
        edges,
        stroke_count,
        other_count,
    })
}
