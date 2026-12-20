import type { CodeTheme } from "$lib/codeHighlight";
import type {
  MermaidCurve,
  MermaidLineHops,
  MermaidThemeMode,
} from "$lib/settings.svelte";

export interface MermaidRenderOptions {
  themeMode?: MermaidThemeMode;
  curve?: MermaidCurve;
  lineHops?: MermaidLineHops;
}

export interface MermaidThemeMeta {
  id: MermaidThemeMode;
  label: string;
  description: string;
  bg: string | null;
}

export const MERMAID_THEME_MODES: MermaidThemeMeta[] = [
  { id: "sync", label: "Match code theme", description: "Follows your active code theme", bg: null },
  { id: "neo-dark", label: "Neo Dark", description: "Clean, modern dark look", bg: "#14161b" },
  { id: "redux-dark-color", label: "Redux Dark", description: "Vibrant dark color palette", bg: "#14161d" },
  { id: "classic-dark", label: "Classic Dark", description: "Subtle classic dark tones", bg: "#16181c" },
  { id: "dark", label: "Mermaid Dark", description: "Standard dark theme", bg: "#1a1a1d" },
  { id: "forest", label: "Forest", description: "Light green theme", bg: "#f6faf5" },
  { id: "neutral", label: "Neutral", description: "Light minimal theme for printing", bg: "#f8fafc" },
];

export const MERMAID_CURVES: Array<{ id: MermaidCurve; label: string }> = [
  { id: "rounded", label: "Rounded" },
  { id: "basis", label: "Smooth" },
  { id: "linear", label: "Linear" },
  { id: "step", label: "Step" },
];

export const MERMAID_LINE_HOPS: Array<{ id: MermaidLineHops; label: string }> = [
  { id: false, label: "Plain" },
  { id: "arc", label: "Arc hops" },
  { id: "gap", label: "Gap" },
];

export interface MermaidRenderResult {
  blobUrl: string;
  svg: string;
  width: number;
  height: number;
  diagramType: string;
}

interface ThemePalette {
  bg: string;
  surface: string;
  surfaceAlt: string;
  clusterBg: string;
  fg: string;
  muted: string;
  border: string;
  accent: string;
  accent2: string;
  accent3: string;
  accent4: string;
  accent5: string;
  accent6: string;
  line: string;
  noteBg: string;
  noteBorder: string;
}

const THEME_PALETTES: Record<CodeTheme, ThemePalette> = {
  "tokyo-night": {
    bg: "#141620",
    surface: "#1f2335",
    surfaceAlt: "#262b40",
    clusterBg: "#181b28",
    fg: "#c8d3f5",
    muted: "#7b86ad",
    border: "#414c70",
    accent: "#7aa2f7",
    accent2: "#bb9af7",
    accent3: "#9ece6a",
    accent4: "#ff9e64",
    accent5: "#2ac3de",
    accent6: "#f7768e",
    line: "#6f80b3",
    noteBg: "#282230",
    noteBorder: "#e0af68",
  },
  "one-dark": {
    bg: "#1e2127",
    surface: "#282c34",
    surfaceAlt: "#313640",
    clusterBg: "#22262e",
    fg: "#abb2bf",
    muted: "#6c7380",
    border: "#4b5263",
    accent: "#61afef",
    accent2: "#c678dd",
    accent3: "#98c379",
    accent4: "#d19a66",
    accent5: "#56b6c2",
    accent6: "#e06c75",
    line: "#7c8596",
    noteBg: "#2f2c24",
    noteBorder: "#e5c07b",
  },
  "github-dark": {
    bg: "#12161c",
    surface: "#1d242e",
    surfaceAlt: "#252e3b",
    clusterBg: "#161b22",
    fg: "#e6edf3",
    muted: "#8b949e",
    border: "#3b4654",
    accent: "#58a6ff",
    accent2: "#d2a8ff",
    accent3: "#7ee787",
    accent4: "#ffa657",
    accent5: "#79c0ff",
    accent6: "#ff7b72",
    line: "#6e7c8c",
    noteBg: "#26231a",
    noteBorder: "#d29922",
  },
  monokai: {
    bg: "#1d1c19",
    surface: "#2a2824",
    surfaceAlt: "#34312c",
    clusterBg: "#22201d",
    fg: "#f8f8f2",
    muted: "#88846f",
    border: "#524e44",
    accent: "#66d9ef",
    accent2: "#ae81ff",
    accent3: "#a6e22e",
    accent4: "#fd971f",
    accent5: "#e6db74",
    accent6: "#f92672",
    line: "#8c8773",
    noteBg: "#312d21",
    noteBorder: "#e6db74",
  },
  gruvbox: {
    bg: "#1d1b19",
    surface: "#2b2723",
    surfaceAlt: "#36312c",
    clusterBg: "#23201d",
    fg: "#ebdbb2",
    muted: "#928374",
    border: "#574f47",
    accent: "#83a598",
    accent2: "#d3869b",
    accent3: "#b8bb26",
    accent4: "#fe8019",
    accent5: "#8ec07c",
    accent6: "#fb4934",
    line: "#928374",
    noteBg: "#332a1d",
    noteBorder: "#fabd2f",
  },
};

