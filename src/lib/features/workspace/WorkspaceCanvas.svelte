<script lang="ts">
  import { tick } from "svelte";
  import Icon from "$lib/shared/Icon.svelte";
  import { iconNameForTypeKey } from "$lib/shared/iconNames";
  import HeadingOutline, { type HeadingOutlineItem } from "$lib/shared/HeadingOutline.svelte";
  import BlockEditor from "$lib/features/editor/BlockEditor.svelte";
  import BoardView from "$lib/features/board/BoardView.svelte";
  import CollectionView from "$lib/features/collection/CollectionView.svelte";
  import KickstartCard from "$lib/features/agent/KickstartCard.svelte";
  import RunReviewBanner from "$lib/features/agent/RunReviewBanner.svelte";
  import { parsePropertyValue } from "$lib/domain/markdown";
  import { typeColorForKey } from "$lib/domain/catalog";
  import type { WorkspaceStore } from "$lib/stores/workspace.svelte";
  import type { SyncController } from "$lib/stores/sync.svelte";
  import type { AgentRunStore } from "$lib/stores/agentRun.svelte";

  interface Props {
    workspace: WorkspaceStore;
    sync: SyncController;
    agentRun: AgentRunStore;
    onOpenInspector: () => void;
    onStartArchitect: (idea: string) => void | Promise<void>;
    onRunTask: (taskId: string) => void | Promise<void>;
    onRequestRevision: (taskId: string, feedback: string) => void | Promise<void>;
    onOpenRunLog: (taskId: string) => void;
  }

  let {
    workspace,
    sync,
    agentRun,
    onOpenInspector,
    onStartArchitect,
    onRunTask,
    onRequestRevision,
    onOpenRunLog,
  }: Props = $props();

  interface BlockEditorApi {
    flush: () => Promise<void>;
    isDirty?: () => boolean;
    discardPending?: () => void;
    scrollToBlock?: (blockId: string) => void;
    getBlockElement?: (blockId: string) => HTMLElement | null;
  }

  interface BoardViewApi {
    flush: () => Promise<void>;
    isDirty: () => boolean;
    reload: () => Promise<void>;
  }

  let blockEditorRef = $state<BlockEditorApi | null>(null);
  let boardViewRef = $state<BoardViewApi | null>(null);
  let titleInputEl = $state<HTMLInputElement | null>(null);
  let editorScrollEl = $state<HTMLElement | null>(null);
  let pageHeadings = $state<HeadingOutlineItem[]>([]);
  let activeHeadingId = $state<string | null>(null);

  function updateActiveHeading() {
    if (!editorScrollEl || !blockEditorRef?.getBlockElement || pageHeadings.length === 0) {
      activeHeadingId = null;
      return;
    }
    const containerTop = editorScrollEl.getBoundingClientRect().top;
    const threshold = containerTop + 120;
    let current: string | null = pageHeadings[0]?.id ?? null;
    for (const h of pageHeadings) {
      const el = blockEditorRef.getBlockElement(h.id);
      if (!el) continue;
      const top = el.getBoundingClientRect().top;
      if (top <= threshold) {
        current = h.id;
      } else {
        break;
      }
    }
    activeHeadingId = current;
  }

  function handleHeadingsChange(next: HeadingOutlineItem[]) {
    pageHeadings = next;
    void tick().then(updateActiveHeading);
  }

  function handleSelectHeading(blockId: string) {
    activeHeadingId = blockId;
    blockEditorRef?.scrollToBlock?.(blockId);
  }

  $effect(() => {
    if (workspace.viewMode.kind !== "object" || workspace.isBoardObject || !workspace.activeObjectDetail) {
      pageHeadings = [];
      activeHeadingId = null;
    }
  });

  const activeSpaceId = $derived(workspace.snapshot?.active_space_id ?? "");
  const activeAgentRun = $derived(activeSpaceId ? agentRun.activeRunForSpace(activeSpaceId) : null);
  const statusPropDef = $derived(
    workspace.snapshot?.property_defs.find((p) => p.key === "status") ?? null
  );
  const isTaskInReview = $derived.by(() => {
    if (!workspace.activeObjectDetail || workspace.selectedType?.key !== "task" || !statusPropDef) {
      return false;
    }
    const pv = workspace.activeObjectDetail.property_values.find(
      (p) => p.property_id === statusPropDef.id
    );
    return parsePropertyValue(pv?.value_json) === "Review";
  });

  const inlineMetaPills = $derived.by(() => {
    if (!workspace.activeObjectDetail || !workspace.snapshot) return [] as string[];
    const pills: string[] = [];
    for (const pv of workspace.activeObjectDetail.property_values) {
      const val = parsePropertyValue(pv.value_json);
      if (typeof val === "string" && val.trim()) {
        pills.push(val.trim());
      } else if (typeof val === "number") {
        pills.push(String(val));
      } else if (Array.isArray(val) && val.length > 0) {
        for (const item of val.slice(0, 2)) {
          if (typeof item === "string" && item.trim()) pills.push(item.trim());
        }
      }
      if (pills.length >= 4) break;
    }
    return pills;
  });

  export async function flushEditors() {
    if (blockEditorRef && workspace.viewMode.kind === "object") {
      await blockEditorRef.flush();
    }
    if (boardViewRef && workspace.viewMode.kind === "object") {
      await boardViewRef.flush();
    }
  }

  export function isBlockDirty(): boolean {
    return Boolean(blockEditorRef?.isDirty?.());
  }

  export function discardBlockPending() {
    blockEditorRef?.discardPending?.();
  }

  export function isBoardDirty(): boolean {
    return Boolean(boardViewRef?.isDirty?.());
  }

  export async function reloadBoard() {
    await boardViewRef?.reload?.();
  }

  export function focusTitle() {
    titleInputEl?.focus();
  }
