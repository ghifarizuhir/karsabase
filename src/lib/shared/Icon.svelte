<script lang="ts" module>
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
</script>

<script lang="ts">
  interface Props {
    name: IconName;
    size?: number;
    color?: string;
    strokeWidth?: number;
  }

  let { name, size = 16, color = "currentColor", strokeWidth = 1.75 }: Props = $props();
</script>

<svg
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  stroke={color}
  stroke-width={strokeWidth}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
  style="flex-shrink: 0; display: block;"
>
  {#if name === "sidebar"}
    <rect x="3" y="4" width="18" height="16" rx="2.5" />
    <line x1="9" y1="4" x2="9" y2="20" />
  {:else if name === "menu"}
    <line x1="4" y1="7" x2="20" y2="7" />
    <line x1="4" y1="12" x2="20" y2="12" />
    <line x1="4" y1="17" x2="20" y2="17" />
  {:else if name === "chevron-left"}
    <polyline points="15 18 9 12 15 6" />
  {:else if name === "chevron-right"}
    <polyline points="9 18 15 12 9 6" />
  {:else if name === "chevron-down"}
    <polyline points="6 9 12 15 18 9" />
  {:else if name === "search"}
    <circle cx="11" cy="11" r="7" />
    <line x1="20" y1="20" x2="16.2" y2="16.2" />
  {:else if name === "compose"}
    <path d="M12 20h9" />
    <path d="M16.5 3.5a2.12 2.12 0 1 1 3 3L7 19l-4 1 1-4Z" />
  {:else if name === "info"}
    <circle cx="12" cy="12" r="9" />
    <line x1="12" y1="16" x2="12" y2="11.5" />
    <circle cx="12" cy="8" r="0.6" fill={color} stroke="none" />
  {:else if name === "more"}
    <circle cx="5.5" cy="12" r="1.4" fill={color} stroke="none" />
    <circle cx="12" cy="12" r="1.4" fill={color} stroke="none" />
    <circle cx="18.5" cy="12" r="1.4" fill={color} stroke="none" />
  {:else if name === "plus"}
    <line x1="12" y1="5" x2="12" y2="19" />
    <line x1="5" y1="12" x2="19" y2="12" />
  {:else if name === "minus"}
    <line x1="5" y1="12" x2="19" y2="12" />
  {:else if name === "eye"}
    <path d="M2 12s3.8-6.5 10-6.5S22 12 22 12s-3.8 6.5-10 6.5S2 12 2 12Z" />
    <circle cx="12" cy="12" r="2.8" />
  {:else if name === "columns"}
    <rect x="3" y="4" width="18" height="16" rx="2.5" />
    <line x1="12" y1="4" x2="12" y2="20" />
  {:else if name === "maximize"}
    <polyline points="15 3 21 3 21 9" />
    <polyline points="9 21 3 21 3 15" />
    <line x1="21" y1="3" x2="14" y2="10" />
    <line x1="3" y1="21" x2="10" y2="14" />
  {:else if name === "reset"}
    <path d="M3 12a9 9 0 1 0 3-6.7L3 8" />
    <polyline points="3 3 3 8 8 8" />
  {:else if name === "alert-triangle"}
    <path d="M10.3 3.9 2.2 18a2 2 0 0 0 1.7 3h16.2a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z" />
    <line x1="12" y1="9" x2="12" y2="13.5" />
    <circle cx="12" cy="17" r="0.6" fill={color} stroke="none" />
  {:else if name === "archive"}
    <rect x="3" y="4" width="18" height="4" rx="1" />
    <path d="M5 8v10a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8" />
    <line x1="10" y1="12" x2="14" y2="12" />
  {:else if name === "folder"}
    <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" />
  {:else if name === "folder-open"}
    <path d="M2 8a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v1" />
    <path d="M2 10h20l-2 8a2 2 0 0 1-2 1.5H6a2 2 0 0 1-2-1.5L2 10Z" />
  {:else if name === "folder-plus"}
    <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z" />
    <line x1="12" y1="10.5" x2="12" y2="15.5" />
    <line x1="9.5" y1="13" x2="14.5" y2="13" />
  {:else if name === "refresh"}
    <path d="M21 12a9 9 0 1 1-2.64-6.36L21 8" />
    <polyline points="21 3 21 8 16 8" />
  {:else if name === "edit"}
    <path d="M12 20h9" />
    <path d="M16.5 3.5a2.12 2.12 0 1 1 3 3L7 19l-4 1 1-4Z" />
  {:else if name === "upload"}
    <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
    <polyline points="17 8 12 3 7 8" />
    <line x1="12" y1="3" x2="12" y2="15" />
  {:else if name === "download"}
    <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
    <polyline points="7 10 12 15 17 10" />
    <line x1="12" y1="15" x2="12" y2="3" />
  {:else if name === "trash"}
    <polyline points="3 6 5 6 21 6" />
    <path d="M8 6V4a1 1 0 0 1 1-1h6a1 1 0 0 1 1 1v2" />
    <path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6" />
  {:else if name === "x"}
    <line x1="18" y1="6" x2="6" y2="18" />
    <line x1="6" y1="6" x2="18" y2="18" />
  {:else if name === "grip"}
    <circle cx="9" cy="6" r="1.4" fill={color} stroke="none" />
    <circle cx="15" cy="6" r="1.4" fill={color} stroke="none" />
    <circle cx="9" cy="12" r="1.4" fill={color} stroke="none" />
    <circle cx="15" cy="12" r="1.4" fill={color} stroke="none" />
    <circle cx="9" cy="18" r="1.4" fill={color} stroke="none" />
    <circle cx="15" cy="18" r="1.4" fill={color} stroke="none" />
  {:else if name === "arrow-up"}
    <line x1="12" y1="19" x2="12" y2="5" />
    <polyline points="6 11 12 5 18 11" />
  {:else if name === "arrow-down"}
    <line x1="12" y1="5" x2="12" y2="19" />
    <polyline points="18 13 12 19 6 13" />
  {:else if name === "copy"}
    <rect x="9" y="9" width="11" height="11" rx="2" />
    <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
  {:else if name === "check"}
    <polyline points="20 6 9 17 4 12" />
  {:else if name === "sliders"}
    <line x1="4" y1="7" x2="20" y2="7" />
    <line x1="4" y1="12" x2="20" y2="12" />
    <line x1="4" y1="17" x2="20" y2="17" />
    <circle cx="9" cy="7" r="2" fill="var(--bg-surface, #222)" />
    <circle cx="15" cy="12" r="2" fill="var(--bg-surface, #222)" />
    <circle cx="11" cy="17" r="2" fill="var(--bg-surface, #222)" />
  {:else if name === "terminal"}
    <polyline points="4 17 10 11 4 5" />
    <line x1="12" y1="19" x2="20" y2="19" />
  {:else if name === "code"}
    <polyline points="16 18 22 12 16 6" />
    <polyline points="8 6 2 12 8 18" />
  {:else if name === "wrap"}
    <line x1="3" y1="6" x2="21" y2="6" />
    <path d="M3 12h15a3 3 0 0 1 0 6h-4" />
    <polyline points="16 16 14 18 16 20" />
    <line x1="3" y1="18" x2="9" y2="18" />
  {:else if name === "hash"}
    <line x1="4" y1="9" x2="20" y2="9" />
    <line x1="4" y1="15" x2="20" y2="15" />
    <line x1="10" y1="3" x2="8" y2="21" />
    <line x1="16" y1="3" x2="14" y2="21" />
  {:else if name === "settings"}
    <circle cx="12" cy="12" r="3" />
    <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c0 .66.39 1.26 1 1.51.31.13.65.2 1 .2H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" />
  {:else if name === "keyboard"}
    <rect x="2" y="5" width="20" height="14" rx="2" />
    <line x1="6" y1="9" x2="6.01" y2="9" />
    <line x1="10" y1="9" x2="10.01" y2="9" />
    <line x1="14" y1="9" x2="14.01" y2="9" />
    <line x1="18" y1="9" x2="18.01" y2="9" />
    <line x1="6" y1="13" x2="6.01" y2="13" />
    <line x1="18" y1="13" x2="18.01" y2="13" />
    <line x1="9" y1="15" x2="15" y2="15" />
  {:else if name === "layers"}
    <polygon points="12 2.5 2.5 7.5 12 12.5 21.5 7.5 12 2.5" fill={color} stroke="none" />
    <polyline points="2.5 12.2 12 17.2 21.5 12.2" stroke={color} stroke-width="2" opacity="0.72" />
    <polyline points="2.5 16.8 12 21.8 21.5 16.8" stroke={color} stroke-width="2" opacity="0.45" />
  {:else if name === "page"}
    <path d="M14 2H6.5A2.5 2.5 0 0 0 4 4.5v15A2.5 2.5 0 0 0 6.5 22h11a2.5 2.5 0 0 0 2.5-2.5V8l-6-6Z" fill={color} stroke="none" />
    <path d="M14 2v4.5A1.5 1.5 0 0 0 15.5 8H20" fill="#191919" fill-opacity="0.38" stroke="none" />
  {:else if name === "task"}
    <rect x="3" y="3" width="18" height="18" rx="4.5" fill={color} stroke="none" />
    <polyline points="8.2 12.5 10.9 15.2 16 9.3" stroke="#141414" stroke-width="2.4" />
  {:else if name === "note"}
    <path d="M5.5 3.5h13a2 2 0 0 1 2 2v9l-6 6h-9a2 2 0 0 1-2-2v-13a2 2 0 0 1 2-2Z" fill={color} stroke="none" />
    <path d="M14.5 20.5v-4.5a1.5 1.5 0 0 1 1.5-1.5h4.5" fill="#191919" fill-opacity="0.38" stroke="none" />
  {:else if name === "bookmark"}
    <path d="M6.5 3h11A1.5 1.5 0 0 1 19 4.5V21l-7-4.5L5 21V4.5A1.5 1.5 0 0 1 6.5 3Z" fill={color} stroke="none" />
  {:else if name === "board"}
    <rect x="3" y="3" width="18" height="18" rx="4.5" fill={color} stroke="none" />
    <rect x="6.5" y="6.5" width="5" height="5" rx="1" fill="#141414" fill-opacity="0.55" stroke="none" />
    <rect x="12.5" y="11" width="5" height="6.5" rx="1" fill="#141414" fill-opacity="0.55" stroke="none" />
  {:else if name === "sparkles"}
    <path d="M12 3l1.9 5.8L20 11l-6.1 2.2L12 19l-1.9-5.8L4 11l6.1-2.2Z" />
  {:else if name === "pointer"}
    <path d="M4.5 3.5 19 11l-6.2 1.8L11 19Z" />
  {:else if name === "hand"}
    <path d="M18 11V6a2 2 0 0 0-4 0v4" />
    <path d="M14 10V4a2 2 0 0 0-4 0v6" />
    <path d="M10 10.5V6a2 2 0 0 0-4 0v8" />
    <path d="M18 8a2 2 0 0 1 4 0v6a8 8 0 0 1-8 8h-2c-2.8 0-4.5-.9-5.9-2.3L3.3 16.9a2 2 0 0 1 2.8-2.8L7.5 15.5" />
  {:else if name === "pen"}
    <path d="M17 3a2.83 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z" />
  {:else if name === "eraser"}
    <path d="m7 21-4.3-4.3c-1-1-1-2.5 0-3.4l9.6-9.6c1-1 2.5-1 3.4 0l5.6 5.6c1 1 1 2.5 0 3.4L13 21" />
    <path d="M22 21H7" />
    <path d="m5 11 9 9" />
  {:else if name === "undo"}
    <path d="M9 14 4 9l5-5" />
    <path d="M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5 5.5 5.5 0 0 1-5.5 5.5H11" />
  {:else if name === "redo"}
    <path d="m15 14 5-5-5-5" />
    <path d="M20 9H9.5A5.5 5.5 0 0 0 4 14.5 5.5 5.5 0 0 0 9.5 20H13" />
  {:else if name === "filter"}
    <polygon points="22 3 2 3 10 12.46 10 19 14 21 14 12.46 22 3" />
  {:else if name === "win-minimize"}
    <line x1="5" y1="12" x2="19" y2="12" stroke-width="1.6" />
  {:else if name === "win-maximize"}
    <rect x="5" y="5" width="14" height="14" rx="1.5" stroke-width="1.5" />
  {:else if name === "win-restore"}
    <rect x="5" y="8" width="11" height="11" rx="1.2" stroke-width="1.4" />
    <path d="M8.5 8V6a1 1 0 0 1 1-1h8.5a1 1 0 0 1 1 1v8.5a1 1 0 0 1-1 1H16" stroke-width="1.4" />
  {:else if name === "win-close"}
    <line x1="6" y1="6" x2="18" y2="18" stroke-width="1.6" />
    <line x1="18" y1="6" x2="6" y2="18" stroke-width="1.6" />
  {/if}
</svg>
