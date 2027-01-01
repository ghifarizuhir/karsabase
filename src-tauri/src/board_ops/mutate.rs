use super::inspect::BoardMutationOp;
use serde_json::json;
use serde_json::Map;
use serde_json::Value;
use uuid::Uuid;

pub const GROUP_DEFAULT_W: f64 = 340.0;
pub const GROUP_DEFAULT_H: f64 = 240.0;
pub const GROUP_GAP_X: f64 = 64.0;
pub const GROUP_PAD_X: f64 = 24.0;
pub const GROUP_PAD_BOTTOM: f64 = 24.0;
pub const GROUP_HEADER_Y: f64 = 52.0;
pub const GROUP_CHILD_GAP_Y: f64 = 18.0;

pub fn next_z_index(elements: &Map<String, Value>) -> String {
    format!("b{:04}", elements.len())
}

pub fn next_group_z_index(elements: &Map<String, Value>) -> String {
    format!("a{:04}", elements.len())
}

fn resolve_auto_group_position(
    elements: &Map<String, Value>,
    x: Option<f64>,
    y: Option<f64>,
) -> (f64, f64) {
    if let (Some(gx), Some(gy)) = (x, y) {
        return (gx, gy);
    }
    let mut max_right = AUTO_LAYOUT_START_X - GROUP_GAP_X;
    let mut found_group = false;
    for val in elements.values() {
        let Some(obj) = val.as_object() else {
            continue;
        };
        if obj.get("type").and_then(|v| v.as_str()) != Some("group") {
            continue;
        }
        let gx = obj.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let gw = obj
            .get("w")
            .and_then(|v| v.as_f64())
            .unwrap_or(GROUP_DEFAULT_W);
        max_right = max_right.max(gx + gw);
        found_group = true;
    }
    let gx = x.unwrap_or(if found_group {
        max_right + GROUP_GAP_X
    } else {
        AUTO_LAYOUT_START_X
    });
    let gy = y.unwrap_or(AUTO_LAYOUT_START_Y);
    (gx, gy)
}

/// Computes position for a card/ref placed inside `group_id` (vertical stack with interior
/// padding) and returns `(child_x, child_y)` along with required group size `(new_w, new_h)`.
fn place_in_group_and_grow(
    elements: &mut Map<String, Value>,
    group_id: &str,
    child_w: f64,
    child_h: f64,
) -> Result<(f64, f64), String> {
    let (gx, gy, gw, gh) = {
        let grp = elements
            .get(group_id)
            .and_then(|v| v.as_object())
            .ok_or_else(|| format!("group '{}' not found on board", group_id))?;
        if grp.get("type").and_then(|v| v.as_str()) != Some("group") {
            return Err(format!("element '{}' is not a group", group_id));
        }
        (
            grp.get("x")
                .and_then(|v| v.as_f64())
                .unwrap_or(AUTO_LAYOUT_START_X),
            grp.get("y")
                .and_then(|v| v.as_f64())
                .unwrap_or(AUTO_LAYOUT_START_Y),
            grp.get("w")
                .and_then(|v| v.as_f64())
                .unwrap_or(GROUP_DEFAULT_W),
            grp.get("h")
                .and_then(|v| v.as_f64())
                .unwrap_or(GROUP_DEFAULT_H),
        )
    };

    let mut max_child_bottom = gy + GROUP_HEADER_Y - GROUP_CHILD_GAP_Y;
    for val in elements.values() {
        let Some(obj) = val.as_object() else {
            continue;
        };
        let kind = obj.get("type").and_then(|v| v.as_str()).unwrap_or("");
        if !matches!(kind, "card" | "object") {
            continue;
        }
        let ex = obj.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let ey = obj.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let eh = obj.get("h").and_then(|v| v.as_f64()).unwrap_or(110.0);
        let explicit_group = obj.get("groupId").and_then(|v| v.as_str()) == Some(group_id);
        let geometrically_inside = ex >= gx && ex <= gx + gw && ey >= gy && ey <= gy + gh;
        if explicit_group || geometrically_inside {
            max_child_bottom = max_child_bottom.max(ey + eh);
        }
    }

    let cx = gx + GROUP_PAD_X;
    let cy = max_child_bottom + GROUP_CHILD_GAP_Y;
    let needed_w = gw.max(child_w + GROUP_PAD_X * 2.0);
    let needed_h = gh.max((cy + child_h + GROUP_PAD_BOTTOM) - gy);

    if let Some(grp_mut) = elements.get_mut(group_id).and_then(|v| v.as_object_mut()) {
        grp_mut.insert("w".to_string(), json!(needed_w));
        grp_mut.insert("h".to_string(), json!(needed_h));
    }
    Ok((cx, cy))
}

