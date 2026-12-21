import { onDestroy, onMount } from "svelte";
import { getCurrentWindow } from "@tauri-apps/api/window";

/**
 * Shared window-control state for the custom titlebar (main window + Settings).
 * Tracks maximize state, resize events, and exposes minimize / toggle / close.
 * Must be called synchronously during component initialization.
 */
export function createWindowControls() {
  const isTauri =
    typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
  let isMaximized = $state(false);
  let unlistenResize: (() => void) | null = null;

  onMount(async () => {
    if (!isTauri) return;
    try {
      const appWindow = getCurrentWindow();
      isMaximized = await appWindow.isMaximized();
      unlistenResize = await appWindow.onResized(async () => {
        try {
          isMaximized = await appWindow.isMaximized();
        } catch {
          // ignore transient resize state error
        }
      });
    } catch {
      // ignore if window handle unavailable
    }
  });

  onDestroy(() => {
    unlistenResize?.();
  });

  async function minimize() {
    if (!isTauri) return;
    await getCurrentWindow().minimize();
  }

  async function toggleMaximize() {
    if (!isTauri) return;
    const appWindow = getCurrentWindow();
    await appWindow.toggleMaximize();
    isMaximized = await appWindow.isMaximized();
  }

  async function close() {
    if (!isTauri) return;
    await getCurrentWindow().close();
  }

  return {
    get isTauri() {
      return isTauri;
    },
    get isMaximized() {
      return isMaximized;
    },
    minimize,
    toggleMaximize,
    close,
  };
}

export type WindowControlsApi = ReturnType<typeof createWindowControls>;