export const DEFAULT_MERMAID_STARTER = `flowchart LR
    A[Write Markdown] --> B{Code fence}
    B -->|mermaid| C[Isolated SVG]
    B -->|other| D[Syntax Highlight]`;

const DIAGRAM_LABELS: Array<[RegExp, string]> = [
  [/^(?:flowchart|graph)\b/i, "Flowchart"],
  [/^sequenceDiagram\b/i, "Sequence"],
  [/^classDiagram\b/i, "Class"],
  [/^stateDiagram(?:-v2)?\b/i, "State"],
  [/^erDiagram\b/i, "ER"],
  [/^gantt\b/i, "Gantt"],
  [/^pie\b/i, "Pie"],
  [/^gitGraph\b/i, "Git Graph"],
  [/^mindmap\b/i, "Mindmap"],
  [/^timeline\b/i, "Timeline"],
  [/^journey\b/i, "Journey"],
  [/^quadrantChart\b/i, "Quadrant"],
  [/^kanban\b/i, "Kanban"],
  [/^architecture(?:-beta)?\b/i, "Architecture"],
  [/^block(?:-beta)?\b/i, "Block"],
  [/^sankey(?:-beta)?\b/i, "Sankey"],
  [/^xychart(?:-beta)?\b/i, "XY Chart"],
  [/^packet(?:-beta)?\b/i, "Packet"],
  [/^requirementDiagram\b/i, "Requirement"],
  [/^venn(?:-beta)?\b/i, "Venn"],
  [/^ishikawa(?:-beta)?\b/i, "Ishikawa"],
  [/^C4(?:Context|Container|Component|Dynamic|Deployment)\b/i, "C4"],
  [/^radar(?:-beta)?\b/i, "Radar"],
  [/^treemap(?:-beta)?\b/i, "Treemap"],
  [/^treeview\b/i, "Treeview"],
  [/^zenuml\b/i, "ZenUML"],
  [/^usecase\b/i, "Use Case"],
  [/^wardley(?:-beta)?\b/i, "Wardley"],
  [/^agentflow\b/i, "Agent Flow"],
  [/^cynefin\b/i, "Cynefin"],
  [/^eventmodeling\b/i, "Event Modeling"],
  [/^railroad\b/i, "Railroad"],
  [/^json\b/i, "JSON"],
];

export function detectMermaidDiagramType(source: string): string {
  const lines = source.split(/\r?\n/);
  let i = 0;

  // Skip leading blank lines
  while (i < lines.length && lines[i].trim() === "") i++;

  // Skip optional YAML frontmatter block
  if (i < lines.length && lines[i].trim() === "---") {
    i++;
    while (i < lines.length && lines[i].trim() !== "---") i++;
    if (i < lines.length) i++;
  }

  // Skip comments and %%{init:...}%% directives
  while (i < lines.length) {
    const t = lines[i].trim();
    if (!t || t.startsWith("%%")) {
      i++;
      continue;
    }
    break;
  }

  const head = lines[i]?.trim() ?? "";
  for (const [pattern, label] of DIAGRAM_LABELS) {
    if (pattern.test(head)) return label;
  }
  return "Diagram";
}

