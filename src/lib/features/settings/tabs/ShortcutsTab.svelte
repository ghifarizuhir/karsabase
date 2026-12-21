<script lang="ts">
  const SHORTCUTS: { keys: string[]; label: string }[] = [
    { keys: ["Ctrl", "K"], label: "Open search" },
    { keys: ["Ctrl", ","], label: "Open settings" },
    { keys: ["/"], label: "Insert a block" },
    { keys: ["@"], label: "Link to another note or object" },
    { keys: ["Ctrl", "Enter"], label: "Leave code block to a new line below" },
    { keys: ["Ctrl", "Shift", "E"], label: "Open or close full-screen diagram editor" },
    { keys: ["Ctrl", "0"], label: "Fit diagram to screen" },
    { keys: ["Ctrl", "+", "−"], label: "Zoom diagram in / out" },
    { keys: ["Tab"], label: "Indent code or jump to next table cell" },
    { keys: ["Shift", "Tab"], label: "Decrease indent or previous table cell" },
    { keys: ["Esc"], label: "Close modal or popover" },
  ];
</script>

          <div class="page-heading">
            <h2>Shortcuts</h2>
            <p class="page-desc">
              Navigate, write, and configure karsabase without leaving the keyboard.
            </p>
          </div>
          <section class="section">
            <div class="shortcut-list">
              {#each SHORTCUTS as sc (sc.label)}
                <div class="shortcut-row">
                  <span class="sc-label">{sc.label}</span>
                  <span class="sc-keys">
                    {#each sc.keys as k}
                      <kbd>{k}</kbd>
                    {/each}
                  </span>
                </div>
              {/each}
            </div>
          </section>

<style>
  .shortcut-list {
    display: flex;
    flex-direction: column;
    gap: 5px;
    margin-top: 4px;
  }

  .shortcut-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 8px 10px;
    border-radius: 8px;
    background: rgba(var(--ink-rgb), 0.025);
    border: 1px solid rgba(var(--ink-rgb), 0.06);
  }

  .sc-label {
    font-size: 12.5px;
    color: var(--text-primary);
  }

  .sc-keys {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }

  kbd {
    font-family: var(--font-mono);
    font-size: 11px;
    padding: 2px 6px;
    border-radius: 5px;
    background: var(--bg-surface);
    border: 1px solid rgba(var(--ink-rgb), 0.14);
    color: var(--text-primary);
  }
</style>