</script>

{#if workspace.diskConflict && workspace.diskConflict.objectId === workspace.selectedObjectId}
  <div class="conflict-banner">
    <span class="conflict-msg">{workspace.diskConflict.message}</span>
    <div class="conflict-actions">
      <button type="button" class="conflict-btn primary" onclick={() => sync.handleReloadFromDisk()}>
        Reload from disk
      </button>
      {#if workspace.diskConflict.kind === "conflict" && workspace.diskConflict.pendingBlocks}
        <button type="button" class="conflict-btn warn" onclick={() => sync.handleOverwriteDisk()}>
          Overwrite disk
        </button>
      {/if}
      <button
        type="button"
        class="conflict-btn"
        aria-label="Dismiss notice"
        onclick={() => workspace.setDiskConflict(null)}
      >
        <Icon name="x" size={13} />
      </button>
    </div>
  </div>
{/if}

{#if workspace.errorBanner}
  <div class="error-banner">
    <span>{workspace.errorBanner}</span>
    <button type="button" onclick={() => workspace.setError(null)}>
      <Icon name="x" size={14} />
    </button>
  </div>
{/if}

{#if workspace.viewMode.kind === "collection" && workspace.snapshot}
  {#key workspace.activeCollectionType?.id ?? "all"}
    <div class="collection-fade">
      <CollectionView
        spaceId={workspace.snapshot.active_space_id}
        activeType={workspace.activeCollectionType}
        objectTypes={workspace.snapshot.object_types}
        propertyDefs={workspace.snapshot.property_defs}
        items={workspace.collectionItems}
        savedViews={workspace.collectionViews}
        onOpenObject={(oid) => workspace.selectObject(oid)}
        onSelectType={(tid) => workspace.openCollection(tid)}
        onUpdateProperty={(objectId, propertyId, valueJson) =>
          workspace.handleSavePropertyForObject(objectId, propertyId, valueJson)}
        onCreateObject={(typeId, initialProp) => workspace.handleCreateObject(typeId, initialProp)}
        onSaveView={(input) => workspace.handleSaveView(input)}
        onDeleteView={(viewId) => workspace.handleDeleteView(viewId)}
        activeRunTargetId={activeAgentRun?.target_object_id ?? null}
        isAgentBusy={Boolean(activeAgentRun)}
        {onRunTask}
      />
    </div>
  {/key}
{:else if workspace.activeObjectDetail && workspace.isBoardObject}
  {#key workspace.activeObjectDetail.object.id}
    <div class="collection-fade board-page">
      <BoardView
        bind:this={boardViewRef}
        objectId={workspace.activeObjectDetail.object.id}
        boardTitle={workspace.titleDraft || workspace.activeObjectDetail.object.title || "board"}
        allObjects={workspace.snapshot?.objects ?? []}
        objectTypes={workspace.snapshot?.object_types ?? []}
        onOpenObject={(oid) => workspace.selectObject(oid)}
        onPromoteCard={(card) => workspace.handlePromoteBoardCard(card)}
        onSaveStart={() => workspace.beginSaving()}
        onSaveEnd={(ok, err) => {
          workspace.finishSaving(ok);
          if (!ok) workspace.showError(err);
        }}
      />
    </div>
  {/key}
{:else}
  <div class="editor-scroll-wrap">
    <div
      class="editor-scroll"
      bind:this={editorScrollEl}
      onscroll={updateActiveHeading}
    >
      <section class="editor-canvas">
        {#if workspace.activeObjectDetail}
          {@const docTypeColor = typeColorForKey(workspace.selectedType?.key)}
          {#key workspace.activeObjectDetail.object.id}
            <div class="doc-fade">
              {#if isTaskInReview && statusPropDef}
                <RunReviewBanner
                  spaceId={activeSpaceId}
                  taskId={workspace.activeObjectDetail.object.id}
                  isAgentBusy={Boolean(activeAgentRun)}
                  onApproveDone={() =>
                    workspace.handleSaveProperty(
                      statusPropDef.id,
                      JSON.stringify("Done")
                    )}
                  onRequestRevision={(feedback) =>
                    onRequestRevision(workspace.activeObjectDetail!.object.id, feedback)}
                  onOpenRunLog={() => onOpenRunLog(workspace.activeObjectDetail!.object.id)}
                />
              {/if}
              <div class="doc-header">
                <div class="doc-meta-controls">
                  <span
                    class="doc-type-badge"
                    title={workspace.selectedType?.name ?? "Page"}
                    style={`background: ${docTypeColor}1a; color: ${docTypeColor}; border-color: ${docTypeColor}33;`}
                  >
                    <Icon
                      name={iconNameForTypeKey(workspace.selectedType?.key)}
                      size={16}
                      color={docTypeColor}
                    />
                    <span class="doc-type-label">{workspace.selectedType?.name ?? "Page"}</span>
                  </span>
                </div>

                <input
                  bind:this={titleInputEl}
                  class="doc-title-input"
                  type="text"
                  placeholder="Untitled"
                  value={workspace.titleDraft}
                  oninput={(e) => workspace.handleTitleInput(e)}
                  onblur={() => workspace.handleTitleBlur()}
                  onkeydown={(e) => workspace.handleTitleKeydown(e)}
                />

                <div class="doc-inline-meta">
                  <button
                    type="button"
                    class="meta-link"
                    onclick={() => workspace.openCollection(workspace.selectedType?.id ?? null)}
                  >
                    {workspace.selectedType?.name ?? "Object"}
                  </button>
                  {#if inlineMetaPills.length > 0}
                    {#each inlineMetaPills as pill}
                      <span class="meta-dot">·</span>
                      <button
                        type="button"
                        class="meta-link"
                        onclick={() => onOpenInspector()}
                      >
                        {pill}
                      </button>
                    {/each}
                  {:else}
                    <span class="meta-dot">·</span>
                    <button
                      type="button"
                      class="meta-link muted"
                      onclick={() => onOpenInspector()}
                    >
                      Properties
                    </button>
                  {/if}
                </div>
              </div>

              <BlockEditor
                bind:this={blockEditorRef}
                objectId={workspace.activeObjectDetail.object.id}
                initialBlocks={workspace.activeObjectDetail.blocks}
                allObjects={workspace.snapshot?.objects ?? []}
                onSaveBlocks={(blocks) => workspace.handleSaveBlocks(blocks)}
                onNavigateObject={(oid) => workspace.selectObject(oid)}
                onHeadingsChange={handleHeadingsChange}
              />
            </div>
          {/key}
        {:else if workspace.snapshot && workspace.snapshot.objects.length === 0}
          <KickstartCard
            spaceId={activeSpaceId}
            spaceName={workspace.activeSpace?.name ?? "Project"}
            {agentRun}
            {onStartArchitect}
            onCreateBriefManually={() => {
              const briefType =
                workspace.snapshot?.object_types.find((t) => t.key === "brief") ??
                workspace.snapshot?.object_types[0];
              if (briefType) {
                return workspace.handleCreateObject(briefType.id);
              }
            }}
          />
        {:else}
          <p class="doc-placeholder">Loading workspace...</p>
        {/if}
      </section>
    </div>
    {#if workspace.activeObjectDetail && !workspace.isBoardObject && pageHeadings.length > 0}
      <HeadingOutline
        headings={pageHeadings}
        activeId={activeHeadingId}
        onSelect={handleSelectHeading}
      />
    {/if}
  </div>
{/if}

<style>
  .error-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 16px;
    background: rgba(239, 68, 68, 0.15);
    border-bottom: 1px solid rgba(248, 113, 113, 0.35);
    color: #fecaca;
    font-size: 12px;
  }

  .conflict-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 8px 16px;
    background: rgba(245, 158, 11, 0.12);
    border-bottom: 1px solid rgba(251, 191, 36, 0.32);
    color: #fde68a;
    font-size: 12px;
  }

  .conflict-msg {
    min-width: 0;
  }

  .conflict-actions {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .conflict-btn {
    padding: 4px 9px;
    border-radius: 6px;
    font-size: 11px;
    font-weight: 500;
    color: #fde68a;
    background: rgba(var(--ink-rgb), 0.06);
    border: 1px solid rgba(251, 191, 36, 0.28);
    display: inline-flex;
    align-items: center;
  }

  .conflict-btn:hover {
    background: rgba(var(--ink-rgb), 0.12);
  }

  .conflict-btn.primary {
    background: rgba(59, 130, 246, 0.22);
    border-color: rgba(96, 165, 250, 0.48);
    color: #dbeafe;
  }

  .conflict-btn.warn {
    background: rgba(245, 158, 11, 0.22);
    border-color: rgba(251, 191, 36, 0.5);
    color: #fef3c7;
  }

  .editor-scroll-wrap {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .editor-scroll {
    flex: 1;
    overflow-y: auto;
    overscroll-behavior: none;
    display: flex;
    flex-direction: column;
  }

  .editor-canvas {
    padding: 28px 64px 72px;
    max-width: 920px;
    width: 100%;
    margin: 0 auto;
    overflow: visible;
  }

  .doc-header {
    margin-bottom: 20px;
  }

  .doc-meta-controls {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    margin-bottom: 8px;
    min-height: 22px;
  }

  .doc-type-badge {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 3px 9px 3px 7px;
    border-radius: 7px;
    border: 1px solid transparent;
    font-size: 12px;
    font-weight: 600;
    line-height: 1.2;
  }

  .doc-type-label {
    letter-spacing: -0.005em;
  }

  .doc-title-input {
    width: 100%;
    margin: 0;
    padding: 0;
    border: none;
    background: transparent;
    color: var(--text-primary);
    font-family: inherit;
    font-size: 30px;
    font-weight: 700;
    letter-spacing: -0.025em;
    line-height: 1.2;
    outline: none;
  }

  .doc-title-input::placeholder {
    color: var(--text-muted);
  }

  .doc-inline-meta {
    margin-top: 8px;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
    font-size: 13px;
  }

  .meta-link.muted {
    color: var(--text-muted);
  }

  .meta-dot {
    color: var(--text-muted);
    user-select: none;
  }

  .doc-placeholder {
    color: var(--text-muted);
    margin: 8px 0 0;
    font-size: 13px;
  }

  .collection-fade {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    animation: pageRiseIn 150ms var(--ease-out);
  }

  .doc-fade {
    animation: pageRiseIn 150ms var(--ease-out);
  }

  .board-page {
    min-height: 0;
  }

  @keyframes pageRiseIn {
    from {
      opacity: 0;
      transform: translateY(4px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }
</style>
