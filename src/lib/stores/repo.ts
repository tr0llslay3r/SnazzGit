import { writable, derived, get } from 'svelte/store';
import { listen } from '@tauri-apps/api/event';
import type { RepoInfo, CommitInfo, GraphRow, WorkingTreeStatus, StashEntry, RecentRepo, SubmoduleInfo, InteractiveRebaseStatus } from '$lib/types';
import * as tauri from '$lib/utils/tauri';
import { showRemoteBranchesInGraph } from './ui';

export const recentRepos = writable<RecentRepo[]>([]);
export const repoInfo = writable<RepoInfo | null>(null);
export const commits = writable<CommitInfo[]>([]);
export const graphRows = writable<GraphRow[]>([]);
export const workingStatus = writable<WorkingTreeStatus | null>(null);
/**
 * Bumped after every refreshStatus(). Views that show file contents (e.g. the
 * diff) watch this primitive instead of the workingStatus object, so they can
 * reload on external changes without re-running effects on every new object.
 */
export const statusVersion = writable(0);
export const stashEntries = writable<StashEntry[]>([]);
export const submodules = writable<SubmoduleInfo[]>([]);
export const isLoading = writable(false);
export const repoError = writable<string | null>(null);
export const interactiveRebaseStatus = writable<InteractiveRebaseStatus | null>(null);

export async function refreshRepo() {
  const repo = get(repoInfo);
  if (!repo) return;
  repoInfo.set(await tauri.openRepository(repo.path));
}

export async function refreshCommits() {
  const repo = get(repoInfo);
  if (!repo) return;
  const loaded = await tauri.loadCommits(repo.path, 500, 0, get(showRemoteBranchesInGraph));
  commits.set(loaded);
  graphRows.set(await tauri.computeGraph(loaded));
}

export async function refreshStatus() {
  const repo = get(repoInfo);
  if (!repo) return;
  workingStatus.set(await tauri.getStatus(repo.path));
  statusVersion.update((v) => v + 1);
  await refreshInteractiveRebaseStatus();
}

export async function refreshInteractiveRebaseStatus() {
  const repo = get(repoInfo);
  if (!repo) {
    interactiveRebaseStatus.set(null);
    return;
  }
  try {
    interactiveRebaseStatus.set(await tauri.getInteractiveRebaseStatus(repo.path));
  } catch {
    /* ignore */
  }
}

export async function refreshStashes() {
  const repo = get(repoInfo);
  if (!repo) return;
  stashEntries.set(await tauri.stashList(repo.path));
}

export async function refreshSubmodules() {
  const repo = get(repoInfo);
  if (!repo) return;
  submodules.set(await tauri.listSubmodules(repo.path));
}

export async function refreshAll() {
  const repo = get(repoInfo);
  if (!repo) return;
  isLoading.set(true);
  try {
    repoInfo.set(await tauri.openRepository(repo.path));
    await Promise.all([refreshCommits(), refreshStatus(), refreshStashes()]);
  } finally {
    isLoading.set(false);
  }
}

export const localBranches = derived(repoInfo, ($repo) =>
  $repo?.branches.filter((b) => !b.is_remote) ?? []
);

export const remoteBranches = derived(repoInfo, ($repo) =>
  $repo?.branches.filter((b) => b.is_remote) ?? []
);

export const currentBranch = derived(repoInfo, ($repo) => $repo?.current_branch ?? null);

export async function loadRecentRepos() {
  try {
    recentRepos.set(await tauri.loadRecentRepos());
  } catch { /* ignore */ }
}

export function closeRepo() {
  teardownWatcher();
  stopAutoFetch();
  repoInfo.set(null);
  commits.set([]);
  graphRows.set([]);
  workingStatus.set(null);
  stashEntries.set([]);
  submodules.set([]);
  interactiveRebaseStatus.set(null);
}

let watcherUnlisten: (() => void) | null = null;

export async function setupWatcher(path: string) {
  await teardownWatcher();
  try {
    await tauri.startWatching(path);
    watcherUnlisten = await listen('fs-changed', async () => {
      try {
        await refreshStatus();
      } catch { /* ignore errors during auto-refresh */ }
    });
  } catch { /* watcher is optional */ }
  startAutoFetch();
}

export async function teardownWatcher() {
  if (watcherUnlisten) {
    watcherUnlisten();
    watcherUnlisten = null;
  }
  try {
    await tauri.stopWatching();
  } catch { /* ignore */ }
}

// Auto-fetch interval (5 minutes)
let autoFetchInterval: ReturnType<typeof setInterval> | null = null;
const AUTO_FETCH_MS = 5 * 60 * 1000;

export function startAutoFetch() {
  stopAutoFetch();
  autoFetchInterval = setInterval(async () => {
    const repo = get(repoInfo);
    if (!repo || repo.remotes.length === 0) return;
    try {
      await tauri.fetchRemote(repo.path, repo.remotes[0]);
      // Silently refresh repo info to update ahead/behind counts
      repoInfo.set(await tauri.openRepository(repo.path));
    } catch {
      // Silently ignore auto-fetch failures
    }
  }, AUTO_FETCH_MS);
}

export function stopAutoFetch() {
  if (autoFetchInterval) {
    clearInterval(autoFetchInterval);
    autoFetchInterval = null;
  }
}

export const hasChanges = derived(workingStatus, ($status) => {
  if (!$status) return false;
  return $status.staged.length > 0 || $status.unstaged.length > 0 || $status.untracked.length > 0;
});
