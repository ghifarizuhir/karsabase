import { invoke } from "@tauri-apps/api/core";
import type { ApiKeyRecord, CreateApiKeyInput, CreatedApiKey } from "../domain/types";
import { isTauriRuntime } from "./client";

const loadApiKeys = () => import("../preview/apiKeys");

export async function listApiKeys(): Promise<ApiKeyRecord[]> {
  if (isTauriRuntime()) {
    return await invoke<ApiKeyRecord[]>("list_api_keys_cmd");
  }
  return await (await loadApiKeys()).previewListApiKeys();
}

export async function createApiKey(input: CreateApiKeyInput): Promise<CreatedApiKey> {
  if (isTauriRuntime()) {
    return await invoke<CreatedApiKey>("create_api_key_cmd", { input });
  }
  return await (await loadApiKeys()).previewCreateApiKey(input);
}

export async function revokeApiKey(id: string): Promise<ApiKeyRecord> {
  if (isTauriRuntime()) {
    return await invoke<ApiKeyRecord>("revoke_api_key_cmd", { id });
  }
  return await (await loadApiKeys()).previewRevokeApiKey(id);
}

export async function deleteApiKey(id: string): Promise<void> {
  if (isTauriRuntime()) {
    await invoke("delete_api_key_cmd", { id });
    return;
  }
  return await (await loadApiKeys()).previewDeleteApiKey(id);
}
