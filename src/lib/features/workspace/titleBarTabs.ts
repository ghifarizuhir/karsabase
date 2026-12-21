import { typeColorForKey } from "$lib/domain/catalog";
import type { WorkspaceTab } from "$lib/domain/navigation";
import type { WorkspaceSnapshot } from "$lib/domain/types";
import { iconNameForTypeKey } from "$lib/shared/Icon.svelte";
import type { TitleBarTab } from "$lib/shared/TitleBar.svelte";

export interface TitleBarTabsSource {
  snapshot: WorkspaceSnapshot | null;
  openTabs: WorkspaceTab[];
  selectedObjectId: string | null;
  titleDraft: string;
}

export function buildTitleBarTabs(source: TitleBarTabsSource): TitleBarTab[] {
  const types = source.snapshot?.object_types ?? [];
  const objs = source.snapshot?.objects ?? [];
  return source.openTabs.map((tab) => {
    if (tab.kind === "collection") {
      const type = tab.typeId ? types.find((t) => t.id === tab.typeId) ?? null : null;
      return {
        id: tab.id,
        title: type ? `${type.name}s` : "All Objects",
        emoji: null,
        iconName: iconNameForTypeKey(type?.key),
        iconColor: typeColorForKey(type?.key),
      };
    }
    const obj = objs.find((o) => o.id === tab.objectId);
    const type = obj ? types.find((t) => t.id === obj.type_id) ?? null : null;
    const liveTitle =
      tab.objectId === source.selectedObjectId
        ? source.titleDraft || obj?.title || "Untitled"
        : obj?.title || "Untitled";
    return {
      id: tab.id,
      title: liveTitle,
      emoji: null,
      iconName: iconNameForTypeKey(type?.key),
      iconColor: typeColorForKey(type?.key),
    };
  });
}
