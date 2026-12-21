import { invoke } from "@tauri-apps/api/core";
import type { BoardData } from "../domain/types";
import { isTauriRuntime } from "./client";

const loadBoards = () => import("../preview/boards");

export async function getBoard(objectId: string): Promise<BoardData> {
  if (isTauriRuntime()) {
    return await invoke<BoardData>("get_board_cmd", { objectId });
  }
  return await (await loadBoards()).previewGetBoard(objectId);
}

export async function saveBoard(
  objectId: string,
  docJson: string,
  schemaVersion = 1
): Promise<BoardData> {
  if (isTauriRuntime()) {
    return await invoke<BoardData>("save_board_cmd", {
      input: {
        object_id: objectId,
        doc_json: docJson,
        schema_version: schemaVersion,
      },
    });
  }
  return await (await loadBoards()).previewSaveBoard(objectId, docJson, schemaVersion);
}
