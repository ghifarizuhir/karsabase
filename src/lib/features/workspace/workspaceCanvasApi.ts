/** Public imperative API exposed by WorkspaceCanvas via `bind:this`. */
export interface WorkspaceCanvasApi {
  flushEditors: () => Promise<void>;
  isBlockDirty: () => boolean;
  discardBlockPending: () => void;
  isBoardDirty: () => boolean;
  reloadBoard: () => Promise<void>;
  focusTitle: () => void;
}

/** Public imperative API exposed by EditorTopbar via `bind:this`. */
export interface EditorTopbarApi {
  focusTitle: () => void;
}
