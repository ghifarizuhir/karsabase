import {
  CODE_THEMES,
  CODE_VARIANTS,
  type CodeTheme,
  type CodeVariant,
} from "$lib/codeHighlight";
import { getSetting, setSetting } from "$lib/workspace";

export type ThemeMode = "dark" | "light" | "system";
export type ResolvedTheme = "dark" | "light";
export const THEME_MODES: { id: ThemeMode; label: string; desc: string }[] = [
  { id: "dark", label: "Dark", desc: "Easy on the eyes in low light" },
  { id: "light", label: "Light", desc: "Clean and bright for daytime use" },
  { id: "system", label: "System", desc: "Matches your device theme" },
];

export type CodeFontSize = 12 | 13 | 14;
export type MermaidThemeMode =
  | "sync"
  | "neo-dark"
  | "redux-dark-color"
  | "classic-dark"
  | "dark"
  | "forest"
  | "neutral";
export type MermaidCurve = "rounded" | "basis" | "linear" | "step";
export type MermaidLineHops = false | "arc" | "gap";
export type MermaidViewMode = "preview" | "split" | "code";

export interface AppSettings {
  themeMode: ThemeMode;
  profileName: string;
  profileEmail: string;
  codeTheme: CodeTheme;
  codeVariant: CodeVariant;
  codeLineNumbers: boolean;
  codeWrap: boolean;
  codeFontSize: CodeFontSize;
  mermaidThemeMode: MermaidThemeMode;
  mermaidCurve: MermaidCurve;
  mermaidLineHops: MermaidLineHops;
  mermaidDefaultView: MermaidViewMode;
  mermaidSplitPct: number;
}

export const DEFAULT_SETTINGS: AppSettings = {
  themeMode: "dark",
  profileName: "Local User",
  profileEmail: "",
  codeTheme: "tokyo-night",
  codeVariant: "editor",
  codeLineNumbers: true,
  codeWrap: false,
  codeFontSize: 13,
  mermaidThemeMode: "sync",
  mermaidCurve: "rounded",
  mermaidLineHops: "arc",
  mermaidDefaultView: "preview",
  mermaidSplitPct: 38,
};

const DB_KEY = "app_settings";
const CACHE_KEY = "karsabase.settings.v1";
const VALID_THEME_MODES = new Set<string>(["dark", "light", "system"]);
const VALID_THEMES = new Set<string>(CODE_THEMES.map((t) => t.id));
const VALID_VARIANTS = new Set<string>(CODE_VARIANTS.map((v) => v.id));
const VALID_FONT_SIZES = new Set<number>([12, 13, 14]);
const VALID_MMD_THEMES = new Set<string>([
  "sync",
  "neo-dark",
  "redux-dark-color",
  "classic-dark",
  "dark",
  "forest",
  "neutral",
]);
const VALID_MMD_CURVES = new Set<string>(["rounded", "basis", "linear", "step"]);
const VALID_MMD_VIEWS = new Set<string>(["preview", "split", "code"]);

function clampSplitPct(v: unknown): number {
  if (typeof v !== "number" || !Number.isFinite(v)) {
    return DEFAULT_SETTINGS.mermaidSplitPct;
  }
  return Math.min(74, Math.max(22, Math.round(v * 10) / 10));
}

function normalizeLineHops(v: unknown): MermaidLineHops {
  if (v === false || v === "arc" || v === "gap") return v;
  return DEFAULT_SETTINGS.mermaidLineHops;
}

