import { describe, expect, it } from "vitest";
import {
  createApiKey,
  deleteApiKey,
  listApiKeys,
} from "$lib/api/apiKeys";
import {
  createObject,
  exportObjectMarkdown,
  getObjectBacklinks,
  getObjectDetail,
  importMarkdownObject,
  listObjectsWithProperties,
  searchObjects,
} from "$lib/api/objects";
import { createSpace, loadWorkspaceSnapshot } from "$lib/api/spaces";
import { getLocalApiStatus, setLocalApiEnabled } from "$lib/api/localApi";
import { saveObjectBlocks } from "$lib/api/blocks";

// In the Node test environment there is no window/__TAURI_INTERNALS__, so every
// api wrapper takes the in-memory preview backend path.
describe("api preview backend", () => {
  it("supports the core object, block and markdown flow", async () => {
    const snap = await loadWorkspaceSnapshot();
    const spaceId = snap.active_space_id;
    const pageType = snap.object_types.find((t) => t.key === "page")!;
    expect(pageType).toBeTruthy();

    const created = await createObject({
      space_id: spaceId,
      type_id: pageType.id,
      title: "Test Doc",
      folder_path: "notes/sub",
    });
    const objectId = created.object.id;
    expect(created.object.folder_path).toBe("notes/sub");

    await saveObjectBlocks({
      object_id: objectId,
      blocks: [
        { block_type: "heading_1", content_json: JSON.stringify([{ text: "Title" }]), props_json: "{}" },
        {
          block_type: "paragraph",
          content_json: JSON.stringify([{ text: "See " }, { type: "mention", object_id: "target", label: "Target" }]),
          props_json: "{}",
        },
        {
          block_type: "table",
          content_json: "[]",
          props_json: JSON.stringify({ headers: ["A", "B"], rows: [["1", "2|pipe"]] }),
        },
      ],
    });
    const detail = await getObjectDetail(objectId);
    expect(detail.blocks).toHaveLength(3);

    const markdown = await exportObjectMarkdown(objectId);
    expect(markdown).toContain('title: "Test Doc"');
    expect(markdown).toContain("# Title");
    expect(markdown).toContain("@Target");
    expect(markdown).toContain("| 1 | 2\\|pipe |");

    const imported = await importMarkdownObject({
      space_id: spaceId,
      type_id: pageType.id,
      title: "Imported",
      markdown: "# H1\n- [x] done\n- bullet\n1. num\n> quote\n\n```js\nconst x = 1;\n```\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n\n---\nplain",
    });
    expect(imported.blocks.map((b) => b.block_type)).toEqual([
      "heading_1",
      "todo",
      "bullet_list",
      "numbered_list",
      "quote",
      "code",
      "table",
      "divider",
      "paragraph",
    ]);

    const results = await searchObjects(spaceId, "test doc");
    expect(results.some((r) => r.object_id === objectId)).toBe(true);
    const all = await listObjectsWithProperties(spaceId);
    expect(all.some((o) => o.object.id === objectId)).toBe(true);
    expect(await getObjectBacklinks("target")).toEqual(
      expect.arrayContaining([expect.objectContaining({ source_object_id: objectId })])
    );
  });

  it("creates and revokes API keys in preview mode", async () => {
    const space = await createSpace({ name: "Second Space", icon: "x" });
    expect(space.name).toBe("Second Space");

    const before = await listApiKeys();
    const created = await createApiKey({
      name: "Test Agent",
      allowed_space_ids: ["*"],
      access: "read",
      expires_in_days: 7,
    });
    expect(created.plaintext_key.startsWith("krt_")).toBe(true);
    expect(created.key.name).toBe("Test Agent");
    expect((await listApiKeys()).length).toBe(before.length + 1);

    await deleteApiKey(created.key.id);
    expect((await listApiKeys()).length).toBe(before.length);

    const status = await getLocalApiStatus();
    const enabled = await setLocalApiEnabled(!status.enabled);
    expect(enabled.enabled).toBe(!status.enabled);
    await setLocalApiEnabled(status.enabled, status.port);
  });
});
