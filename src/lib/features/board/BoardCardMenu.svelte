<script lang="ts">
  import {
    BOARD_COLORS,
    type BoardColorId,
    type CardAlign,
    type CardElement,
    type CardTextSize,
    type CardVariant,
  } from "$lib/board/elements";
  import { CARD_ALIGNS, CARD_SIZES, CARD_VARIANTS } from "$lib/board/cardOptions";

  interface Props {
    left: number;
    top: number;
    menuW?: number;
    menuH?: number;
    activeColor: BoardColorId;
    activeVariant: CardVariant;
    activeSize: CardTextSize;
    activeAlign: CardAlign;
    selectedCards: CardElement[];
    promotingId: string | null;
    canPromote: boolean;
    onColor: (color: BoardColorId) => void;
    onVariant: (variant: CardVariant) => void;
    onSize: (size: CardTextSize) => void;
    onAlign: (align: CardAlign) => void;
    onEditLabel: (cardId: string) => void;
    onPromote: (card: CardElement) => void;
    onFront: () => void;
    onBack: () => void;
    onCopy: () => void;
    onDelete: () => void;
    onCanvasFocus: (e: PointerEvent) => void;
  }

  let {
    left,
    top,
    menuW = $bindable(340),
    menuH = $bindable(68),
    activeColor,
    activeVariant,
    activeSize,
    activeAlign,
    selectedCards,
    promotingId,
    canPromote,
    onColor,
    onVariant,
    onSize,
    onAlign,
    onEditLabel,
    onPromote,
    onFront,
    onBack,
    onCopy,
    onDelete,
    onCanvasFocus,
  }: Props = $props();
</script>

<div
  class="card-float-menu"
  role="toolbar"
  aria-label="Card styling"
  tabindex="-1"
  bind:offsetWidth={menuW}
  bind:offsetHeight={menuH}
  style={`left:${left}px; top:${top}px;`}
  onpointerdown={onCanvasFocus}
>
  <div class="cfm-row">
    <div class="cfm-swatches">
      {#each BOARD_COLORS as c (c.id)}
        <button
          type="button"
          class="cfm-swatch"
          class:active-swatch={activeColor === c.id}
          style={`background:${activeVariant === "sticky" ? c.stickyFill : c.swatch}`}
          title={c.label}
          aria-label={`Card color ${c.label}`}
          aria-pressed={activeColor === c.id}
          onclick={() => onColor(c.id)}
        ></button>
      {/each}
    </div>
    <span class="cfm-sep"></span>
    <div class="cfm-group">
      {#each CARD_VARIANTS as v (v.id)}
        <button
          type="button"
          class:active={activeVariant === v.id}
          title={v.title}
          aria-pressed={activeVariant === v.id}
          onclick={() => onVariant(v.id)}
        >
          {v.label}
        </button>
      {/each}
    </div>
  </div>
  <div class="cfm-row">
    <div class="cfm-group">
      {#each CARD_SIZES as s (s.id)}
        <button
          type="button"
          class="cfm-compact"
          class:active={activeSize === s.id}
          title={s.title}
          aria-label={s.title}
          aria-pressed={activeSize === s.id}
          onclick={() => onSize(s.id)}
        >
          {s.label}
        </button>
      {/each}
    </div>
    <span class="cfm-sep"></span>
    <div class="cfm-group">
      {#each CARD_ALIGNS as a (a.id)}
        <button
          type="button"
          class="cfm-compact"
          class:active={activeAlign === a.id}
          title={a.title}
          aria-label={a.title}
          aria-pressed={activeAlign === a.id}
          onclick={() => onAlign(a.id)}
        >
          <svg viewBox="0 0 14 14" aria-hidden="true">
            {#if a.id === "left"}
              <line x1="2" y1="3.5" x2="12" y2="3.5" />
              <line x1="2" y1="7" x2="9" y2="7" />
              <line x1="2" y1="10.5" x2="11" y2="10.5" />
            {:else if a.id === "center"}
              <line x1="2" y1="3.5" x2="12" y2="3.5" />
              <line x1="3.5" y1="7" x2="10.5" y2="7" />
              <line x1="2.5" y1="10.5" x2="11.5" y2="10.5" />
            {:else}
              <line x1="2" y1="3.5" x2="12" y2="3.5" />
              <line x1="5" y1="7" x2="12" y2="7" />
              <line x1="3" y1="10.5" x2="12" y2="10.5" />
            {/if}
          </svg>
        </button>
      {/each}
    </div>
    <span class="cfm-sep"></span>
    <div class="cfm-group">
      {#if selectedCards.length === 1}
        <button
          type="button"
          class:active={Boolean(selectedCards[0].label)}
          onclick={() => onEditLabel(selectedCards[0].id)}
          title="Add or edit external title above card"
        >
          Title
        </button>
      {/if}
      {#if selectedCards.length === 1 && canPromote}
        <button
          type="button"
          disabled={promotingId === selectedCards[0].id}
          onclick={() => onPromote(selectedCards[0])}
          title="Convert card into a karsabase Note object"
        >
          {promotingId === selectedCards[0].id ? "…" : "To Note"}
        </button>
      {/if}
      <button type="button" onclick={onFront} title="Bring to front">Front</button>
      <button type="button" onclick={onBack} title="Send to back">Back</button>
      <button type="button" onclick={onCopy} title="Duplicate (Ctrl D)">Copy</button>
      <button type="button" class="danger" onclick={onDelete} title="Delete (Del)">Del</button>
    </div>
  </div>
</div>
