export type MermaidTemplateCategory =
  | "Flow & Systems"
  | "Planning & Product"
  | "Data & Metrics"
  | "Architecture & Dev"
  | "Ideation & Structure";

export interface MermaidTemplate {
  id: string;
  label: string;
  category: MermaidTemplateCategory;
  description: string;
  code: string;
}

export const MERMAID_TEMPLATE_CATEGORIES: MermaidTemplateCategory[] = [
  "Flow & Systems",
  "Planning & Product",
  "Data & Metrics",
  "Architecture & Dev",
  "Ideation & Structure",
];

export const MERMAID_TEMPLATES: MermaidTemplate[] = [
  // Flow & Systems
  {
    id: "flowchart",
    label: "Flowchart",
    category: "Flow & Systems",
    description: "Process flow & decision tree",
    code: `flowchart LR
    Start([Start]) --> Check{Valid input?}
    Check -->|Yes| Process[Process data]
    Check -->|No| Error[Show message]
    Process --> Done([Done])
    Error --> Start`,
  },
  {
    id: "sequence",
    label: "Sequence",
    category: "Flow & Systems",
    description: "API & actor message timeline",
    code: `sequenceDiagram
    autonumber
    participant C as Client
    participant S as Server
    participant DB as SQLite

    C->>S: Save note
    S->>DB: UPSERT blocks
    alt Success
        DB-->>S: OK
        S-->>C: 200 Saved
    else Error
        DB-->>S: Constraint error
        S-->>C: 400 Retry
    end`,
  },
  {
    id: "state",
    label: "State Machine",
    category: "Flow & Systems",
    description: "States & transitions",
    code: `stateDiagram-v2
    [*] --> Draft
    Draft --> Review: Submit
    Review --> Published: Approve
    Review --> Draft: Request changes
    Published --> Archived: Archive
    Archived --> [*]`,
  },
  {
    id: "class",
    label: "Class Diagram",
    category: "Flow & Systems",
    description: "OOP classes & relationships",
    code: `classDiagram
    class Workspace {
      +String id
      +String name
      +createObject()
    }
    class Block {
      +String id
      +String type
      +render()
    }
    Workspace "1" --> "*" Block : contains`,
  },
  {
    id: "er",
    label: "ER Diagram",
    category: "Flow & Systems",
    description: "Database entities & keys",
    code: `erDiagram
    SPACE ||--o{ OBJECT : contains
    OBJECT_TYPE ||--o{ OBJECT : defines
    OBJECT ||--o{ BLOCK : has
    OBJECT {
      string id PK
      string title
      int updated_at
    }
    BLOCK {
      string id PK
      string block_type
      string content_json
    }`,
  },

  // Planning & Product
  {
    id: "gantt",
    label: "Gantt Chart",
    category: "Planning & Product",
    description: "Project schedule & milestones",
    code: `gantt
    title Release Roadmap
    dateFormat YYYY-MM-DD
    section Core
    Design          :done,    d1, 2026-12-01, 4d
    Implementation  :active,  d2, after d1, 6d
    section Launch
    QA & Polish     :         d3, after d2, 4d
    Release v1.0    :milestone, 2026-12-16, 0d`,
  },
  {
    id: "kanban",
    label: "Kanban Board",
    category: "Planning & Product",
    description: "Task columns & status",
    code: `kanban
    Todo
      id1[Audit dark contrast]
      id2[Write import guide]
    In Progress
      id3[Mermaid templates]
    Done
      id4[Export SVG & PNG]
      id5[Expand studio modal]`,
  },
  {
    id: "timeline",
    label: "Timeline",
    category: "Planning & Product",
    description: "Chronological milestones",
    code: `timeline
    title karsabase Evolution
    2026 Q1 : M0 SQLite schema : M1 Object CRUD
    2026 Q2 : M2 Block editor : M3 Views & FTS5
    2026 Q4 : Syntax highlighting : Mermaid Studio`,
  },
  {
    id: "journey",
    label: "User Journey",
    category: "Planning & Product",
    description: "Experience scores by step",
    code: `journey
    title Creating a Diagram
    section Capture
      Type /mermaid: 5: User
      Edit in Split: 4: User
    section Share
      Review Preview: 5: User
      Export PNG: 5: User`,
  },
  {
    id: "quadrant",
    label: "Quadrant Chart",
    category: "Planning & Product",
    description: "2x2 prioritization matrix",
    code: `quadrantChart
    title Impact vs Effort
    x-axis Low Effort --> High Effort
    y-axis Low Impact --> High Impact
    quadrant-1 Plan carefully
    quadrant-2 Quick wins
    quadrant-3 Defer
    quadrant-4 Reconsider
    Export PNG: [0.25, 0.82]
    Templates: [0.38, 0.72]
    Settings tab: [0.58, 0.64]
    Graph View: [0.82, 0.78]`,
  },

  // Data & Metrics
  {
    id: "pie",
    label: "Pie Chart",
    category: "Data & Metrics",
    description: "Proportional breakdown",
    code: `pie showData
    title Workspace Blocks
    "Paragraph" : 48
    "Code" : 22
    "Table" : 15
    "Mermaid" : 15`,
  },
  {
    id: "xychart",
    label: "XY Chart",
    category: "Data & Metrics",
    description: "Bar & line metrics",
    code: `xychart-beta
    title "Monthly Notes Created"
    x-axis [Jan, Feb, Mar, Apr, May, Jun]
    y-axis "Count" 0 --> 120
    bar [32, 48, 65, 58, 86, 104]
    line [32, 48, 65, 58, 86, 104]`,
  },
  {
    id: "sankey",
    label: "Sankey",
    category: "Data & Metrics",
    description: "Weighted flow distribution",
    code: `sankey-beta
Drafts,Published,40
Drafts,Archive,12
Notes,Drafts,28
Clips,Drafts,24`,
  },
  {
    id: "radar",
    label: "Radar Chart",
    category: "Data & Metrics",
    description: "Multi-axis comparison",
    code: `radar-beta
    title Tooling Profile
    axis speed["Speed"], offline["Offline"], ui["UI"], safety["Safety"], ext["Extensibility"]
    curve kt["karsabase"]{90, 100, 88, 92, 74}
    max 100`,
  },
  {
    id: "venn",
    label: "Venn Diagram",
    category: "Data & Metrics",
    description: "Set overlaps & unions",
    code: `venn-beta
    set A["Notes"]
    set B["Tasks"]
    set C["Diagrams"]
    union A,B["Specs"]
    union A,C["Design Docs"]
    union A,B,C["Project Hub"]`,
  },
  {
    id: "treemap",
    label: "Treemap",
    category: "Data & Metrics",
    description: "Nested proportional sizes",
    code: `treemap-beta
"Workspace"
    "Docs"
        "Specs": 42
        "Guides": 28
    "Engineering"
        "Rust": 35
        "Svelte": 30`,
  },

  // Architecture & Dev
  {
    id: "gitgraph",
    label: "Git Graph",
    category: "Architecture & Dev",
    description: "Branches, commits & merges",
    code: `gitGraph
    commit id: "init"
    branch feat/mermaid
    checkout feat/mermaid
    commit id: "renderer"
    commit id: "export"
    checkout main
    merge feat/mermaid id: "v1.1"`,
  },
  {
    id: "architecture",
    label: "Architecture",
    category: "Architecture & Dev",
    description: "Services, groups & edges",
    code: `architecture-beta
    group desktop(cloud)[karsabase Desktop]
    service ui(internet)[Svelte UI] in desktop
    service rust(server)[Tauri Rust] in desktop
    service db(database)[SQLite] in desktop
    ui:R -- L:rust
    rust:R -- L:db`,
  },
  {
    id: "block",
    label: "Block Diagram",
    category: "Architecture & Dev",
    description: "Grid layout components",
    code: `block-beta
    columns 3
    ui["Svelte 5"] ipc["Tauri IPC"] db[("SQLite")]
    space fts["FTS5 Index"] space
    ui --> ipc
    ipc --> db
    db --> fts`,
  },
  {
    id: "c4",
    label: "C4 Context",
    category: "Architecture & Dev",
    description: "System context diagram",
    code: `C4Context
    title System Context
    Person(user, "Knowledge Worker", "Writes notes & diagrams")
    System(app, "karsabase", "Local-first desktop workspace")
    SystemDb(sqlite, "SQLite DB", "Stores objects, blocks & settings")
    Rel(user, app, "Uses")
    Rel(app, sqlite, "Reads & writes")`,
  },
  {
    id: "packet",
    label: "Packet Layout",
    category: "Architecture & Dev",
    description: "Protocol bit-level layout",
    code: `packet-beta
    0-15: "Source Port"
    16-31: "Destination Port"
    32-63: "Sequence Number"
    64-95: "Acknowledgment Number"`,
  },
  {
    id: "requirement",
    label: "Requirement",
    category: "Architecture & Dev",
    description: "Specs & verification links",
    code: `requirementDiagram
    requirement offline_req {
      id: 1
      text: Works completely offline.
      risk: low
      verifymethod: test
    }
    element app_core {
      type: module
    }
    app_core - satisfies -> offline_req`,
  },
  {
    id: "ishikawa",
    label: "Ishikawa (Fishbone)",
    category: "Architecture & Dev",
    description: "Root-cause analysis",
    code: `ishikawa-beta
    Slow Render
        Bundle
            Uncompressed assets
            No lazy import
        Layout
            Huge SVG nodes`,
  },

  // Ideation & Structure
  {
    id: "mindmap",
    label: "Mindmap",
    category: "Ideation & Structure",
    description: "Central topic branches",
    code: `mindmap
  root((karsabase))
    Editor
      Blocks
      Markdown
      Mermaid
    Storage
      SQLite
      FTS5
    UI
      Spaces Rail
      Inspector`,
  },
  {
    id: "treeview",
    label: "Treeview",
    category: "Ideation & Structure",
    description: "Folder & file hierarchy",
    code: `treeView-beta
    karsabase/
        src/
            lib/
                mermaid.ts
                settings.svelte.ts
        src-tauri/
            src/
                db/mod.rs`,
  },
];
