import type { BacklinkItem, CreateObjectInput, CreateObjectTypeInput, CreatePropertyDefInput, ObjectDetail, ObjectSummary, ObjectType, ObjectWithProperties, PropertyDef, PropertyValue, SearchResult, SetPropertyValueInput, UpdateObjectInput } from "../domain/types";
import { collectAncestorFolderPaths, normalizeFolderPath } from "../domain/folders";
import { parseBlockPlainText, parseBlockSpans } from "../domain/markdown";
import { parseJsonStringArray } from "../domain/viewFilters";
import { makeId, previewState, slugify } from "./state";

export async function previewGetObjectDetail(objectId: string): Promise<ObjectDetail> {
  const detail = previewState.details.get(objectId);
  if (!detail) {
    throw new Error(`Object not found: ${objectId}`);
  }
  return {
    object: { ...detail.object },
    property_values: detail.property_values.map((pv) => ({ ...pv })),
    blocks: detail.blocks.map((b) => ({ ...b })),
    file_mtime_ms: detail.file_mtime_ms,
    file_hash: detail.file_hash,
    has_frontmatter: detail.has_frontmatter,
  };
}

export async function previewCreateObject(
  input: CreateObjectInput
): Promise<ObjectDetail> {
  const now = Math.floor(Date.now() / 1000);
  const typeObj = previewState.snapshot.object_types.find(
    (t) => t.id === input.type_id
  );
  const folderPath = normalizeFolderPath(input.folder_path ?? "");
  const obj: ObjectSummary = {
    id: makeId("obj"),
    space_id: input.space_id,
    type_id: input.type_id,
    title: input.title ?? "",
    icon: input.icon ?? typeObj?.icon ?? "file",
    folder_path: folderPath,
    file_rel_path: null,
    is_archived: false,
    created_at: now,
    updated_at: now,
  };
  if (folderPath) {
    let set = previewState.foldersBySpace.get(input.space_id);
    if (!set) {
      set = new Set<string>();
      previewState.foldersBySpace.set(input.space_id, set);
    }
    for (const anc of collectAncestorFolderPaths(folderPath)) {
      set.add(anc);
    }
  }
  previewState.snapshot.objects = [obj, ...previewState.snapshot.objects];
  const detail: ObjectDetail = {
    object: { ...obj },
    property_values: [],
    file_mtime_ms: null,
    file_hash: null,
    has_frontmatter: false,
    blocks: [
      {
        id: makeId("blk"),
        object_id: obj.id,
        parent_block_id: null,
        position: 0,
        block_type: "paragraph",
        content_json: "[]",
        props_json: "{}",
      },
    ],
  };
  previewState.details.set(obj.id, detail);
  return previewGetObjectDetail(obj.id);
}

export async function previewUpdateObject(
  input: UpdateObjectInput
): Promise<ObjectSummary> {
  const now = Math.floor(Date.now() / 1000);
  const detail = previewState.details.get(input.id);
  if (!detail) throw new Error(`Object not found: ${input.id}`);

  if (input.title !== undefined) detail.object.title = input.title;
  if (input.icon !== undefined) detail.object.icon = input.icon;
  if (input.type_id !== undefined) detail.object.type_id = input.type_id;
  if (input.folder_path !== undefined) {
    const nextFolder = normalizeFolderPath(input.folder_path);
    detail.object.folder_path = nextFolder;
    if (nextFolder) {
      let set = previewState.foldersBySpace.get(detail.object.space_id);
      if (!set) {
        set = new Set<string>();
        previewState.foldersBySpace.set(detail.object.space_id, set);
      }
      for (const anc of collectAncestorFolderPaths(nextFolder)) {
        set.add(anc);
      }
    }
  }
  detail.object.updated_at = now;

  previewState.snapshot.objects = previewState.snapshot.objects.map((o) =>
    o.id === input.id ? { ...detail.object } : o
  );
  return { ...detail.object };
}

export async function previewArchiveObject(
  objectId: string,
  archived: boolean
): Promise<ObjectSummary> {
  const detail = previewState.details.get(objectId);
  if (!detail) throw new Error(`Object not found: ${objectId}`);
  detail.object.is_archived = archived;
  detail.object.updated_at = Math.floor(Date.now() / 1000);
  previewState.snapshot.objects = previewState.snapshot.objects.map((o) =>
    o.id === objectId ? { ...detail.object } : o
  );
  return { ...detail.object };
}

export async function previewDeleteObject(objectId: string): Promise<void> {
  previewState.details.delete(objectId);
  previewState.snapshot.objects = previewState.snapshot.objects.filter(
    (o) => o.id !== objectId
  );
}

export async function previewSetPropertyValue(
  input: SetPropertyValueInput
): Promise<PropertyValue> {
  const detail = previewState.details.get(input.object_id);
  if (!detail) throw new Error(`Object not found: ${input.object_id}`);
  const pv: PropertyValue = {
    object_id: input.object_id,
    property_id: input.property_id,
    value_json: input.value_json,
  };
  const idx = detail.property_values.findIndex(
    (p) => p.property_id === input.property_id
  );
  if (idx >= 0) {
    detail.property_values[idx] = pv;
  } else {
    detail.property_values.push(pv);
  }
  return { ...pv };
}

