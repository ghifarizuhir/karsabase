import { invoke } from "@tauri-apps/api/core";
import type { UpdateCheckResult } from "../domain/types";
import { isTauriRuntime } from "./client";

export async function checkForUpdate(force = false): Promise<UpdateCheckResult | null> {
  if (!isTauriRuntime()) return null;
  return await invoke<UpdateCheckResult>("check_for_update_cmd", { force });
}

export async function openReleasePage(url: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("open_release_page_cmd", { url });
}
