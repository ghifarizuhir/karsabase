import type { Block, ObjectDetail, Space, ViewDef, WorkspaceSnapshot } from "../domain/types";

export const previewState: {
  snapshot: WorkspaceSnapshot;
  details: Map<string, ObjectDetail>;
  views: ViewDef[];
  foldersBySpace: Map<string, Set<string>>;
} = (() => {
  const now = Math.floor(Date.now() / 1000);
  const spaceId = "preview-space";
  const statusId = "prop-status";
  const priorityId = "prop-priority";
  const dueId = "prop-due";
  const tagsId = "prop-tags";
  const urlId = "prop-url";

  const snapshot: WorkspaceSnapshot = {
    spaces: [
      {
        id: spaceId,
        name: "Sample Project",
        icon: "",
        source_kind: "db",
        root_path: null,
        repo_root: null,
        created_at: now,
        updated_at: now,
      },
    ],
    active_space_id: spaceId,
    object_types: [
      {
        id: "type-page",
        space_id: spaceId,
        key: "page",
        name: "Page",
        icon: "file-text",
        default_properties_json: JSON.stringify([tagsId]),
        layout: "document",
      },
      {
        id: "type-task",
        space_id: spaceId,
        key: "task",
        name: "Task",
        icon: "check-square",
        default_properties_json: JSON.stringify([statusId, priorityId, dueId, tagsId]),
        layout: "task",
      },
      {
        id: "type-bookmark",
        space_id: spaceId,
        key: "bookmark",
        name: "Bookmark",
        icon: "bookmark",
        default_properties_json: JSON.stringify([urlId, tagsId]),
        layout: "card",
      },
      {
        id: "type-board",
        space_id: spaceId,
        key: "board",
        name: "Board",
        icon: "layout-dashboard",
        default_properties_json: JSON.stringify([tagsId]),
        layout: "board",
      },
    ],
    property_defs: [
      {
        id: statusId,
        space_id: spaceId,
        key: "status",
        name: "Status",
        data_type: "select",
        options_json: JSON.stringify(["Todo", "In Progress", "Done"]),
      },
      {
        id: priorityId,
        space_id: spaceId,
        key: "priority",
        name: "Priority",
        data_type: "select",
        options_json: JSON.stringify(["Low", "Medium", "High"]),
      },
      {
        id: dueId,
        space_id: spaceId,
        key: "due_date",
        name: "Due Date",
        data_type: "date",
        options_json: "[]",
      },
      {
        id: tagsId,
        space_id: spaceId,
        key: "tags",
        name: "Tags",
        data_type: "multi_select",
        options_json: JSON.stringify(["local-first", "design", "rust"]),
      },
      {
        id: urlId,
        space_id: spaceId,
        key: "url",
        name: "URL",
        data_type: "url",
        options_json: "[]",
      },
    ],
    objects: [
      {
        id: "obj-welcome",
        space_id: spaceId,
        type_id: "type-page",
        title: "Welcome to karsabase",
        icon: "sparkles",
        folder_path: "",
        file_rel_path: null,
        is_archived: false,
        created_at: now,
        updated_at: now,
      },
      {
        id: "obj-guide-editor",
        space_id: spaceId,
        type_id: "type-page",
        title: "Editor & Rich Blocks",
        icon: "page",
        folder_path: "Getting Started",
        file_rel_path: null,
        is_archived: false,
        created_at: now + 1,
        updated_at: now + 1,
      },
      {
        id: "obj-guide-objects",
        space_id: spaceId,
        type_id: "type-page",
        title: "Objects, Tasks & Views",
        icon: "layers",
        folder_path: "Getting Started",
        file_rel_path: null,
        is_archived: false,
        created_at: now + 2,
        updated_at: now + 2,
      },
      {
        id: "obj-guide-boards",
        space_id: spaceId,
        type_id: "type-page",
        title: "Canvas Boards & Linked Folders",
        icon: "board",
        folder_path: "Getting Started",
        file_rel_path: null,
        is_archived: false,
        created_at: now + 3,
        updated_at: now + 3,
      },
      {
        id: "obj-guide-ai",
        space_id: spaceId,
        type_id: "type-page",
        title: "Shortcuts & Local API",
        icon: "keyboard",
        folder_path: "Getting Started",
        file_rel_path: null,
        is_archived: false,
        created_at: now + 4,
        updated_at: now + 4,
      },
    ],
    folders: ["Getting Started"],
  };

  const makeBlocks = (
    objectId: string,
    defs: Array<{ type: string; text?: string; props?: Record<string, unknown> }>
  ) =>
    defs.map((d, idx) => ({
      id: `blk-${objectId}-${idx}`,
      object_id: objectId,
      parent_block_id: null,
      position: idx,
      block_type: d.type,
      content_json:
        d.type === "divider" || d.type === "table"
          ? "[]"
          : JSON.stringify([{ text: d.text ?? "" }]),
      props_json: JSON.stringify(d.props ?? {}),
    }));

  const details = new Map<string, ObjectDetail>();
  details.set("obj-welcome", {
    object: { ...snapshot.objects[0] },
    property_values: [],
    file_mtime_ms: null,
    file_hash: null,
    has_frontmatter: false,
    blocks: makeBlocks("obj-welcome", [
      {
        type: "paragraph",
        text: "Local-first object workspace built with Tauri, Svelte 5, and SQLite. Everything stays on your computer — fast, private, and offline-ready.",
      },
      { type: "heading_2", text: "What's inside the Getting Started folder" },
      {
        type: "bullet_list",
        text: "Editor & Rich Blocks — headings, checklists, tables, syntax-highlighted code, and live Mermaid diagrams.",
      },
      {
        type: "bullet_list",
        text: "Objects, Tasks & Views — organize Pages, Notes, Tasks, Bookmarks, and Boards with Table, Kanban, List, and Gallery views.",
      },
      {
        type: "bullet_list",
        text: "Canvas Boards & Linked Folders — sketch freely on infinite boards or sync directly with local Markdown folders.",
      },
      {
        type: "bullet_list",
        text: "Shortcuts & Local API — move quickly with keyboard shortcuts and connect AI agents safely via the Local API or CLI.",
      },
      { type: "divider" },
      { type: "heading_2", text: "Quick start checklist" },
      {
        type: "todo",
        text: "Open the Getting Started folder in the sidebar to explore each feature guide.",
        props: { checked: false },
      },
      {
        type: "todo",
        text: "Type / inside any editor line to open the slash command menu.",
        props: { checked: false },
      },
      {
        type: "todo",
        text: "Press Ctrl+K to jump between docs, commands, and actions.",
        props: { checked: false },
      },
      {
        type: "todo",
        text: "Archive or delete these starter docs whenever you are ready to build your own space.",
        props: { checked: false },
      },
    ]),
  });

  details.set("obj-guide-editor", {
    object: { ...snapshot.objects[1] },
    property_values: [],
    file_mtime_ms: null,
    file_hash: null,
    has_frontmatter: false,
    blocks: makeBlocks("obj-guide-editor", [
      {
        type: "paragraph",
        text: "karsabase uses a block-based editor that feels like plain text and exports cleanly to Markdown. Type / on any empty line to insert a block, or @ to mention another object.",
      },
      { type: "heading_2", text: "Formatting & structure" },
      {
        type: "bullet_list",
        text: "Headings (H1–H3) automatically populate the heading outline.",
      },
      {
        type: "bullet_list",
        text: "Bullet lists, numbered lists, checklists, quotes, and dividers keep long notes scannable.",
      },
      {
        type: "quote",
        text: "Tip: You can import existing .md files from the sidebar or export any document back to Markdown anytime.",
      },
      { type: "heading_2", text: "Tables" },
      {
        type: "table",
        props: {
          headers: ["Block", "How to insert", "Best for"],
          rows: [
            ["Heading", "/h1, /h2, /h3", "Structuring sections"],
            ["Checklist", "/todo", "Action items & steps"],
            ["Code Block", "/code", "Snippets with highlighting"],
            ["Mermaid", "/mermaid", "Flowcharts & diagrams"],
            ["Table", "/table", "Structured comparisons"],
          ],
        },
      },
      { type: "heading_2", text: "Code & Mermaid diagrams" },
      {
        type: "code",
        text: 'const workspace = {\n  name: "karsabase",\n  storage: "SQLite (local-first)",\n  diagrams: "Mermaid live preview",\n};',
        props: { language: "typescript", title: "example.ts" },
      },
      {
        type: "code",
        text: "flowchart LR\n  A[Idea] --> B[Note / Page]\n  B --> C[Task]\n  B --> D[Canvas Board]\n  C --> E[Done]",
        props: { language: "mermaid", title: "Workflow" },
      },
    ]),
  });

  details.set("obj-guide-objects", {
    object: { ...snapshot.objects[2] },
    property_values: [],
    file_mtime_ms: null,
    file_hash: null,
    has_frontmatter: false,
    blocks: makeBlocks("obj-guide-objects", [
      {
        type: "paragraph",
        text: "Every item in karsabase is an object with a type and optional properties. Instead of forcing everything into flat files, you can combine long-form docs with structured data.",
      },
      { type: "heading_2", text: "Built-in object types" },
      {
        type: "table",
        props: {
          headers: ["Type", "Default Properties", "Use Case"],
          rows: [
            ["Page", "None", "Docs, guides, project specs"],
            ["Note", "Tags", "Quick thoughts & meeting notes"],
            ["Task", "Status, Priority, Due Date", "Trackable work items"],
            ["Bookmark", "URL, Tags", "Saved links & references"],
            ["Board", "Freeform Canvas", "Diagrams, brainstorming & cards"],
          ],
        },
      },
      { type: "heading_2", text: "Collection views" },
      {
        type: "numbered_list",
        text: "Table View — inspect and edit properties side by side across all objects of a type.",
      },
      {
        type: "numbered_list",
        text: "Kanban View — group Tasks by Status (Todo, In Progress, Done) and drag items between columns.",
      },
      {
        type: "numbered_list",
        text: "List & Gallery Views — browse collections quickly with clean layouts.",
      },
      {
        type: "quote",
        text: "Use the Inspector panel on the right to view or update any object's properties without leaving the editor.",
      },
    ]),
  });

  details.set("obj-guide-boards", {
    object: { ...snapshot.objects[3] },
    property_values: [],
    file_mtime_ms: null,
    file_hash: null,
    has_frontmatter: false,
    blocks: makeBlocks("obj-guide-boards", [
      {
        type: "paragraph",
        text: "Need space to think visually or want your notes to stay directly on disk as Markdown files? karsabase supports both.",
      },
      { type: "heading_2", text: "Canvas Boards" },
      {
        type: "bullet_list",
        text: "Create a Board object to get an infinite zoomable canvas with a minimap.",
      },
      {
        type: "bullet_list",
        text: "Add Markdown cards, sketch freehand strokes with pen and eraser tools, and convert cards into Note objects.",
      },
      {
        type: "bullet_list",
        text: "Drag existing objects straight from the sidebar onto a board to link them visually.",
      },
      { type: "heading_2", text: "Live Folder Spaces" },
      {
        type: "bullet_list",
        text: "Open the Spaces menu to link any local folder as a live karsabase space.",
      },
      {
        type: "bullet_list",
        text: "karsabase watches files on disk and alerts you before overwriting external edits.",
      },
      {
        type: "bullet_list",
        text: "You can also copy Markdown files into the local SQLite database if you prefer an all-in-one vault.",
      },
    ]),
  });

  details.set("obj-guide-ai", {
    object: { ...snapshot.objects[4] },
    property_values: [],
    file_mtime_ms: null,
    file_hash: null,
    has_frontmatter: false,
    blocks: makeBlocks("obj-guide-ai", [
      {
        type: "paragraph",
        text: "karsabase is designed for fast keyboard navigation and safe local-first integration with AI coding agents.",
      },
      { type: "heading_2", text: "Essential shortcuts" },
      {
        type: "table",
        props: {
          headers: ["Shortcut", "Action"],
          rows: [
            ["Ctrl + K", "Open Command Palette & global search"],
            ["/ (in editor)", "Open Slash Menu to insert blocks"],
            ["@ (in editor)", "Mention and link another object"],
            ["Settings → Shortcuts", "View the complete shortcut reference"],
          ],
        },
      },
      { type: "heading_2", text: "Local API & CLI" },
      {
        type: "bullet_list",
        text: "Open Settings → Local API to enable the loopback server, pair AI agents, and manage scoped API keys.",
      },
      {
        type: "bullet_list",
        text: "Scoped API keys let you control exactly which spaces an AI agent can read or update.",
      },
      {
        type: "code",
        text: "# Discover Local API endpoints (compact)\ncurl -s \"http://127.0.0.1:31019/v1?format=compact\"",
        props: { language: "bash", title: "terminal", variant: "terminal" },
      },
      {
        type: "quote",
        text: "Your data stays on this computer. External agents only see what you explicitly approve.",
      },
    ]),
  });

  const views: ViewDef[] = [
    {
      id: "view-tasks-all",
      space_id: spaceId,
      source_type_id: "type-task",
      name: "All",
      view_type: "table",
      filters_json: "[]",
      sorts_json: "[]",
      group_by_property_id: null,
      visible_properties_json: JSON.stringify([statusId, priorityId, dueId]),
    },
    {
      id: "view-tasks-board",
      space_id: spaceId,
      source_type_id: "type-task",
      name: "Board",
      view_type: "kanban",
      filters_json: "[]",
      sorts_json: "[]",
      group_by_property_id: statusId,
      visible_properties_json: JSON.stringify([priorityId, dueId]),
    },
  ];

  const foldersBySpace = new Map<string, Set<string>>();

  return { snapshot, details, views, foldersBySpace };
})();

export function makeId(prefix: string): string {
  if (typeof crypto !== "undefined" && "randomUUID" in crypto) {
    return `${prefix}-${crypto.randomUUID()}`;
  }
  return `${prefix}-${Math.random().toString(36).slice(2, 10)}`;
}

export function slugify(name: string): string {
  const s = name
    .trim()
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "_")
    .replace(/^_+|_+$/g, "");
  return s || makeId("key");
}
