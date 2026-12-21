import { invoke } from "@tauri-apps/api/core";
import type { Block, SaveBlocksInput } from "../domain/types";
import { isTauriRuntime } from "./client";

const loadBlocks = () => import("../preview/blocks");

export async function saveObjectBlocks(
  input: SaveBlocksInput
): Promise<Block[]> {
  if (isTauriRuntime()) {
    return await invoke<Block[]>("save_object_blocks_cmd", { input });
  }
  return await (await loadBlocks()).previewSaveObjectBlocks(input);
}