function normalizeSettings(raw: Partial<Record<string, unknown>>): AppSettings {
  const rawVariant = raw.codeVariant ?? raw.defaultCodeVariant;
  const rawLineNums = raw.codeLineNumbers ?? raw.defaultCodeLineNumbers;
  const rawWrap = raw.codeWrap ?? raw.defaultCodeWrap;

  return {
    themeMode:
      typeof raw.themeMode === "string" && VALID_THEME_MODES.has(raw.themeMode)
        ? (raw.themeMode as ThemeMode)
        : DEFAULT_SETTINGS.themeMode,
    profileName:
      typeof raw.profileName === "string" && raw.profileName.trim()
        ? raw.profileName.trim()
        : DEFAULT_SETTINGS.profileName,
    profileEmail:
      typeof raw.profileEmail === "string"
        ? raw.profileEmail.trim()
        : DEFAULT_SETTINGS.profileEmail,
    codeTheme:
      typeof raw.codeTheme === "string" && VALID_THEMES.has(raw.codeTheme)
        ? (raw.codeTheme as CodeTheme)
        : DEFAULT_SETTINGS.codeTheme,
    codeVariant:
      typeof rawVariant === "string" && VALID_VARIANTS.has(rawVariant)
        ? (rawVariant as CodeVariant)
        : DEFAULT_SETTINGS.codeVariant,
    codeLineNumbers:
      typeof rawLineNums === "boolean"
        ? rawLineNums
        : DEFAULT_SETTINGS.codeLineNumbers,
    codeWrap:
      typeof rawWrap === "boolean" ? rawWrap : DEFAULT_SETTINGS.codeWrap,
    codeFontSize:
      typeof raw.codeFontSize === "number" &&
      VALID_FONT_SIZES.has(raw.codeFontSize)
        ? (raw.codeFontSize as CodeFontSize)
        : DEFAULT_SETTINGS.codeFontSize,
    mermaidThemeMode:
      typeof raw.mermaidThemeMode === "string" &&
      VALID_MMD_THEMES.has(raw.mermaidThemeMode)
        ? (raw.mermaidThemeMode as MermaidThemeMode)
        : DEFAULT_SETTINGS.mermaidThemeMode,
    mermaidCurve:
      typeof raw.mermaidCurve === "string" &&
      VALID_MMD_CURVES.has(raw.mermaidCurve)
        ? (raw.mermaidCurve as MermaidCurve)
        : DEFAULT_SETTINGS.mermaidCurve,
    mermaidLineHops: normalizeLineHops(raw.mermaidLineHops),
    mermaidDefaultView:
      typeof raw.mermaidDefaultView === "string" &&
      VALID_MMD_VIEWS.has(raw.mermaidDefaultView)
        ? (raw.mermaidDefaultView as MermaidViewMode)
        : DEFAULT_SETTINGS.mermaidDefaultView,
    mermaidSplitPct: clampSplitPct(raw.mermaidSplitPct),
  };
}

function readCache(): string | null {
  if (typeof window === "undefined" || !("localStorage" in window)) {
    return null;
  }
  try {
    return window.localStorage.getItem(CACHE_KEY);
  } catch {
    return null;
  }
}

function writeCache(value: AppSettings) {
  if (typeof window === "undefined" || !("localStorage" in window)) return;
  try {
    window.localStorage.setItem(CACHE_KEY, JSON.stringify(value));
  } catch {
    // ignore storage failures
  }
}

function parseSettingsJson(raw: string | null): AppSettings | null {
  if (!raw) return null;
  try {
    const parsed = JSON.parse(raw) as Partial<Record<string, unknown>>;
    if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
      return null;
    }
    return normalizeSettings(parsed);
  } catch {
    return null;
  }
}

function applyToState(next: AppSettings) {
  appSettings.themeMode = next.themeMode;
  appSettings.profileName = next.profileName;
  appSettings.profileEmail = next.profileEmail;
  appSettings.codeTheme = next.codeTheme;
  appSettings.codeVariant = next.codeVariant;
  appSettings.codeLineNumbers = next.codeLineNumbers;
  appSettings.codeWrap = next.codeWrap;
  appSettings.codeFontSize = next.codeFontSize;
  appSettings.mermaidThemeMode = next.mermaidThemeMode;
  appSettings.mermaidCurve = next.mermaidCurve;
  appSettings.mermaidLineHops = next.mermaidLineHops;
  appSettings.mermaidDefaultView = next.mermaidDefaultView;
  appSettings.mermaidSplitPct = next.mermaidSplitPct;
}

export const appSettings = $state<AppSettings>(
  parseSettingsJson(readCache()) ?? { ...DEFAULT_SETTINGS }
);

export const themeState = $state<{ resolved: ResolvedTheme }>({
  resolved: "dark",
});

function resolveThemeMode(mode: ThemeMode): ResolvedTheme {
  if (mode === "light" || mode === "dark") return mode;
  if (
    typeof window !== "undefined" &&
    typeof window.matchMedia === "function" &&
    window.matchMedia("(prefers-color-scheme: light)").matches
  ) {
    return "light";
  }
  return "dark";
}

