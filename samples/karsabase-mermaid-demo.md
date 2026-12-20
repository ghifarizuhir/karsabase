# karsabase Mermaid Demo

File contoh untuk menguji UX **`Code` | `Split` | `Preview`**, **Zoom (`Fit` / `100%` / `±`)**, **error handling**, dan **theme sync** (`Ctrl+,`).

## 1. Flowchart Arsitektur karsabase (Medium-Complex, Lebar)

Cocok untuk menguji `Fit` vs `100%`, scroll horizontal, subgraph, dan `classDef`.

```mermaid
flowchart LR
    subgraph UI["Frontend (Svelte 5)"]
        direction TB
        Editor["BlockEditor"]
        CodeBlk["CodeBlock (16 langs)"]
        MmdBlk["MermaidBlock (Code | Split | Preview)"]
        Settings["Settings Modal (Ctrl+,)"]
    end

    subgraph Pipeline["Isolated Render Pipeline"]
        direction TB
        Queue["Render Queue"]
        Engine["Mermaid v13 (Static Hex SVG)"]
        Sanitize["DOMPurify (No foreignObject)"]
        Blob["Blob URL img + Zoom"]
        Keep["Keep Last Valid SVG + Error Bar"]
    end

    subgraph Core["Tauri v2 Backend (Rust)"]
        direction TB
        IPC["Tauri Commands"]
        DB[("SQLite (rusqlite)")]
        FTS[("FTS5 Search Index")]
    end

    Editor -->|"/code"| CodeBlk
    Editor -->|"/mermaid"| MmdBlk
    Editor -->|"debounce 300ms"| IPC
    Settings -.->|"codeTheme sync"| MmdBlk
    Settings -->|"persist prefs"| IPC

    MmdBlk -->|"debounce 260ms"| Queue
    Queue --> Engine
    Engine --> Check{"Valid syntax?"}
    Check -->|"Yes"| Sanitize
    Sanitize --> Blob
    Blob --> MmdBlk
    Check -->|"No"| Keep
    Keep --> MmdBlk

    IPC --> DB
    DB --> FTS
    FTS -->|"Ctrl+K results"| UI

    classDef accent fill:#262b40,stroke:#ff3670,stroke-width:1.5px,color:#f8f8f2
    classDef warn fill:#282230,stroke:#e0af68,stroke-width:1.5px,color:#f8f8f2
    class MmdBlk,Engine accent
    class Keep,Check warn
```

## 2. Sequence Diagram — Alur Simpan & Render (Vertikal)

Cocok untuk menguji `Split` berdampingan, `alt`/`loop`, dan `Note`.

```mermaid
sequenceDiagram
    autonumber
    participant User as User
    participant Mmd as MermaidBlock
    participant Q as Render Queue
    participant Safe as DOMPurify
    participant DB as SQLite (Rust)

    User->>Mmd: Edit source di mode Split
    Mmd-->>User: Syntax highlight instan
    Note over Mmd: Debounce 260ms sebelum render
    Mmd->>Q: Kirim source + active codeTheme
    alt Sintaks valid
        Q->>Safe: Static Hex SVG (tanpa foreignObject)
        Safe-->>Mmd: Sanitized SVG -> Blob URL
        Mmd-->>User: Update diagram tanpa kedip
    else Sintaks belum lengkap
        Q-->>Mmd: Error parse
        Mmd-->>User: Pertahankan SVG terakhir + error bar
    end
    par Simpan blok otomatis
        Mmd->>DB: save_blocks (debounce 300ms)
        DB-->>DB: Sinkronisasi FTS5
    end
```
