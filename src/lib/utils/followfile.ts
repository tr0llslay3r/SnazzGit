import type { WorkingTreeStatus } from '$lib/types';

/**
 * After a status refresh, decide where the file open in the diff view now lives.
 * Returns the same side if it still has changes there, the other side if it
 * moved (e.g. fully staged from outside the app), or null if it has no changes
 * left at all.
 */
export function followSelectedFile(
  status: WorkingTreeStatus,
  path: string,
  staged: boolean,
): { path: string; staged: boolean } | null {
  const inStaged = status.staged.some((f) => f.path === path);
  const inUnstaged =
    status.unstaged.some((f) => f.path === path) || status.untracked.includes(path);

  if (staged ? inStaged : inUnstaged) return { path, staged };
  if (staged ? inUnstaged : inStaged) return { path, staged: !staged };
  return null;
}