function buildThemeVariables(theme: CodeTheme): Record<string, string | boolean> {
  const p = THEME_PALETTES[theme] ?? THEME_PALETTES["tokyo-night"];
  return {
    darkMode: true,
    background: p.bg,
    fontFamily: '"Segoe UI", Inter, system-ui, -apple-system, sans-serif',
    fontSize: "14px",
    primaryColor: p.surface,
    primaryTextColor: p.fg,
    primaryBorderColor: p.accent,
    secondaryColor: p.surfaceAlt,
    secondaryTextColor: p.fg,
    secondaryBorderColor: p.accent2,
    tertiaryColor: p.clusterBg,
    tertiaryTextColor: p.fg,
    tertiaryBorderColor: p.border,
    mainBkg: p.surface,
    nodeBkg: p.surface,
    nodeBorder: p.accent,
    nodeTextColor: p.fg,
    clusterBkg: p.clusterBg,
    clusterBorder: p.border,
    titleColor: p.fg,
    lineColor: p.line,
    textColor: p.fg,
    edgeLabelBackground: p.bg,
    // Sequence diagrams
    actorBkg: p.surface,
    actorBorder: p.accent,
    actorTextColor: p.fg,
    actorLineColor: p.border,
    signalColor: p.line,
    signalTextColor: p.fg,
    labelBoxBkgColor: p.surfaceAlt,
    labelBoxBorderColor: p.border,
    labelTextColor: p.fg,
    loopTextColor: p.fg,
    noteBkgColor: p.noteBg,
    noteBorderColor: p.noteBorder,
    noteTextColor: p.fg,
    activationBkgColor: p.surfaceAlt,
    activationBorderColor: p.accent2,
    sequenceNumberColor: p.bg,
    // State / Class / ER
    labelColor: p.fg,
    altBackground: p.surfaceAlt,
    classText: p.fg,
    relationLabelColor: p.fg,
    relationLabelBackground: p.bg,
    attributeBackgroundColorOdd: p.surface,
    attributeBackgroundColorEven: p.clusterBg,
    // Gantt
    sectionBkgColor: p.clusterBg,
    altSectionBkgColor: p.bg,
    gridColor: p.border,
    todayLineColor: p.accent6,
    taskBkgColor: p.surfaceAlt,
    taskBorderColor: p.accent,
    taskTextColor: p.fg,
    taskTextLightColor: p.fg,
    taskTextDarkColor: p.bg,
    taskTextOutsideColor: p.fg,
    activeTaskBkgColor: p.surface,
    activeTaskBorderColor: p.accent2,
    doneTaskBkgColor: p.clusterBg,
    doneTaskBorderColor: p.accent3,
    critBkgColor: p.noteBg,
    critBorderColor: p.accent6,
    // Pie
    pie1: p.accent,
    pie2: p.accent2,
    pie3: p.accent3,
    pie4: p.accent4,
    pie5: p.accent5,
    pie6: p.accent6,
    pieTitleTextColor: p.fg,
    pieSectionTextColor: p.bg,
    pieLegendTextColor: p.fg,
    pieStrokeColor: p.bg,
    pieOuterStrokeColor: p.border,
    // Git Graph
    git0: p.accent,
    git1: p.accent2,
    git2: p.accent3,
    git3: p.accent4,
    gitBranchLabel0: p.bg,
    gitBranchLabel1: p.bg,
    gitBranchLabel2: p.bg,
    gitBranchLabel3: p.bg,
    commitLabelColor: p.fg,
    commitLabelBackground: p.surfaceAlt,
    tagLabelColor: p.fg,
    tagLabelBackground: p.surface,
    tagLabelBorder: p.border,
  };
}

export function getMermaidCanvasBg(
  theme: CodeTheme,
  themeMode: MermaidThemeMode = "sync"
): string {
  if (themeMode !== "sync") {
    const meta = MERMAID_THEME_MODES.find((m) => m.id === themeMode);
    if (meta?.bg) return meta.bg;
  }
  return (THEME_PALETTES[theme] ?? THEME_PALETTES["tokyo-night"]).bg;
}

type MermaidModule = typeof import("mermaid").default;
type DOMPurifyModule = typeof import("dompurify").default;

let depsPromise: Promise<{ mermaid: MermaidModule; DOMPurify: DOMPurifyModule }> | null =
  null;
let renderSeq = 0;
let renderQueue: Promise<unknown> = Promise.resolve();

function loadDeps() {
  if (!depsPromise) {
    depsPromise = Promise.all([import("mermaid"), import("dompurify")]).then(
      ([mermaidMod, purifyMod]) => ({
        mermaid: mermaidMod.default,
        DOMPurify: purifyMod.default,
      })
    );
  }
  return depsPromise;
}

