<script lang="ts">
  import { parseInlineMarkdown } from "$lib/domain/markdown";

  interface Props {
    text: string;
  }

  let { text }: Props = $props();
</script>

{#each parseInlineMarkdown(text) as tok}{#if tok.kind === "code"}<code class="inline-code">{tok.text}</code>{:else if tok.kind === "bold"}<strong>{tok.text}</strong>{:else if tok.kind === "italic"}<em>{tok.text}</em>{:else if tok.kind === "strike"}<s>{tok.text}</s>{:else}{tok.text}{/if}{/each}
