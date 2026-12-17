import { describe, it, expect } from 'vitest';
import { clickLine, isChangeLine } from './lineselection';
import type { DiffHunk, DiffLine } from '$lib/types';

function line(line_type: DiffLine['line_type'], content: string): DiffLine {
  return { line_type, content, old_lineno: null, new_lineno: null, spans: [] } as DiffLine;
}

// 0 ctx, 1 del, 2 add, 3 ctx, 4 del, 5 add
const hunk: DiffHunk = {
  header: '@@ -1,4 +1,4 @@',
  old_start: 1,
  old_lines: 4,
  new_start: 1,
  new_lines: 4,
  lines: [
    line('Context', 'a\n'),
    line('Deletion', 'b\n'),
    line('Addition', 'BB\n'),
    line('Context', 'c\n'),
    line('Deletion', 'd\n'),
    line('Addition', 'DD\n'),
  ],
};

describe('isChangeLine', () => {
  it('is true only for additions and deletions', () => {
    expect([0, 1, 2, 3, 4, 5].map((i) => isChangeLine(hunk, i))).toEqual([
      false, true, true, false, true, true,
    ]);
    expect(isChangeLine(hunk, 99)).toBe(false);
  });
});

describe('clickLine', () => {
  it('starts a selection on first click', () => {
    expect(clickLine(null, hunk, 0, 2, false)).toEqual({ hunk: 0, lines: [2], anchor: 2 });
  });

  it('ignores clicks on context lines', () => {
    expect(clickLine(null, hunk, 0, 0, false)).toBeNull();
    const sel = { hunk: 0, lines: [1], anchor: 1 };
    expect(clickLine(sel, hunk, 0, 3, false)).toBe(sel);
  });

  it('toggles lines and keeps them sorted', () => {
    let sel = clickLine(null, hunk, 0, 5, false);
    sel = clickLine(sel, hunk, 0, 1, false);
    expect(sel?.lines).toEqual([1, 5]);
    sel = clickLine(sel, hunk, 0, 5, false);
    expect(sel?.lines).toEqual([1]);
  });

  it('returns null when the last line is deselected', () => {
    const sel = clickLine(null, hunk, 0, 1, false);
    expect(clickLine(sel, hunk, 0, 1, false)).toBeNull();
  });

  it('shift+click selects changed lines in range, skipping context', () => {
    const sel = clickLine(null, hunk, 0, 1, false);
    expect(clickLine(sel, hunk, 0, 4, true)?.lines).toEqual([1, 2, 4]);
  });

  it('shift+click works upward from the anchor', () => {
    const sel = clickLine(null, hunk, 0, 5, false);
    expect(clickLine(sel, hunk, 0, 2, true)?.lines).toEqual([2, 4, 5]);
  });

  it('clicking in another hunk starts a new selection there', () => {
    const sel = clickLine(null, hunk, 0, 1, false);
    expect(clickLine(sel, hunk, 1, 2, true)).toEqual({ hunk: 1, lines: [2], anchor: 2 });
  });
});