export function applyThemeToDocument(mode: ThemeMode = appSettings.themeMode): ResolvedTheme {
  const resolved = resolveThemeMode(mode);
  themeState.resolved = resolved;
  if (typeof document !== "undefined") {
    document.documentElement.dataset.theme = resolved;
    document.documentElement.style.colorScheme = resolved;
  }
  return resolved;
}

let mediaListenerBound = false;
function bindSystemThemeListener() {
  if (
    mediaListenerBound ||
    typeof window === "undefined" ||
    typeof window.matchMedia !== "function"
  ) {
    return;
  }
  mediaListenerBound = true;
  const mq = window.matchMedia("(prefers-color-scheme: light)");
  const handler = () => {
    if (appSettings.themeMode === "system") {
      applyThemeToDocument("system");
    }
  };
  if (typeof mq.addEventListener === "function") {
    mq.addEventListener("change", handler);
  }
}

let initialized = false;

export async function initSettings(): Promise<void> {
  bindSystemThemeListener();
  applyThemeToDocument(appSettings.themeMode);
  if (initialized) return;
  initialized = true;
  try {
    const dbRaw = await getSetting(DB_KEY);
    const fromDb = parseSettingsJson(dbRaw);
    if (fromDb) {
      applyToState(fromDb);
      applyThemeToDocument(fromDb.themeMode);
      writeCache(fromDb);
      return;
    }
    // Migrate any pre-existing localStorage cache into SQLite on first run
    const cached = parseSettingsJson(readCache());
    if (cached) {
      applyToState(cached);
      applyThemeToDocument(cached.themeMode);
      await setSetting(DB_KEY, JSON.stringify(cached));
    }
  } catch {
    // keep cached / default settings if DB read fails
  }
}

function persistSettings() {
  const snapshot: AppSettings = { ...appSettings };
  writeCache(snapshot);
  void setSetting(DB_KEY, JSON.stringify(snapshot)).catch(() => {
    // ignore async write error in UI state
  });
}

export function updateSettings(patch: Partial<AppSettings>) {
  if (patch.themeMode !== undefined && VALID_THEME_MODES.has(patch.themeMode)) {
    appSettings.themeMode = patch.themeMode;
    applyThemeToDocument(patch.themeMode);
  }
  if (patch.profileName !== undefined) {
    appSettings.profileName = patch.profileName.trim() || DEFAULT_SETTINGS.profileName;
  }
  if (patch.profileEmail !== undefined) {
    appSettings.profileEmail = patch.profileEmail.trim();
  }
  if (patch.codeTheme !== undefined && VALID_THEMES.has(patch.codeTheme)) {
    appSettings.codeTheme = patch.codeTheme;
  }
  if (
    patch.codeVariant !== undefined &&
    VALID_VARIANTS.has(patch.codeVariant)
  ) {
    appSettings.codeVariant = patch.codeVariant;
  }
  if (patch.codeLineNumbers !== undefined) {
    appSettings.codeLineNumbers = patch.codeLineNumbers;
  }
  if (patch.codeWrap !== undefined) {
    appSettings.codeWrap = patch.codeWrap;
  }
  if (
    patch.codeFontSize !== undefined &&
    VALID_FONT_SIZES.has(patch.codeFontSize)
  ) {
    appSettings.codeFontSize = patch.codeFontSize;
  }
  if (
    patch.mermaidThemeMode !== undefined &&
    VALID_MMD_THEMES.has(patch.mermaidThemeMode)
  ) {
    appSettings.mermaidThemeMode = patch.mermaidThemeMode;
  }
  if (
    patch.mermaidCurve !== undefined &&
    VALID_MMD_CURVES.has(patch.mermaidCurve)
  ) {
    appSettings.mermaidCurve = patch.mermaidCurve;
  }
  if (patch.mermaidLineHops !== undefined) {
    appSettings.mermaidLineHops = normalizeLineHops(patch.mermaidLineHops);
  }
  if (
    patch.mermaidDefaultView !== undefined &&
    VALID_MMD_VIEWS.has(patch.mermaidDefaultView)
  ) {
    appSettings.mermaidDefaultView = patch.mermaidDefaultView;
  }
  if (patch.mermaidSplitPct !== undefined) {
    appSettings.mermaidSplitPct = clampSplitPct(patch.mermaidSplitPct);
  }
  persistSettings();
}

export function resetSettings() {
  applyToState(DEFAULT_SETTINGS);
  applyThemeToDocument(DEFAULT_SETTINGS.themeMode);
  persistSettings();
}
