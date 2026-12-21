import type { ToastItem } from "$lib/components/ToastHost.svelte";

export interface ToastOptions {
  tone?: "default" | "success" | "danger";
  actionLabel?: string;
  onAction?: () => void | Promise<void>;
  durationMs?: number;
}

export const toastState = $state<{ items: ToastItem[] }>({ items: [] });
const toastTimers = new Map<string, ReturnType<typeof setTimeout>>();

export function dismissToast(id: string) {
  const timer = toastTimers.get(id);
  if (timer) {
    clearTimeout(timer);
    toastTimers.delete(id);
  }
  toastState.items = toastState.items.filter((item) => item.id !== id);
}

/** Clears all pending dismissal timers (call on app teardown). */
export function disposeToasts() {
  for (const timer of toastTimers.values()) clearTimeout(timer);
  toastTimers.clear();
}

/** Shows a transient toast (keeps at most the 4 most recent ones). */
export function pushToast(message: string, opts?: ToastOptions) {
  const id = `toast-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`;
  const next: ToastItem = {
    id,
    message,
    tone: opts?.tone ?? "default",
    actionLabel: opts?.actionLabel,
    onAction: opts?.onAction,
  };
  toastState.items = [...toastState.items.slice(-3), next];
  const timer = setTimeout(() => {
    dismissToast(id);
  }, opts?.durationMs ?? 3200);
  toastTimers.set(id, timer);
}
