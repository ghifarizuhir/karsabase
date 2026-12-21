import type { ApiKeyRecord, CreateApiKeyInput, CreatedApiKey } from "../domain/types";

export const PREVIEW_API_KEYS: ApiKeyRecord[] = [];

export async function previewListApiKeys(): Promise<ApiKeyRecord[]> {
  return [...PREVIEW_API_KEYS];
}

export async function previewCreateApiKey(input: CreateApiKeyInput): Promise<CreatedApiKey> {
  const now = Math.floor(Date.now() / 1000);
  const rand = crypto.randomUUID().replace(/-/g, "");
  const plaintext = `krt_${rand}${rand.slice(0, 16)}`;
  const rec: ApiKeyRecord = {
    id: crypto.randomUUID(),
    name: input.name.trim(),
    key_prefix: `${plaintext.slice(0, 7)}...${plaintext.slice(-4)}`,
    allowed_space_ids: input.allowed_space_ids.includes("*")
      ? ["*"]
      : [...input.allowed_space_ids],
    access: input.access,
    expires_at: input.expires_in_days ? now + input.expires_in_days * 86400 : null,
    last_used_at: null,
    revoked_at: null,
    created_at: now,
  };
  PREVIEW_API_KEYS.unshift(rec);
  return { key: rec, plaintext_key: plaintext };
}

export async function previewRevokeApiKey(id: string): Promise<ApiKeyRecord> {
  const found = PREVIEW_API_KEYS.find((k) => k.id === id);
  if (!found) throw new Error("API key not found");
  found.revoked_at = Math.floor(Date.now() / 1000);
  return { ...found };
}

export async function previewDeleteApiKey(id: string): Promise<void> {
  const idx = PREVIEW_API_KEYS.findIndex((k) => k.id === id);
  if (idx >= 0) PREVIEW_API_KEYS.splice(idx, 1);
}
