import type { BoardData } from "../domain/types";

export const previewBoards = new Map<string, BoardData>();

export async function previewGetBoard(objectId: string): Promise<BoardData> {
  return (
    previewBoards.get(objectId) ?? {
      object_id: objectId,
      doc_json: "",
      schema_version: 1,
      updated_at: 0,
    }
  );
}

export async function previewSaveBoard(
  objectId: string,
  docJson: string,
  schemaVersion = 1
): Promise<BoardData> {
  const data: BoardData = {
    object_id: objectId,
    doc_json: docJson,
    schema_version: schemaVersion,
    updated_at: Math.floor(Date.now() / 1000),
  };
  previewBoards.set(objectId, data);
  return data;
}
