use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use uuid::Uuid;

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
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        #[serde(default)]
        color: Option<String>,
    },
    AddRef {
        #[serde(default)]
        id: Option<String>,
        object_id: String,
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

fn next_z_index(elements: &Map<String, Value>) -> String {
    format!("a{}", elements.len())
}

fn gen_element_id(prefix: &str) -> String {
    let short = Uuid::new_v4().simple().to_string();
    format!("{}_{}", prefix, &short[..8])
}

/// Applies one or more semantic board mutation operations and returns `(canonical_doc_json, touched_ids)`.
/// Preserves `viewport` if present in `doc_json` so `save_board` keeps the caller's camera intact.
const AUTO_LAYOUT_START_X: f64 = 100.0;
const AUTO_LAYOUT_START_Y: f64 = 100.0;
const AUTO_LAYOUT_GAP: f64 = 40.0;
const AUTO_LAYOUT_COLS: usize = 3;

fn collect_bounding_rects(elements: &Map<String, Value>) -> Vec<(f64, f64, f64, f64)> {
    let mut rects = Vec::new();
    for val in elements.values() {
        let Some(obj) = val.as_object() else {
            continue;
        };
        let kind = obj.get("type").and_then(|v| v.as_str()).unwrap_or("");
        if !matches!(kind, "card" | "object" | "group") {
            continue;
        }
        let Some(x) = obj.get("x").and_then(|v| v.as_f64()) else {
            continue;
        };
        let Some(y) = obj.get("y").and_then(|v| v.as_f64()) else {
            continue;
        };
        let w = obj.get("w").and_then(|v| v.as_f64()).unwrap_or(240.0);
        let h = obj.get("h").and_then(|v| v.as_f64()).unwrap_or(110.0);
        rects.push((x, y, w, h));
    }
    rects
}

fn rects_overlap(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    let (ax, ay, aw, ah) = a;
    let (bx, by, bw, bh) = b;
    ax < bx + bw && ax + aw > bx && ay < by + bh && ay + ah > by
}

/// Computes a non-overlapping `(x, y)` position when an agent omits one or both coordinates
/// on `add_card` or `add_ref`, placing elements on a compact 3-column grid.
fn resolve_auto_position(
    elements: &Map<String, Value>,
    x: Option<f64>,
    y: Option<f64>,
    w: f64,
    h: f64,
) -> (f64, f64) {
    if let (Some(cx), Some(cy)) = (x, y) {
        return (cx, cy);
    }
    let rects = collect_bounding_rects(elements);
    let step_x = w + AUTO_LAYOUT_GAP;
    let step_y = h + AUTO_LAYOUT_GAP;

    if let Some(fixed_x) = x {
        for row in 0..500usize {
            let cy = AUTO_LAYOUT_START_Y + (row as f64) * step_y;
            if !rects.iter().any(|&r| rects_overlap((fixed_x, cy, w, h), r)) {
                return (fixed_x, cy);
            }
        }
        let max_bottom = rects
            .iter()
            .map(|(_, ry, _, rh)| ry + rh)
            .fold(AUTO_LAYOUT_START_Y, f64::max);
        return (fixed_x, max_bottom + AUTO_LAYOUT_GAP);
    }

    if let Some(fixed_y) = y {
        for col in 0..500usize {
            let cx = AUTO_LAYOUT_START_X + (col as f64) * step_x;
            if !rects.iter().any(|&r| rects_overlap((cx, fixed_y, w, h), r)) {
                return (cx, fixed_y);
            }
        }
        let max_right = rects
            .iter()
            .map(|(rx, _, rw, _)| rx + rw)
            .fold(AUTO_LAYOUT_START_X, f64::max);
        return (max_right + AUTO_LAYOUT_GAP, fixed_y);
    }

    for slot in 0..1500usize {
        let col = slot % AUTO_LAYOUT_COLS;
        let row = slot / AUTO_LAYOUT_COLS;
        let cx = AUTO_LAYOUT_START_X + (col as f64) * step_x;
        let cy = AUTO_LAYOUT_START_Y + (row as f64) * step_y;
        if !rects.iter().any(|&r| rects_overlap((cx, cy, w, h), r)) {
            return (cx, cy);
        }
    }

    let max_bottom = rects
        .iter()
        .map(|(_, ry, _, rh)| ry + rh)
        .fold(AUTO_LAYOUT_START_Y, f64::max);
    (AUTO_LAYOUT_START_X, max_bottom + AUTO_LAYOUT_GAP)
}

pub fn apply_board_ops(
    doc_json: &str,
    title: &str,
    schema_version: i64,
    ops: &[BoardMutationOp],
) -> Result<(String, Vec<String>), String> {
    let mut root: Map<String, Value> = if doc_json.trim().is_empty() {
        let mut m = Map::new();
        m.insert("v".to_string(), json!(schema_version));
        m.insert("title".to_string(), json!(title));
        m.insert("elements".to_string(), Value::Object(Map::new()));
        m
    } else {
        let val: Value =
            serde_json::from_str(doc_json).map_err(|err| format!("invalid board JSON: {}", err))?;
        val.as_object()
            .cloned()
            .ok_or_else(|| "board JSON must be an object".to_string())?
    };

    if !root.contains_key("v") {
        root.insert("v".to_string(), json!(schema_version));
    }
    if !title.trim().is_empty() {
        root.insert("title".to_string(), json!(title.trim()));
    }
    if !root.get("elements").is_some_and(|v| v.is_object()) {
        root.insert("elements".to_string(), Value::Object(Map::new()));
    }

    let elements = root
        .get_mut("elements")
        .and_then(|v| v.as_object_mut())
        .ok_or_else(|| "elements map missing".to_string())?;

    let mut touched_ids = Vec::with_capacity(ops.len());

    for op in ops {
        match op {
            BoardMutationOp::AddCard {
                id,
                text,
                x,
                y,
                w,
                h,
                variant,
                color,
                label,
            } => {
                let el_id = id.clone().unwrap_or_else(|| gen_element_id("card"));
                let z = next_z_index(elements);
                let cw = w.unwrap_or(240.0);
                let ch = h.unwrap_or(110.0);
                let (cx, cy) = resolve_auto_position(elements, *x, *y, cw, ch);
                let mut el = Map::new();
                el.insert("id".to_string(), json!(el_id));
                el.insert("type".to_string(), json!("card"));
                el.insert("z".to_string(), json!(z));
                el.insert("x".to_string(), json!(cx));
                el.insert("y".to_string(), json!(cy));
                el.insert("w".to_string(), json!(cw));
                el.insert("h".to_string(), json!(ch));
                el.insert("text".to_string(), json!(text));
                if let Some(v) = variant {
                    el.insert("variant".to_string(), json!(v));
                }
                if let Some(c) = color {
                    el.insert("color".to_string(), json!(c));
                }
                if let Some(l) = label {
                    el.insert("label".to_string(), json!(l));
                }
                elements.insert(el_id.clone(), Value::Object(el));
                touched_ids.push(el_id);
            }
            BoardMutationOp::AddGroup {
                id,
                label,
                x,
                y,
                w,
                h,
                color,
            } => {
                let el_id = id.clone().unwrap_or_else(|| gen_element_id("grp"));
                let z = next_z_index(elements);
                let mut el = Map::new();
                el.insert("id".to_string(), json!(el_id));
                el.insert("type".to_string(), json!("group"));
                el.insert("z".to_string(), json!(z));
                el.insert("x".to_string(), json!(x));
                el.insert("y".to_string(), json!(y));
                el.insert("w".to_string(), json!(w));
                el.insert("h".to_string(), json!(h));
                el.insert("label".to_string(), json!(label));
                if let Some(c) = color {
                    el.insert("color".to_string(), json!(c));
                }
                elements.insert(el_id.clone(), Value::Object(el));
                touched_ids.push(el_id);
            }
            BoardMutationOp::AddRef {
                id,
                object_id,
                x,
                y,
                w,
                h,
                color,
            } => {
                let el_id = id.clone().unwrap_or_else(|| gen_element_id("ref"));
                let z = next_z_index(elements);
                let rw = w.unwrap_or(280.0);
                let rh = h.unwrap_or(180.0);
                let (rx, ry) = resolve_auto_position(elements, *x, *y, rw, rh);
                let mut el = Map::new();
                el.insert("id".to_string(), json!(el_id));
                el.insert("type".to_string(), json!("object"));
                el.insert("z".to_string(), json!(z));
                el.insert("x".to_string(), json!(rx));
                el.insert("y".to_string(), json!(ry));
                el.insert("w".to_string(), json!(rw));
                el.insert("h".to_string(), json!(rh));
                el.insert("objectId".to_string(), json!(object_id));
                if let Some(c) = color {
                    el.insert("color".to_string(), json!(c));
                }
                elements.insert(el_id.clone(), Value::Object(el));
                touched_ids.push(el_id);
            }
            BoardMutationOp::Connect {
                id,
                from_id,
                from_side,
                to_id,
                to_side,
                label,
                color,
            } => {
                if !elements.contains_key(from_id) {
                    return Err(format!("source element '{}' not found on board", from_id));
                }
                if !elements.contains_key(to_id) {
                    return Err(format!("target element '{}' not found on board", to_id));
                }
                let el_id = id.clone().unwrap_or_else(|| gen_element_id("edge"));
                let z = next_z_index(elements);
                let mut el = Map::new();
                el.insert("id".to_string(), json!(el_id));
                el.insert("type".to_string(), json!("edge"));
                el.insert("z".to_string(), json!(z));
                el.insert(
                    "from".to_string(),
                    json!({ "id": from_id, "side": from_side.as_deref().unwrap_or("right") }),
                );
                el.insert(
                    "to".to_string(),
                    json!({ "id": to_id, "side": to_side.as_deref().unwrap_or("left") }),
                );
                if let Some(l) = label {
                    el.insert("label".to_string(), json!(l));
                }
                if let Some(c) = color {
                    el.insert("color".to_string(), json!(c));
                }
                elements.insert(el_id.clone(), Value::Object(el));
                touched_ids.push(el_id);
            }
            BoardMutationOp::UpdateEl {
                id,
                text,
                label,
                x,
                y,
                w,
                h,
                color,
                variant,
            } => {
                let target = elements
                    .get_mut(id)
                    .and_then(|v| v.as_object_mut())
                    .ok_or_else(|| format!("element '{}' not found on board", id))?;
                if let Some(v) = text {
                    target.insert("text".to_string(), json!(v));
                }
                if let Some(v) = label {
                    target.insert("label".to_string(), json!(v));
                }
                if let Some(v) = x {
                    target.insert("x".to_string(), json!(v));
                }
                if let Some(v) = y {
                    target.insert("y".to_string(), json!(v));
                }
                if let Some(v) = w {
                    target.insert("w".to_string(), json!(v));
                }
                if let Some(v) = h {
                    target.insert("h".to_string(), json!(v));
                }
                if let Some(v) = color {
                    target.insert("color".to_string(), json!(v));
                }
                if let Some(v) = variant {
                    target.insert("variant".to_string(), json!(v));
                }
                touched_ids.push(id.clone());
            }
            BoardMutationOp::RemoveEl { id } => {
                if elements.remove(id).is_none() {
                    return Err(format!("element '{}' not found on board", id));
                }
                // Also drop any edges attached to the removed element.
                elements.retain(|_, val| {
                    let Some(obj) = val.as_object() else {
                        return true;
                    };
                    if obj.get("type").and_then(|v| v.as_str()) != Some("edge") {
                        return true;
                    }
                    let from_match = obj
                        .get("from")
                        .and_then(|f| f.get("id"))
                        .and_then(|v| v.as_str())
                        == Some(id.as_str());
                    let to_match = obj
                        .get("to")
                        .and_then(|t| t.get("id"))
                        .and_then(|v| v.as_str())
                        == Some(id.as_str());
                    !from_match && !to_match
                });
                touched_ids.push(id.clone());
            }
        }
    }

    let out = serde_json::to_string(&Value::Object(root))
        .map_err(|err| format!("failed to serialize board JSON: {}", err))?;
    Ok((out, touched_ids))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_ops_add_connect_update_remove_and_summarize_strokes() {
        let initial = r#"{"v":1,"title":"Arch","viewport":{"x":10,"y":20,"zoom":1.2},"elements":{"s1":{"id":"s1","type":"stroke","z":"a0","x":0,"y":0,"w":10,"h":10,"points":[1,2,0.5,3,4,0.5],"size":2,"sim":true}}}"#;
        let ops = vec![
            BoardMutationOp::AddCard {
                id: Some("c1".to_string()),
                text: "API".to_string(),
                x: Some(0.0),
                y: Some(0.0),
                w: None,
                h: None,
                variant: Some("sticky".to_string()),
                color: Some("yellow".to_string()),
                label: None,
            },
            BoardMutationOp::AddCard {
                id: Some("c2".to_string()),
                text: "DB".to_string(),
                x: Some(300.0),
                y: Some(0.0),
                w: None,
                h: None,
                variant: None,
                color: Some("blue".to_string()),
                label: None,
            },
            BoardMutationOp::Connect {
                id: Some("e1".to_string()),
                from_id: "c1".to_string(),
                from_side: None,
                to_id: "c2".to_string(),
                to_side: None,
                label: Some("queries".to_string()),
                color: None,
            },
        ];

        let (updated, ids) = apply_board_ops(initial, "Arch", 1, &ops).expect("apply ops");
        assert_eq!(ids, vec!["c1", "c2", "e1"]);

        let summary = inspect_board_summary(&updated, "Arch", 1).expect("inspect");
        assert_eq!(summary.cards.len(), 2);
        assert_eq!(summary.edges.len(), 1);
        assert_eq!(summary.stroke_count, 1);

        let (after_rm, _) = apply_board_ops(
            &updated,
            "Arch",
            1,
            &[BoardMutationOp::RemoveEl {
                id: "c1".to_string(),
            }],
        )
        .expect("remove c1");
        let summary2 = inspect_board_summary(&after_rm, "Arch", 1).expect("inspect after rm");
        assert_eq!(summary2.cards.len(), 1);
        assert_eq!(summary2.edges.len(), 0);
    }

    #[test]
    fn board_ops_auto_layout_avoids_overlaps_on_omitted_coords() {
        let ops = vec![
            BoardMutationOp::AddCard {
                id: Some("a1".to_string()),
                text: "One".to_string(),
                x: None,
                y: None,
                w: None,
                h: None,
                variant: None,
                color: None,
                label: None,
            },
            BoardMutationOp::AddCard {
                id: Some("a2".to_string()),
                text: "Two".to_string(),
                x: None,
                y: None,
                w: None,
                h: None,
                variant: None,
                color: None,
                label: None,
            },
            BoardMutationOp::AddCard {
                id: Some("a3".to_string()),
                text: "Three".to_string(),
                x: None,
                y: None,
                w: None,
                h: None,
                variant: None,
                color: None,
                label: None,
            },
            BoardMutationOp::AddCard {
                id: Some("a4".to_string()),
                text: "Four".to_string(),
                x: None,
                y: None,
                w: None,
                h: None,
                variant: None,
                color: None,
                label: None,
            },
            BoardMutationOp::AddRef {
                id: Some("r1".to_string()),
                object_id: "00000000-0000-4000-8000-000000000001".to_string(),
                x: None,
                y: None,
                w: None,
                h: None,
                color: None,
            },
        ];

        let (doc, _) = apply_board_ops("", "Auto", 1, &ops).expect("apply auto ops");
        let summary = inspect_board_summary(&doc, "Auto", 1).expect("inspect");
        let mut rects = Vec::new();
        for item in summary.cards.iter().chain(summary.object_refs.iter()) {
            rects.push((
                item["x"].as_f64().unwrap(),
                item["y"].as_f64().unwrap(),
                item["w"].as_f64().unwrap(),
                item["h"].as_f64().unwrap(),
            ));
        }
        assert_eq!(rects.len(), 5);
        for i in 0..rects.len() {
            for j in (i + 1)..rects.len() {
                assert!(
                    !rects_overlap(rects[i], rects[j]),
                    "rects {:?} and {:?} overlap",
                    rects[i],
                    rects[j]
                );
            }
        }
        // Fourth card wraps onto row 2.
        assert_eq!(rects[0].0, rects[3].0);
        assert!(rects[3].1 > rects[0].1);
    }
}
