import { describe, it, expect } from 'vitest';
import { followSelectedFile } from './followfile';
import type { FileStatus, WorkingTreeStatus } from '$lib/types';

const f = (path: string) => ({ path, status: 'Modified' }) as FileStatus;

function status(staged: string[], unstaged: string[], untracked: string[] = []): WorkingTreeStatus {
  return { staged: staged.map(f), unstaged: unstaged.map(f), untracked };
}

describe('followSelectedFile', () => {
  it('stays on the current side while the file has changes there', () => {
    expect(followSelectedFile(status([], ['a.ts']), 'a.ts', false)).toEqual({ path: 'a.ts', staged: false });
    expect(followSelectedFile(status(['a.ts'], []), 'a.ts', true)).toEqual({ path: 'a.ts', staged: true });
  });

  it('stays put when the file is partially staged', () => {
    const s = status(['a.ts'], ['a.ts']);
    expect(followSelectedFile(s, 'a.ts', false)?.staged).toBe(false);
    expect(followSelectedFile(s, 'a.ts', true)?.staged).toBe(true);
  });

  it('follows a fully staged file to the staged side', () => {
    expect(followSelectedFile(status(['a.ts'], []), 'a.ts', false)).toEqual({ path: 'a.ts', staged: true });
  });

  it('follows a fully unstaged file to the unstaged side, including untracked', () => {
    expect(followSelectedFile(status([], ['a.ts']), 'a.ts', true)?.staged).toBe(false);
    expect(followSelectedFile(status([], [], ['new.ts']), 'new.ts', true)?.staged).toBe(false);
  });

  it('returns null when the file has no changes left', () => {
    expect(followSelectedFile(status(['b.ts'], ['c.ts']), 'a.ts', false)).toBeNull();
    expect(followSelectedFile(status([], []), 'a.ts', true)).toBeNull();
  });
});
