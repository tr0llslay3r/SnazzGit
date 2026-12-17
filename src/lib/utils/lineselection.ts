import type { DiffHunk } from '$lib/types';

/** Lines selected for line-level staging. Selection is limited to one hunk at a time. */
export interface LineSelection {
  hunk: number;
  /** Indices into `hunk.lines`, sorted ascending; only Addition/Deletion lines. */
  lines: number[];
  /** Last plainly clicked line, the fixed end of a Shift+click range. */
  anchor: number;
}

export function isChangeLine(hunk: DiffHunk, idx: number): boolean {
  const t = hunk.lines[idx]?.line_type;
  return t === 'Addition' || t === 'Deletion';
}

/**
 * Apply a click on line `lineIdx` of hunk `hunkIdx`.
 * Plain click toggles the line; Shift+click selects every changed line between
 * the anchor and the clicked line. Clicking in another hunk starts over there.
 * Returns null when nothing is left selected.
 */
export function clickLine(
  sel: LineSelection | null,
  hunk: DiffHunk,
  hunkIdx: number,
  lineIdx: number,
  shift: boolean,
): LineSelection | null {
  if (!isChangeLine(hunk, lineIdx)) return sel;

  if (!sel || sel.hunk !== hunkIdx) {
    return { hunk: hunkIdx, lines: [lineIdx], anchor: lineIdx };
  }

  if (shift) {
    const [from, to] = sel.anchor <= lineIdx ? [sel.anchor, lineIdx] : [lineIdx, sel.anchor];
    const range: number[] = [];
    for (let i = from; i <= to; i++) {
      if (isChangeLine(hunk, i)) range.push(i);
    }
    return { hunk: hunkIdx, lines: range, anchor: sel.anchor };
  }

  const lines = sel.lines.includes(lineIdx)
    ? sel.lines.filter((i) => i !== lineIdx)
    : [...sel.lines, lineIdx].sort((a, b) => a - b);
  return lines.length ? { hunk: hunkIdx, lines, anchor: lineIdx } : null;
}
