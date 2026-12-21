import { invoke } from "@tauri-apps/api/core";
import type { Block, SaveBlocksInput } from "../domain/types";
import { previewSaveObjectBlocks } from "../preview/blocks";
import { isTauriRuntime } from "./client";

export async function saveObjectBlocks(
  input: SaveBlocksInput
): Promise<Block[]> {
  if (isTauriRuntime()) {
    return await invoke<Block[]>("save_object_blocks_cmd", { input });
  }
  return await previewSaveObjectBlocks(input);
}