function normalizeAndMeasureSvg(rawSvg: string): {
  svg: string;
  width: number;
  height: number;
} {
  const parser = new DOMParser();
  const doc = parser.parseFromString(rawSvg, "image/svg+xml");
  const svgEl = doc.documentElement;

  if (!svgEl || svgEl.nodeName.toLowerCase() !== "svg") {
    throw new Error("Invalid SVG output from Mermaid.");
  }

  if (!svgEl.getAttribute("xmlns")) {
    svgEl.setAttribute("xmlns", "http://www.w3.org/2000/svg");
  }
  if (!svgEl.getAttribute("xmlns:xlink")) {
    svgEl.setAttribute("xmlns:xlink", "http://www.w3.org/1999/xlink");
  }

  let width = 0;
  let height = 0;
  const viewBox = svgEl.getAttribute("viewBox");
  if (viewBox) {
    const parts = viewBox
      .trim()
      .split(/[\s,]+/)
      .map((n) => Number.parseFloat(n));
    if (parts.length === 4 && parts.every((n) => Number.isFinite(n))) {
      width = Math.max(1, Math.ceil(parts[2]));
      height = Math.max(1, Math.ceil(parts[3]));
    }
  }

  if (!width || !height) {
    const attrW = Number.parseFloat(svgEl.getAttribute("width") ?? "");
    const attrH = Number.parseFloat(svgEl.getAttribute("height") ?? "");
    if (Number.isFinite(attrW) && attrW > 0 && !svgEl.getAttribute("width")?.includes("%")) {
      width = Math.ceil(attrW);
    }
    if (Number.isFinite(attrH) && attrH > 0 && !svgEl.getAttribute("height")?.includes("%")) {
      height = Math.ceil(attrH);
    }
  }

  if (!width) width = 640;
  if (!height) height = 360;

  // Set explicit pixel dimensions so <img> Blob rendering and PNG canvas export
  // always preserve crisp natural proportions without collapsing to 0x0.
  svgEl.setAttribute("width", String(width));
  svgEl.setAttribute("height", String(height));
  svgEl.removeAttribute("style");

  const serialized = new XMLSerializer().serializeToString(svgEl);
  return { svg: serialized, width, height };
}

function cleanErrorMessage(err: unknown): string {
  const raw =
    err instanceof Error
      ? err.message
      : typeof err === "string"
        ? err
        : "Failed to parse Mermaid diagram.";
  const firstLine = raw
    .split(/\r?\n/)
    .map((l) => l.trim())
    .find(Boolean);
  if (!firstLine) return "Invalid Mermaid syntax.";
  return firstLine.length > 180 ? `${firstLine.slice(0, 177)}...` : firstLine;
}

/**
 * Renders Mermaid source into an isolated Blob URL (`image/svg+xml`).
 *
 * Security & PNG-export guarantees:
 * - `securityLevel: "strict"` blocks click callbacks & executable links.
 * - `htmlLabels: false` forces pure SVG `<text>`/`<tspan>` (no `<foreignObject>`),
 *   so diagrams render inside `<img>` without tainting HTML5 `<canvas>` during PNG export.
 * - Output is sanitized via DOMPurify before serialization into a Blob URL.
 * - Renders are serialized through a queue because Mermaid mutates global config on `initialize()`.
 */
export function renderMermaidIsolated(
  source: string,
  theme: CodeTheme,
  options: MermaidRenderOptions = {}
): Promise<MermaidRenderResult> {
  const trimmed = source.trim();
  const diagramType = detectMermaidDiagramType(trimmed);
  const themeMode = options.themeMode ?? "sync";
  const curve = options.curve ?? "rounded";
  const lineHops = options.lineHops ?? "arc";

  const job = async (): Promise<MermaidRenderResult> => {
    const { mermaid, DOMPurify } = await loadDeps();

    const baseConfig = {
      startOnLoad: false,
      securityLevel: "strict" as const,
      suppressErrorRendering: true,
      output: {
        cssVariables: false,
      },
      curve,
      lineHops,
      flowchart: {
        useMaxWidth: false,
        curve,
      },
      sequence: {
        useMaxWidth: false,
      },
      state: {
        useMaxWidth: false,
      },
      er: {
        useMaxWidth: false,
      },
      gantt: {
        useMaxWidth: false,
      },
      gitGraph: {
        useMaxWidth: false,
      },
    };

    if (themeMode === "sync") {
      mermaid.initialize({
        ...baseConfig,
        theme: "base",
        themeVariables: buildThemeVariables(theme),
      });
    } else {
      mermaid.initialize({
        ...baseConfig,
        theme: themeMode,
      });
    }

    const renderId = `karsabase-mmd-${++renderSeq}`;
    let rawSvg: string;
    try {
      const rendered = await mermaid.render(renderId, trimmed);
      rawSvg = rendered.svg;
    } catch (err) {
      throw new Error(cleanErrorMessage(err));
    } finally {
      // Defensive cleanup if Mermaid leaves any temporary container in DOM
      document.getElementById(`d${renderId}`)?.remove();
    }

    const sanitizedSvg = DOMPurify.sanitize(rawSvg, {
      USE_PROFILES: { svg: true, svgFilters: true },
      FORBID_TAGS: ["foreignObject", "script", "iframe", "object", "embed", "style"],
    });

    const { svg, width, height } = normalizeAndMeasureSvg(sanitizedSvg);
    const blob = new Blob([svg], { type: "image/svg+xml;charset=utf-8" });
    const blobUrl = URL.createObjectURL(blob);

    return {
      blobUrl,
      svg,
      width,
      height,
      diagramType,
    };
  };

  const resultPromise = renderQueue.then(job, job);
  // Keep queue alive even when an individual diagram has a syntax error
  renderQueue = resultPromise.then(
    () => undefined,
    () => undefined
  );
  return resultPromise;
}

