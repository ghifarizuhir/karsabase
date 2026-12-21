import type { Block, SaveBlocksInput } from "../domain/types";
import { makeId, previewState } from "./state";

export async function previewSaveObjectBlocks(
  input: SaveBlocksInput
): Promise<Block[]> {
  const detail = previewState.details.get(input.object_id);
  if (!detail) throw new Error(`Object not found: ${input.object_id}`);

  const saved: Block[] = input.blocks.map((b, idx) => ({
    id: b.id && b.id.trim() ? b.id : makeId("blk"),
    object_id: input.object_id,
    parent_block_id: b.parent_block_id ?? null,
    position: idx,
    block_type: b.block_type,
    content_json: b.content_json,
    props_json: b.props_json,
  }));
  detail.blocks = saved;
  const now = Math.floor(Date.now() / 1000);
  detail.object.updated_at = now;
  previewState.snapshot.objects = previewState.snapshot.objects.map((o) =>
    o.id === input.object_id ? { ...detail.object } : o
  );
  return saved.map((b) => ({ ...b }));
}
