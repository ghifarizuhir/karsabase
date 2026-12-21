import { invoke } from "@tauri-apps/api/core";
import type { BacklinkItem, CreateObjectInput, CreateObjectTypeInput, CreatePropertyDefInput, ImportMarkdownInput, ObjectDetail, ObjectSummary, ObjectType, ObjectWithProperties, PropertyDef, PropertyValue, SearchResult, SetPropertyValueInput, UpdateObjectInput } from "../domain/types";
import { isTauriRuntime } from "./client";

const loadMarkdown = () => import("../preview/markdown");
const loadObjects = () => import("../preview/objects");

export async function getObjectDetail(objectId: string): Promise<ObjectDetail> {
  if (isTauriRuntime()) {
    return await invoke<ObjectDetail>("get_object_detail_cmd", { objectId });
  }
  return await (await loadObjects()).previewGetObjectDetail(objectId);
}

export async function createObject(
  input: CreateObjectInput
): Promise<ObjectDetail> {
  if (isTauriRuntime()) {
    return await invoke<ObjectDetail>("create_object_cmd", { input });
  }
  return await (await loadObjects()).previewCreateObject(input);
}

export async function updateObject(
  input: UpdateObjectInput
): Promise<ObjectSummary> {
  if (isTauriRuntime()) {
    return await invoke<ObjectSummary>("update_object_cmd", { input });
  }
  return await (await loadObjects()).previewUpdateObject(input);
}

export async function archiveObject(
  objectId: string,
  archived: boolean
): Promise<ObjectSummary> {
  if (isTauriRuntime()) {
    return await invoke<ObjectSummary>("archive_object_cmd", {
      objectId,
      archived,
    });
  }
  return await (await loadObjects()).previewArchiveObject(objectId, archived);
}

export async function deleteObject(objectId: string): Promise<void> {
  if (isTauriRuntime()) {
    return await invoke<void>("delete_object_cmd", { objectId });
  }
  return await (await loadObjects()).previewDeleteObject(objectId);
}

export async function setPropertyValue(
  input: SetPropertyValueInput
): Promise<PropertyValue> {
  if (isTauriRuntime()) {
    return await invoke<PropertyValue>("set_property_value_cmd", { input });
  }
  return await (await loadObjects()).previewSetPropertyValue(input);
}

export async function createObjectType(
  input: CreateObjectTypeInput
): Promise<ObjectType> {
  if (isTauriRuntime()) {
    return await invoke<ObjectType>("create_object_type_cmd", { input });
  }
  return await (await loadObjects()).previewCreateObjectType(input);
}

export async function createPropertyDef(
  input: CreatePropertyDefInput
): Promise<PropertyDef> {
  if (isTauriRuntime()) {
    return await invoke<PropertyDef>("create_property_def_cmd", { input });
  }
  return await (await loadObjects()).previewCreatePropertyDef(input);
}

export async function getObjectBacklinks(
  objectId: string
): Promise<BacklinkItem[]> {
  if (isTauriRuntime()) {
    return await invoke<BacklinkItem[]>("get_object_backlinks_cmd", {
      objectId,
    });
  }
  return await (await loadObjects()).previewGetObjectBacklinks(objectId);
}

export async function searchObjects(
  spaceId: string,
  query: string,
  limit?: number
): Promise<SearchResult[]> {
  if (isTauriRuntime()) {
    return await invoke<SearchResult[]>("search_objects_cmd", {
      spaceId,
      query,
      limit,
    });
  }
  return await (await loadObjects()).previewSearchObjects(spaceId, query, limit);
}

export async function listObjectsWithProperties(
  spaceId: string,
  typeId?: string | null
): Promise<ObjectWithProperties[]> {
  if (isTauriRuntime()) {
    return await invoke<ObjectWithProperties[]>(
      "list_objects_with_properties_cmd",
      {
        spaceId,
        typeId: typeId ?? null,
      }
    );
  }
  return await (await loadObjects()).previewListObjectsWithProperties(spaceId, typeId);
}

export async function exportObjectMarkdown(objectId: string): Promise<string> {
  if (isTauriRuntime()) {
    return await invoke<string>("export_object_markdown_cmd", { objectId });
  }
  return await (await loadMarkdown()).previewExportObjectMarkdown(objectId);
}

export async function importMarkdownObject(
  input: ImportMarkdownInput
): Promise<ObjectDetail> {
  if (isTauriRuntime()) {
    return await invoke<ObjectDetail>("import_markdown_object_cmd", { input });
  }
  return await (await loadMarkdown()).previewImportMarkdownObject(input);
}
