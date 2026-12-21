import { checkForUpdate, openReleasePage } from "$lib/api/update";
import type { UpdateCheckResult } from "$lib/domain/types";
import { pushToast } from "./toasts.svelte";

export const updateState = $state<{ available: UpdateCheckResult | null }>({
  available: null,
});

/** Silent launch-time check: no-op when offline or GitHub is unreachable. */
export async function checkForAppUpdate() {
  try {
    const result = await checkForUpdate(false);
    if (result?.available && result.latest_version && result.release_url) {
      updateState.available = result;
    }
  } catch {
    // Offline or GitHub unreachable: stay quiet and retry on a later launch.
  }
}

export async function openUpdateReleaseUrl() {
  const url = updateState.available?.release_url;
  if (!url) return;
  try {
    await openReleasePage(url);
  } catch {
    pushToast(
      "Could not open the release page. Visit github.com/ghifarizuhir/karsabase/releases",
      { tone: "danger" }
    );
  }
}
