import type { ApiKeyRecord, ApprovePairingInput, LocalApiStatus } from "../domain/types";
import { previewCreateApiKey } from "./apiKeys";

let previewLocalApiEnabled = false;

let previewLocalApiPort = 31019;

export async function previewGetLocalApiStatus(): Promise<LocalApiStatus> {
  return {
    enabled: previewLocalApiEnabled,
    port: previewLocalApiPort,
    address: `127.0.0.1:${previewLocalApiPort}`,
    pending_pairings: [],
  };
}

export async function previewSetLocalApiEnabled(
  enabled: boolean,
  port?: number
): Promise<LocalApiStatus> {
  previewLocalApiEnabled = enabled;
  if (port) previewLocalApiPort = port;
  return previewGetLocalApiStatus();
}

export async function previewApprovePairing(
  input: ApprovePairingInput
): Promise<ApiKeyRecord> {
  const created = await previewCreateApiKey({
    name: "Paired Agent",
    allowed_space_ids: input.allowed_space_ids,
    access: input.access,
    expires_in_days: input.expires_in_days,
  });
  return created.key;
}
