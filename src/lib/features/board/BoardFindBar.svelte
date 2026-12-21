<script lang="ts">
  import { focusField } from "$lib/board/actions";

  interface Props {
    query?: string;
    matchCount: number;
    activeIndex: number;
    onQueryChange: () => void;
    onStep: (delta: number) => void;
    onClose: () => void;
  }

  let {
    query = $bindable(""),
    matchCount,
    activeIndex,
    onQueryChange,
    onStep,
    onClose,
  }: Props = $props();
</script>

<div class="find-bar" role="search" aria-label="Find on board">
  <input
    type="text"
    placeholder="Find on board…"
    bind:value={query}
    use:focusField
    oninput={onQueryChange}
    onkeydown={(e) => {
      e.stopPropagation();
      if (e.key === "Escape") {
        e.preventDefault();
        onClose();
      } else if (e.key === "Enter") {
        e.preventDefault();
        onStep(e.shiftKey ? -1 : 1);
      }
    }}
  />
  <span class="find-count">
    {query.trim() ? `${matchCount ? activeIndex + 1 : 0}/${matchCount}` : ""}
  </span>
  <button type="button" title="Previous match" aria-label="Previous match" disabled={matchCount === 0} onclick={() => onStep(-1)}>↑</button>
  <button type="button" title="Next match" aria-label="Next match" disabled={matchCount === 0} onclick={() => onStep(1)}>↓</button>
  <button type="button" title="Close" aria-label="Close find" onclick={onClose}>×</button>
</div>
