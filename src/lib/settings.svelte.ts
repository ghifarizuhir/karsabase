import { getSetting, setSetting } from "$lib/api/settings";

export type ThemeMode = "dark" | "light" | "system";
export type ResolvedTheme = "dark" | "light";
export const THEME_MODES: { id: ThemeMode; label: string; desc: string }[] = [
  { id: "dark", label: "Dark", desc: "Easy on the eyes in low light" },
  { id: "light", label: "Light", desc: "Clean and bright for daytime use" },
  { id: "system", label: "System", desc: "Matches your device theme" },
];

export interface AppSettings {
  themeMode: ThemeMode;
  profileName: string;
  profileEmail: string;
  mermaidSplitPct: number;
}

export const DEFAULT_SETTINGS: AppSettings = {
  themeMode: "dark",
  profileName: "Local User",
  profileEmail: "",
  mermaidSplitPct: 38,
};

const DB_KEY = "app_settings";
const CACHE_KEY = "karsabase.settings.v1";
const VALID_THEME_MODES = new Set<string>(["dark", "light", "system"]);

function clampSplitPct(v: unknown): number {
  if (typeof v !== "number" || !Number.isFinite(v)) {
    return DEFAULT_SETTINGS.mermaidSplitPct;
  }
  return Math.min(74, Math.max(22, Math.round(v * 10) / 10));
}

function normalizeSettings(raw: Partial<Record<string, unknown>>): AppSettings {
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
