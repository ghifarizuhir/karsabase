import { invoke } from "@tauri-apps/api/core";
import type { ApiKeyRecord, CreateApiKeyInput, CreatedApiKey } from "../domain/types";
import { previewCreateApiKey, previewDeleteApiKey, previewListApiKeys, previewRevokeApiKey } from "../preview/apiKeys";
import { isTauriRuntime } from "./client";

export async function listApiKeys(): Promise<ApiKeyRecord[]> {
  if (isTauriRuntime()) {
    return await invoke<ApiKeyRecord[]>("list_api_keys_cmd");
  }
  return await previewListApiKeys();
}

export async function createApiKey(input: CreateApiKeyInput): Promise<CreatedApiKey> {
  if (isTauriRuntime()) {
    return await invoke<CreatedApiKey>("create_api_key_cmd", { input });
  }
  return await previewCreateApiKey(input);
}

export async function revokeApiKey(id: string): Promise<ApiKeyRecord> {
  if (isTauriRuntime()) {
    return await invoke<ApiKeyRecord>("revoke_api_key_cmd", { id });
  }
  return await previewRevokeApiKey(id);
}

export async function deleteApiKey(id: string): Promise<void> {
  if (isTauriRuntime()) {
    await invoke("delete_api_key_cmd", { id });
    return;
  }
  return await previewDeleteApiKey(id);
}
