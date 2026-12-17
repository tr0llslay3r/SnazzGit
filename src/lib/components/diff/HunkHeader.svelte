<script lang="ts">
  import type { DiffHunk } from '$lib/types';

  interface Props {
    hunk: DiffHunk;
    onStage?: () => void;
    onDiscard?: () => void;
    showActions?: boolean;
    /** Number of lines selected in this hunk for line-level staging. */
    selectedCount?: number;
    /** Stage (or, in the staged view, unstage) the selected lines. */
    onApplyLines?: () => void;
    onClearSelection?: () => void;
    staged?: boolean;
  }

  let {
    hunk,
    onStage,
    onDiscard,
    showActions = false,
    selectedCount = 0,
    onApplyLines,
    onClearSelection,
    staged = false,
  }: Props = $props();

  let linesLabel = $derived(
    `${staged ? 'Unstage' : 'Stage'} ${selectedCount} line${selectedCount === 1 ? '' : 's'}`
  );
</script>

<div class="hunk-header">
  <span class="hunk-info">{hunk.header}</span>
  {#if showActions}
    <div class="hunk-actions">
      {#if selectedCount > 0 && onApplyLines}
        <button
          class="hunk-btn lines"
          class:stage={!staged}
          class:discard={staged}
          onclick={onApplyLines}
          title="{staged ? 'Unstage' : 'Stage'} only the selected lines"
        >{linesLabel}</button>
        {#if onClearSelection}
          <button class="hunk-btn" onclick={onClearSelection} title="Clear line selection (Escape)">Clear</button>
        {/if}
      {/if}
      {#if onStage}
        <button class="hunk-btn stage" onclick={onStage} title="Stage hunk">Stage</button>
      {/if}
      {#if onDiscard}
        <button class="hunk-btn discard" onclick={onDiscard} title="Unstage hunk">Unstage</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .hunk-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 4px 12px;
    background: color-mix(in srgb, var(--accent) 10%, var(--bg-secondary));
    border-top: 1px solid var(--border);
    border-bottom: 1px solid var(--border);
    font-family: monospace;
    font-size: 12px;
    color: var(--text-secondary);
  }
  .hunk-actions {
    display: flex;
    gap: 6px;
  }
  .hunk-btn {
    padding: 2px 8px;
    border: 1px solid var(--border);
    border-radius: 4px;
    font-size: 11px;
    cursor: pointer;
    background: var(--bg-surface);
    color: var(--text-secondary);
  }
  .hunk-btn.lines {
    border-color: var(--accent);
    color: var(--text-primary);
  }
  .hunk-btn:hover {
    color: var(--text-primary);
  }
  .hunk-btn.discard:hover {
    border-color: var(--warning);
    color: var(--warning);
  }
  .hunk-btn.stage:hover {
    border-color: var(--success);
    color: var(--success);
  }
</style>