pub fn gen_element_id(prefix: &str) -> String {
    let short = Uuid::new_v4().simple().to_string();
    format!("{}_{}", prefix, &short[..8])
}

/// Applies one or more semantic board mutation operations and returns `(canonical_doc_json, touched_ids)`.
/// Preserves `viewport` if present in `doc_json` so `save_board` keeps the caller's camera intact.
pub const AUTO_LAYOUT_START_X: f64 = 100.0;

pub const AUTO_LAYOUT_START_Y: f64 = 100.0;

pub const AUTO_LAYOUT_GAP: f64 = 40.0;

pub const AUTO_LAYOUT_COLS: usize = 3;

pub fn collect_bounding_rects(elements: &Map<String, Value>) -> Vec<(f64, f64, f64, f64)> {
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

pub fn rects_overlap(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    let (ax, ay, aw, ah) = a;
    let (bx, by, bw, bh) = b;
    ax < bx + bw && ax + aw > bx && ay < by + bh && ay + ah > by
}

/// Computes a non-overlapping `(x, y)` position when an agent omits one or both coordinates
/// on `add_card` or `add_ref`, placing elements on a compact 3-column grid.
pub fn resolve_auto_position(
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
                group_id,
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
                let cw = w.unwrap_or(280.0);
                let ch = h.unwrap_or(110.0);
                let (cx, cy) = match (group_id.as_deref(), *x, *y) {
                    (Some(gid), None, None) => place_in_group_and_grow(elements, gid, cw, ch)?,
                    _ => resolve_auto_position(elements, *x, *y, cw, ch),
                };
                let mut el = Map::new();
                el.insert("id".to_string(), json!(el_id));
                el.insert("type".to_string(), json!("card"));
                el.insert("z".to_string(), json!(z));
                el.insert("x".to_string(), json!(cx));
                el.insert("y".to_string(), json!(cy));
                el.insert("w".to_string(), json!(cw));
                el.insert("h".to_string(), json!(ch));
                el.insert("text".to_string(), json!(text));
                if let Some(gid) = group_id {
                    el.insert("groupId".to_string(), json!(gid));
                }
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
                let z = next_group_z_index(elements);
                let (gx, gy) = resolve_auto_group_position(elements, *x, *y);
                let gw = w.unwrap_or(GROUP_DEFAULT_W);
                let gh = h.unwrap_or(GROUP_DEFAULT_H);
                let mut el = Map::new();
                el.insert("id".to_string(), json!(el_id));
                el.insert("type".to_string(), json!("group"));
                el.insert("z".to_string(), json!(z));
                el.insert("x".to_string(), json!(gx));
                el.insert("y".to_string(), json!(gy));
                el.insert("w".to_string(), json!(gw));
                el.insert("h".to_string(), json!(gh));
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
                group_id,
                x,
                y,
                w,
                h,
                color,
            } => {
                let el_id = id.clone().unwrap_or_else(|| gen_element_id("ref"));
                let z = next_z_index(elements);
                let rw = w.unwrap_or(280.0);
                let rh = h.unwrap_or(140.0);
                let (rx, ry) = match (group_id.as_deref(), *x, *y) {
                    (Some(gid), None, None) => place_in_group_and_grow(elements, gid, rw, rh)?,
                    _ => resolve_auto_position(elements, *x, *y, rw, rh),
                };
                let mut el = Map::new();
                el.insert("id".to_string(), json!(el_id));
                el.insert("type".to_string(), json!("object"));
                el.insert("z".to_string(), json!(z));
                el.insert("x".to_string(), json!(rx));
                el.insert("y".to_string(), json!(ry));
                el.insert("w".to_string(), json!(rw));
                el.insert("h".to_string(), json!(rh));
                el.insert("objectId".to_string(), json!(object_id));
                if let Some(gid) = group_id {
                    el.insert("groupId".to_string(), json!(gid));
                }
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