export async function previewCreateObjectType(
  input: CreateObjectTypeInput
): Promise<ObjectType> {
  const created: ObjectType = {
    id: makeId("type"),
    space_id: input.space_id,
    key: slugify(input.key || input.name),
    name: input.name.trim(),
    icon: input.icon?.trim() || "file",
    default_properties_json: input.default_properties_json ?? "[]",
    layout: input.layout?.trim() || "document",
  };
  previewState.snapshot.object_types = [
    ...previewState.snapshot.object_types,
    created,
  ];
  return { ...created };
}

export async function previewCreatePropertyDef(
  input: CreatePropertyDefInput
): Promise<PropertyDef> {
  const created: PropertyDef = {
    id: makeId("prop"),
    space_id: input.space_id,
    key: slugify(input.key || input.name),
    name: input.name.trim(),
    data_type: input.data_type,
    options_json: input.options_json ?? "[]",
  };
  previewState.snapshot.property_defs = [
    ...previewState.snapshot.property_defs,
    created,
  ];
  if (input.attach_to_type_id) {
    previewState.snapshot.object_types = previewState.snapshot.object_types.map(
      (t) => {
        if (t.id !== input.attach_to_type_id) return t;
        const ids = parseJsonStringArray(t.default_properties_json);
        if (!ids.includes(created.id)) {
          ids.push(created.id);
        }
        return { ...t, default_properties_json: JSON.stringify(ids) };
      }
    );
  }
  return { ...created };
}

export async function previewGetObjectBacklinks(
  objectId: string
): Promise<BacklinkItem[]> {
  const results: BacklinkItem[] = [];
  for (const [srcId, detail] of previewState.details.entries()) {
    if (srcId === objectId || detail.object.is_archived) continue;
    for (const block of detail.blocks) {
      const spans = parseBlockSpans(block.content_json);
      const hasMention = spans.some(
        (s) => "type" in s && s.type === "mention" && s.object_id === objectId
      );
      if (hasMention) {
        const raw = parseBlockPlainText(block.content_json).trim();
        const snippet =
          raw.length > 140 ? `${raw.slice(0, 140).trimEnd()}…` : raw;
        results.push({
          source_object_id: srcId,
          source_title: detail.object.title,
          source_type_id: detail.object.type_id,
          source_block_id: block.id,
          snippet,
        });
      }
    }
  }
  return results;
}

export async function previewSearchObjects(
  spaceId: string,
  query: string,
  limit?: number
): Promise<SearchResult[]> {
  const safeLimit = Math.min(Math.max(limit ?? 20, 1), 50);
  const q = query.trim().toLowerCase();
  const active = previewState.snapshot.objects.filter(
    (o) => o.space_id === spaceId && !o.is_archived
  );

  if (!q) {
    return active.slice(0, safeLimit).map((o) => ({
      object_id: o.id,
      title: o.title,
      type_id: o.type_id,
      icon: o.icon,
      snippet: "",
      updated_at: o.updated_at,
    }));
  }

  const hits: SearchResult[] = [];
  for (const obj of active) {
    const detail = previewState.details.get(obj.id);
    const body = (detail?.blocks ?? [])
      .map((b) => parseBlockPlainText(b.content_json))
      .join(" ");
    const inTitle = obj.title.toLowerCase().includes(q);
    const bodyIdx = body.toLowerCase().indexOf(q);
    if (inTitle || bodyIdx >= 0) {
      let snippet = "";
      if (bodyIdx >= 0) {
        const start = Math.max(0, bodyIdx - 32);
        const end = Math.min(body.length, bodyIdx + q.length + 48);
        const before = body.slice(start, bodyIdx);
        const matched = body.slice(bodyIdx, bodyIdx + q.length);
        const after = body.slice(bodyIdx + q.length, end);
        snippet = `${start > 0 ? "…" : ""}${before}[${matched}]${after}${end < body.length ? "…" : ""}`;
      }
      hits.push({
        object_id: obj.id,
        title: obj.title,
        type_id: obj.type_id,
        icon: obj.icon,
        snippet,
        updated_at: obj.updated_at,
      });
    }
  }
  return hits.slice(0, safeLimit);
}

export async function previewListObjectsWithProperties(
  spaceId: string,
  typeId?: string | null
): Promise<ObjectWithProperties[]> {
  return previewState.snapshot.objects
    .filter(
      (o) =>
        o.space_id === spaceId &&
        !o.is_archived &&
        (!typeId || o.type_id === typeId)
    )
    .map((o) => {
      const detail = previewState.details.get(o.id);
      return {
        object: { ...o },
        property_values: (detail?.property_values ?? []).map((pv) => ({ ...pv })),
      };
    });
}
