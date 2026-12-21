<script lang="ts" module>
  export interface ToastItem {
    id: string;
    message: string;
    tone?: "default" | "success" | "danger";
    actionLabel?: string;
    onAction?: () => void | Promise<void>;
  }
</script>

<script lang="ts">
  import { fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import Icon from "$lib/shared/Icon.svelte";

  interface Props {
    toasts: ToastItem[];
    onDismiss: (id: string) => void;
  }

  let { toasts, onDismiss }: Props = $props();

  async function runAction(toast: ToastItem) {
    onDismiss(toast.id);
    if (toast.onAction) {
      await toast.onAction();
    }
  }
</script>

{#if toasts.length > 0}
  <div class="toast-stack" role="status" aria-live="polite">
    {#each toasts as toast (toast.id)}
      <div
        class="toast-item"
        class:success={toast.tone === "success"}
        class:danger={toast.tone === "danger"}
        in:fly={{ y: 12, duration: 180, easing: cubicOut }}
        out:fly={{ y: 8, opacity: 0, duration: 140, easing: cubicOut }}
      >
        <span class="toast-dot" aria-hidden="true"></span>
        <span class="toast-msg">{toast.message}</span>
        {#if toast.actionLabel && toast.onAction}
          <button
            type="button"
            class="toast-action"
            onclick={() => void runAction(toast)}
          >
            {toast.actionLabel}
          </button>
        {/if}
        <button
          type="button"
          class="toast-close"
          aria-label="Dismiss notification"
          onclick={() => onDismiss(toast.id)}
        >
          <Icon name="x" size={12} />
        </button>
      </div>
    {/each}
  </div>
{/if}

<style>
  .toast-stack {
    position: fixed;
    right: 18px;
    bottom: 18px;
    z-index: 120;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 8px;
    pointer-events: none;
  }

  .toast-item {
    pointer-events: auto;
    display: inline-flex;
    align-items: center;
    gap: 9px;
    max-width: min(380px, calc(100vw - 36px));
    padding: 9px 12px;
    border-radius: 10px;
    background: rgba(30, 30, 32, 0.96);
    border: 1px solid var(--border-strong);
    box-shadow:
      0 14px 36px rgba(0, 0, 0, 0.55),
      0 0 0 1px rgba(var(--ink-rgb), 0.03);
    backdrop-filter: blur(8px);
    color: var(--text-primary);
    font-size: 13px;
    line-height: 1.35;
  }

  .toast-dot {
    width: 6px;
    height: 6px;
    border-radius: 999px;
    flex-shrink: 0;
    background: var(--accent-blue);
  }

  .toast-item.success .toast-dot {
    background: var(--accent-green);
  }

  .toast-item.danger .toast-dot {
    background: #f87171;
  }

  .toast-msg {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .toast-action {
    padding: 3px 8px;
    border-radius: 6px;
    font-size: 12px;
    font-weight: 600;
    color: #93c5fd;
    background: rgba(59, 130, 246, 0.14);
    border: 1px solid rgba(59, 130, 246, 0.28);
    flex-shrink: 0;
  }

  .toast-action:hover {
    background: rgba(59, 130, 246, 0.24);
    color: #bfdbfe;
  }

  .toast-close {
    width: 20px;
    height: 20px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 5px;
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .toast-close:hover {
    background: rgba(var(--ink-rgb), 0.08);
    color: var(--text-primary);
  }
</style>
