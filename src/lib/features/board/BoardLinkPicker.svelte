<script lang="ts">
  import Icon from "$lib/shared/Icon.svelte";
  import { iconNameForTypeKey } from "$lib/shared/iconNames";
  import { focusField } from "$lib/board/actions";
  import { typeColorForKey } from "$lib/domain/catalog";
  import type { ObjectSummary, ObjectType } from "$lib/domain/types";

  interface Props {
    query?: string;
    candidates: ObjectSummary[];
    typesById: Map<string, ObjectType>;
    onPick: (objectId: string) => void;
    onClose: () => void;
  }

  let {
    query = $bindable(""),
    candidates,
    typesById,
    onPick,
    onClose,
  }: Props = $props();
</script>

<div class="link-picker" role="dialog" aria-label="Link object to board">
  <input
    class="link-search"
    type="text"
    placeholder="Search objects to embed…"
    bind:value={query}
    use:focusField
    onkeydown={(e) => {
      e.stopPropagation();
      if (e.key === "Escape") {
        e.preventDefault();
        onClose();
      } else if (e.key === "Enter" && candidates.length > 0) {
        e.preventDefault();
        onPick(candidates[0].id);
      }
    }}
  />
  <div class="link-list">
    {#each candidates as obj (obj.id)}
      {@const t = typesById.get(obj.type_id)}
      <button
        type="button"
        class="link-item"
        onclick={() => onPick(obj.id)}
      >
        <span class="link-icon">
          <Icon name={iconNameForTypeKey(t?.key)} size={13} color={typeColorForKey(t?.key)} />
        </span>
        <span class="link-title">{obj.title.trim() || "Untitled"}</span>
        <span class="link-type">{t?.name ?? "Object"}</span>
      </button>
    {:else}
      <div class="link-empty">No matching objects</div>
    {/each}
  </div>
</div>
