<script lang="ts">
  import Icon from "$lib/shared/Icon.svelte";
  import { getAttachmentPreview, openAttachment } from "$lib/api/attachments";

  export interface ImageBlockProps {
    attachmentId?: string;
    src?: string;
    alt?: string;
    fileName?: string;
  }

  interface Props {
    propsJson: string;
    caption: string;
    onCaptionChange: (nextCaption: string) => void;
    onReplace?: () => void;
    onDelete?: () => void;
  }

  let { propsJson, caption, onCaptionChange, onReplace, onDelete }: Props = $props();

  let imageProps = $derived.by<ImageBlockProps>(() => {
    try {
      const parsed = JSON.parse(propsJson || "{}");
      return parsed && typeof parsed === "object" ? (parsed as ImageBlockProps) : {};
    } catch {
      return {};
    }
  });

  let previewUrl = $state<string | null>(null);
  let loading = $state(false);
  let loadError = $state<string | null>(null);

  $effect(() => {
    const attId = imageProps.attachmentId?.trim();
    const rawSrc = imageProps.src?.trim();

    if (attId) {
      let cancelled = false;
      loading = true;
      loadError = null;
      void getAttachmentPreview(attId)
        .then((url) => {
          if (!cancelled) previewUrl = url;
        })
        .catch((err) => {
          if (!cancelled) {
            previewUrl = null;
            loadError = err instanceof Error ? err.message : String(err);
          }
        })
        .finally(() => {
          if (!cancelled) loading = false;
        });
      return () => {
        cancelled = true;
      };
    }

    if (rawSrc && /^https?:\/\//i.test(rawSrc)) {
      previewUrl = rawSrc;
      loadError = null;
      loading = false;
      return;
    }

    previewUrl = null;
    loading = false;
    loadError = rawSrc ? "Local image path is not attached." : "No image selected.";
  });

  async function handleOpen() {
    const attId = imageProps.attachmentId?.trim();
    if (!attId) return;
    try {
      await openAttachment(attId);
    } catch (err) {
      loadError = err instanceof Error ? err.message : String(err);
    }
  }
</script>

<figure class="image-block">
  <div class="image-frame">
    {#if loading}
      <div class="image-placeholder">Loading image...</div>
    {:else if previewUrl}
      <img
        src={previewUrl}
        alt={caption || imageProps.alt || imageProps.fileName || "Embedded image"}
        class="image-el"
        draggable="false"
        ondblclick={() => void handleOpen()}
      />
    {:else}
      <div class="image-placeholder error">
        <Icon name="alert-triangle" size={16} />
        <span>{loadError ?? "Could not load image"}</span>
      </div>
    {/if}

    <div class="image-toolbar">
      {#if imageProps.attachmentId}
        <button
          type="button"
          class="img-tool-btn"
          title="Open original file"
          onclick={() => void handleOpen()}
        >
          <Icon name="maximize" size={13} />
          <span>Open</span>
        </button>
      {/if}
      {#if onReplace}
        <button
          type="button"
          class="img-tool-btn"
          title="Replace image"
          onclick={onReplace}
        >
          <Icon name="upload" size={13} />
          <span>Replace</span>
        </button>
      {/if}
      {#if onDelete}
        <button
          type="button"
          class="img-tool-btn danger"
          title="Remove image"
          onclick={onDelete}
        >
          <Icon name="trash" size={13} />
        </button>
      {/if}
    </div>
  </div>

  <input
    type="text"
    class="image-caption"
    placeholder="Add a caption..."
    value={caption}
    oninput={(e) => onCaptionChange((e.currentTarget as HTMLInputElement).value)}
  />
</figure>

<style>
  .image-block {
    margin: 4px 0;
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .image-frame {
    position: relative;
    border-radius: var(--radius-md);
    border: 1px solid var(--border-subtle);
    background: var(--bg-card);
    overflow: hidden;
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 80px;
  }

  .image-el {
    display: block;
    max-width: 100%;
    max-height: 540px;
    width: auto;
    height: auto;
    object-fit: contain;
    user-select: none;
  }

  .image-placeholder {
    padding: 28px 18px;
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    color: var(--text-muted);
  }

  .image-placeholder.error {
    color: var(--text-secondary);
  }

  .image-toolbar {
    position: absolute;
    top: 8px;
    right: 8px;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 3px;
    border-radius: 8px;
    border: 1px solid var(--border-strong);
    background: color-mix(in srgb, var(--bg-frame) 88%, transparent);
    backdrop-filter: blur(8px);
    opacity: 0;
    transform: translateY(-2px);
    transition: opacity 0.14s ease, transform 0.14s ease;
  }

  .image-frame:hover .image-toolbar,
  .image-frame:focus-within .image-toolbar {
    opacity: 1;
    transform: translateY(0);
  }

  .img-tool-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 26px;
    padding: 0 8px;
    border-radius: 6px;
    font-size: 11.5px;
    font-weight: 500;
    color: var(--text-primary);
  }

  .img-tool-btn:hover {
    background: var(--bg-surface-hover);
  }

  .img-tool-btn.danger:hover {
    color: #ef4444;
  }

  .image-caption {
    width: 100%;
    background: transparent;
    border: 0;
    outline: none;
    text-align: center;
    font-size: 12.5px;
    color: var(--text-muted);
    padding: 2px 8px;
  }

  .image-caption:focus {
    color: var(--text-secondary);
  }

  .image-caption::placeholder {
    color: transparent;
  }

  .image-block:hover .image-caption::placeholder,
  .image-caption:focus::placeholder {
    color: var(--text-muted);
    opacity: 0.7;
  }
</style>
