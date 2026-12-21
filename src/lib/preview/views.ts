import type { CreateViewInput, UpdateViewInput, ViewDef } from "../domain/types";
import { makeId, previewState } from "./state";

export async function previewListViews(
  spaceId: string,
  sourceTypeId?: string | null
): Promise<ViewDef[]> {
  return previewState.views
    .filter(
      (v) =>
        v.space_id === spaceId &&
        (!sourceTypeId || v.source_type_id === sourceTypeId)
    )
    .map((v) => ({ ...v }));
}

export async function previewCreateView(input: CreateViewInput): Promise<ViewDef> {
  const created: ViewDef = {
    id: makeId("view"),
    space_id: input.space_id,
    source_type_id: input.source_type_id ?? null,
    name: input.name.trim(),
    view_type: input.view_type,
    filters_json: input.filters_json ?? "[]",
    sorts_json: input.sorts_json ?? "[]",
    group_by_property_id: input.group_by_property_id ?? null,
    visible_properties_json: input.visible_properties_json ?? "[]",
  };
  previewState.views = [...previewState.views, created];
  return { ...created };
}

export async function previewUpdateView(input: UpdateViewInput): Promise<ViewDef> {
  const idx = previewState.views.findIndex((v) => v.id === input.id);
  if (idx < 0) throw new Error(`View not found: ${input.id}`);
  const existing = previewState.views[idx];
  const updated: ViewDef = {
    ...existing,
    name: input.name !== undefined ? input.name.trim() : existing.name,
    view_type: input.view_type ?? existing.view_type,
    filters_json: input.filters_json ?? existing.filters_json,
    sorts_json: input.sorts_json ?? existing.sorts_json,
    group_by_property_id:
      input.group_by_property_id !== undefined
        ? input.group_by_property_id
        : existing.group_by_property_id,
    visible_properties_json:
      input.visible_properties_json ?? existing.visible_properties_json,
  };
  previewState.views[idx] = updated;
  return { ...updated };
}

export async function previewDeleteView(viewId: string): Promise<void> {
  previewState.views = previewState.views.filter((v) => v.id !== viewId);
}
