import { invoke } from "@tauri-apps/api/core";
import { isTauriRuntime } from "./client";

const loadSettings = () => import("../preview/settings");

export async function getSetting(key: string): Promise<string | null> {
  if (isTauriRuntime()) {
    return await invoke<string | null>("get_setting_cmd", { key });
  }
  return await (await loadSettings()).previewGetSetting(key);
}

export async function setSetting(key: string, valueJson: string): Promise<void> {
  if (isTauriRuntime()) {
    await invoke("set_setting_cmd", { key, valueJson });
    return;
  }
  return await (await loadSettings()).previewSetSetting(key, valueJson);
}

export async function getDbDataVersion(): Promise<number | null> {
  if (!isTauriRuntime()) return null;
  return await invoke<number>("get_db_data_version_cmd");
}
