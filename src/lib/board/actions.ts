/** Svelte action: focuses a field and selects its content (or moves caret to end). */
export function focusField(node: HTMLTextAreaElement | HTMLInputElement) {
  node.focus();
  if (node instanceof HTMLTextAreaElement) {
    node.setSelectionRange(node.value.length, node.value.length);
  } else {
    node.select();
  }
}
