export async function previewGetSetting(key: string): Promise<string | null> {
  if (typeof window !== "undefined" && "localStorage" in window) {
    try {
      return window.localStorage.getItem(`karsabase.setting.${key}`);
    } catch {
      return null;
    }
  }
  return null;
}

export async function previewSetSetting(key: string, valueJson: string): Promise<void> {
  if (typeof window !== "undefined" && "localStorage" in window) {
    try {
      window.localStorage.setItem(`karsabase.setting.${key}`, valueJson);
    } catch {
      // ignore storage failures in preview mode
    }
  }
}