export function buildMermaidFileName(
  title: string,
  diagramType: string,
  ext: "svg" | "png"
): string {
  const base = (title.trim() || `mermaid-${diagramType}`)
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
  return `${base || "mermaid-diagram"}.${ext}`;
}

function triggerBlobDownload(blob: Blob, filename: string) {
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  a.style.display = "none";
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  // Allow the WebView download manager to read the object URL before revoking
  setTimeout(() => URL.revokeObjectURL(url), 1500);
}

export function downloadMermaidSvg(
  result: MermaidRenderResult,
  title: string
): string {
  const filename = buildMermaidFileName(title, result.diagramType, "svg");
  const blob = new Blob([result.svg], { type: "image/svg+xml;charset=utf-8" });
  triggerBlobDownload(blob, filename);
  return filename;
}

export async function copyMermaidSvg(result: MermaidRenderResult): Promise<void> {
  try {
    await navigator.clipboard.writeText(result.svg);
  } catch {
    const helper = document.createElement("textarea");
    helper.value = result.svg;
    helper.style.position = "fixed";
    helper.style.opacity = "0";
    document.body.appendChild(helper);
    helper.select();
    document.execCommand("copy");
    document.body.removeChild(helper);
  }
}

export interface PngExportOptions {
  scale?: number;
  background?: string | null;
  padding?: number;
}

export async function renderMermaidPngBlob(
  result: MermaidRenderResult,
  options: PngExportOptions = {}
): Promise<Blob> {
  const scale = Math.min(4, Math.max(1, options.scale ?? 2));
  const padding = Math.max(0, options.padding ?? 24);
  const background = options.background ?? null;

  const logicalW = Math.max(1, result.width + padding * 2);
  const logicalH = Math.max(1, result.height + padding * 2);

  // Use a fresh Blob URL so export never races with URL revocation in UI state
  const svgBlob = new Blob([result.svg], {
    type: "image/svg+xml;charset=utf-8",
  });
  const svgUrl = URL.createObjectURL(svgBlob);

  try {
    const img = await new Promise<HTMLImageElement>((resolve, reject) => {
      const el = new Image();
      el.onload = () => resolve(el);
      el.onerror = () =>
        reject(new Error("Failed to rasterize SVG diagram to PNG."));
      el.src = svgUrl;
    });

    const canvas = document.createElement("canvas");
    canvas.width = Math.round(logicalW * scale);
    canvas.height = Math.round(logicalH * scale);

    const ctx = canvas.getContext("2d");
    if (!ctx) {
      throw new Error("Could not initialize 2D canvas context.");
    }

    ctx.scale(scale, scale);
    if (background) {
      ctx.fillStyle = background;
      ctx.fillRect(0, 0, logicalW, logicalH);
    }
    ctx.drawImage(img, padding, padding, result.width, result.height);

    const pngBlob = await new Promise<Blob>((resolve, reject) => {
      canvas.toBlob((blob) => {
        if (blob) resolve(blob);
        else reject(new Error("Failed to encode PNG image."));
      }, "image/png");
    });

    return pngBlob;
  } finally {
    URL.revokeObjectURL(svgUrl);
  }
}

export async function downloadMermaidPng(
  result: MermaidRenderResult,
  title: string,
  options: PngExportOptions = {}
): Promise<string> {
  const filename = buildMermaidFileName(title, result.diagramType, "png");
  const pngBlob = await renderMermaidPngBlob(result, options);
  triggerBlobDownload(pngBlob, filename);
  return filename;
}

export async function copyMermaidPng(
  result: MermaidRenderResult,
  options: PngExportOptions = {}
): Promise<void> {
  if (
    typeof ClipboardItem === "undefined" ||
    !navigator.clipboard ||
    typeof navigator.clipboard.write !== "function"
  ) {
    throw new Error("PNG clipboard copy is not supported in this runtime.");
  }
  const pngBlob = await renderMermaidPngBlob(result, options);
  await navigator.clipboard.write([
    new ClipboardItem({ "image/png": pngBlob }),
  ]);
}
