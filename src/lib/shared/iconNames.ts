export type IconName =
  | "sidebar"
  | "menu"
  | "chevron-left"
  | "chevron-right"
  | "chevron-down"
  | "search"
  | "compose"
  | "info"
  | "more"
  | "plus"
  | "minus"
  | "eye"
  | "columns"
  | "maximize"
  | "reset"
  | "alert-triangle"
  | "archive"
  | "folder"
  | "folder-open"
  | "folder-plus"
  | "refresh"
  | "edit"
  | "upload"
  | "download"
  | "trash"
  | "x"
  | "grip"
  | "arrow-up"
  | "arrow-down"
  | "copy"
  | "check"
  | "sliders"
  | "filter"
  | "terminal"
  | "code"
  | "wrap"
  | "hash"
  | "settings"
  | "keyboard"
  | "layers"
  | "page"
  | "task"
  | "note"
  | "bookmark"
  | "board"
  | "sparkles"
  | "pointer"
  | "hand"
  | "pen"
  | "eraser"
  | "undo"
  | "redo"
  | "win-minimize"
  | "win-maximize"
  | "win-restore"
  | "win-close";

export function iconNameForTypeKey(key: string | undefined): IconName {
  switch ((key ?? "").toLowerCase()) {
    case "page":
      return "page";
    case "task":
      return "task";
    case "note":
      return "note";
    case "bookmark":
      return "bookmark";
    case "board":
      return "board";
    default:
      return "layers";
  }
}
