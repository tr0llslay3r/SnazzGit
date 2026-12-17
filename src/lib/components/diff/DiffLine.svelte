<script lang="ts">
  import type { DiffLine } from '$lib/types';
  import type { WordDiffSegment } from '$lib/utils/worddiff';
  import { applyHighlightSpans } from '$lib/utils/highlight';

  interface Props {
    line: DiffLine;
    wordSegments?: WordDiffSegment[];
    /** Line can be picked for line-level staging (gutter becomes clickable). */
    selectable?: boolean;
    selected?: boolean;
    onSelect?: (shift: boolean) => void;
  }

  let { line, wordSegments, selectable = false, selected = false, onSelect }: Props = $props();

  function onGutterKey(e: KeyboardEvent) {
    if (e.key === ' ' || e.key === 'Enter') {
      e.preventDefault();
      onSelect?.(e.shiftKey);
    }
  }

  let bgClass = $derived(
    line.line_type === 'Addition' ? 'line-added' :
    line.line_type === 'Deletion' ? 'line-removed' : 'line-context'
  );

  let prefix = $derived(
    line.line_type === 'Addition' ? '+' :
    line.line_type === 'Deletion' ? '-' : ' '
  );

  let highlighted = $derived(
    wordSegments ? null : applyHighlightSpans(line.content, line.spans)
  );

  function escapeHtml(text: string): string {
    return text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
  }

  let wordHighlighted = $derived(
    wordSegments
      ? wordSegments
          .map((s) =>
            s.changed
              ? `<span class="word-change">${escapeHtml(s.text)}</span>`
              : escapeHtml(s.text)
          )
          .join('')
      : null
  );
</script>

<div class="diff-line {bgClass}" class:selected>
  {#if selectable}
    <span
      class="gutter selectable"
      role="checkbox"
      aria-checked={selected}
      aria-label="Select line for staging"
      tabindex="0"
      title="Click to select this line, Shift+click to select a range"
      onclick={(e) => onSelect?.(e.shiftKey)}
      onkeydown={onGutterKey}
    >
      <span class="line-no old">{line.old_lineno ?? ''}</span>
      <span class="line-no new">{line.new_lineno ?? ''}</span>
      <span class="line-prefix">{prefix}</span>
    </span>
  {:else}
    <span class="gutter">
      <span class="line-no old">{line.old_lineno ?? ''}</span>
      <span class="line-no new">{line.new_lineno ?? ''}</span>
      <span class="line-prefix">{prefix}</span>
    </span>
  {/if}
  {#if wordHighlighted}
    <span class="line-content">{@html wordHighlighted}</span>
  {:else}
    <span class="line-content">{@html highlighted}</span>
  {/if}
</div>

<style>
  .diff-line {
    display: flex;
    font-family: 'JetBrains Mono', 'Fira Code', monospace;
    font-size: 12px;
    line-height: 20px;
    white-space: pre;
  }
  .line-added {
    background: var(--diff-added-bg);
    color: var(--diff-added-text);
  }
  .line-removed {
    background: var(--diff-removed-bg);
    color: var(--diff-removed-text);
  }
  .line-context {
    color: var(--text-primary);
  }
  .gutter {
    display: flex;
    flex-shrink: 0;
    border-left: 3px solid transparent;
  }
  .gutter.selectable {
    cursor: pointer;
  }
  .gutter.selectable:hover {
    background: color-mix(in srgb, var(--accent) 20%, transparent);
  }
  .gutter.selectable:focus-visible {
    outline: 1px solid var(--accent);
    outline-offset: -1px;
  }
  .diff-line.selected .gutter {
    border-left-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 30%, transparent);
  }
  .diff-line.selected {
    box-shadow: inset 0 0 0 9999px color-mix(in srgb, var(--accent) 8%, transparent);
  }
  .line-no {
    width: 45px;
    text-align: right;
    padding-right: 8px;
    color: var(--text-secondary);
    opacity: 0.6;
    user-select: none;
    flex-shrink: 0;
  }
  .line-prefix {
    width: 16px;
    text-align: center;
    flex-shrink: 0;
    user-select: none;
  }
  .line-content {
    flex: 1;
    padding-right: 12px;
  }
  .line-content :global(.word-change) {
    background: var(--diff-word-highlight, rgba(255, 255, 100, 0.25));
    border-radius: 2px;
  }
</style>
