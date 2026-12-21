import { describe, expect, it } from "vitest";
import {
  buildMermaidFileName,
  DEFAULT_MERMAID_STARTER,
  detectMermaidDiagramType,
  getMermaidCanvasBg,
} from "./mermaid";

describe("mermaid helpers", () => {
  it("detects diagram types and skips frontmatter/comments/directives", () => {
    expect(detectMermaidDiagramType(DEFAULT_MERMAID_STARTER)).toBe("Flowchart");
    expect(detectMermaidDiagramType("graph TD\nA-->B")).toBe("Flowchart");
    expect(detectMermaidDiagramType("sequenceDiagram\nA->>B: hi")).toBe("Sequence");
    expect(detectMermaidDiagramType("classDiagram\nA <|-- B")).toBe("Class");
    expect(detectMermaidDiagramType("stateDiagram-v2\n[*] --> A")).toBe("State");
    expect(detectMermaidDiagramType("erDiagram\nA ||--o{ B : has")).toBe("ER");
    expect(detectMermaidDiagramType("gantt\ntitle X")).toBe("Gantt");
    expect(detectMermaidDiagramType("pie title X")).toBe("Pie");
    expect(detectMermaidDiagramType("mindmap\nroot")).toBe("Mindmap");
    expect(detectMermaidDiagramType("gitGraph\ncommit")).toBe("Git Graph");
    expect(
      detectMermaidDiagramType("\n\n---\ntitle: x\n---\n%%{init: {'theme':'dark'}}%%\n%% comment\nsequenceDiagram\nA->>B: hi")
    ).toBe("Sequence");
    expect(detectMermaidDiagramType("something unknown\nA-->B")).toBe("Diagram");
    expect(detectMermaidDiagramType("")).toBe("Diagram");
  });

  it("builds safe file names", () => {
    expect(buildMermaidFileName("My Diagram!", "Flowchart", "svg")).toBe("my-diagram.svg");
    expect(buildMermaidFileName("  ", "Flowchart", "png")).toBe("mermaid-flowchart.png");
    expect(buildMermaidFileName("!!!", "Sequence", "svg")).toBe("mermaid-diagram.svg");
  });

  it("exposes theme canvas backgrounds", () => {
    const dark = getMermaidCanvasBg("dark");
    const light = getMermaidCanvasBg("light");
    expect(dark).toMatch(/^#/);
    expect(light).toMatch(/^#/);
    expect(dark).not.toBe(light);
    expect(getMermaidCanvasBg()).toBe(dark);
  });
});
