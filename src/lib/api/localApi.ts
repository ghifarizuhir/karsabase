import { invoke } from "@tauri-apps/api/core";
import type { ApiKeyRecord, ApprovePairingInput, LocalApiDataChangedPayload, LocalApiStatus, PendingPairingView } from "../domain/types";
import { isTauriRuntime } from "./client";

const loadLocalApi = () => import("../preview/localApi");

export async function getLocalApiStatus(): Promise<LocalApiStatus> {
  if (isTauriRuntime()) {
    return await invoke<LocalApiStatus>("get_local_api_status_cmd");
  }
  return await (await loadLocalApi()).previewGetLocalApiStatus();
}

export async function setLocalApiEnabled(
  enabled: boolean,
  port?: number
): Promise<LocalApiStatus> {
  if (isTauriRuntime()) {
    return await invoke<LocalApiStatus>("set_local_api_enabled_cmd", {
      enabled,
      port: port ?? null,
    });
  }
  return await (await loadLocalApi()).previewSetLocalApiEnabled(enabled, port);
}

export async function approvePairing(
  input: ApprovePairingInput
): Promise<ApiKeyRecord> {
  if (isTauriRuntime()) {
    return await invoke<ApiKeyRecord>("approve_pairing_cmd", { input });
  }
  return await (await loadLocalApi()).previewApprovePairing(input);
}

export async function rejectPairing(requestId: string): Promise<void> {
  if (isTauriRuntime()) {
    await invoke("reject_pairing_cmd", { requestId });
  }
}

export async function listenPairingRequested(
  handler: (pairing: PendingPairingView) => void
): Promise<() => void> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  const { listen } = await import("@tauri-apps/api/event");
  const unlisten = await listen<PendingPairingView>(
    "local-api-pairing-requested",
    (event) => handler(event.payload)
  );
  return unlisten;
}

export async function listenLocalApiDataChanged(
  handler: (payload: LocalApiDataChangedPayload) => void
): Promise<() => void> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  const { listen } = await import("@tauri-apps/api/event");
  const unlisten = await listen<LocalApiDataChangedPayload>(
    "local-api-data-changed",
    (event) => handler(event.payload)
  );
  return unlisten;
}
