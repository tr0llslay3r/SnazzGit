import { invoke } from '@tauri-apps/api/core';
import type {
  RepoInfo,
  CommitInfo,
  GraphRow,
  WorkingTreeStatus,
  DiffFile,
  StashEntry,
  BlameInfo,
  Theme,
  RecentRepo,
  ConflictFile,
  Credentials,
  ReflogEntry,
  ConfigEntry,
  SubmoduleInfo,
  CommitSignatureInfo,
  RebaseTodoItem,
  InteractiveRebaseStatus,
} from '$lib/types';

// CLI
export const getCliArgs = () =>
  invoke<string[]>('get_cli_args');

// Repository
export const openRepository = (path: string) =>
  invoke<RepoInfo>('open_repository', { path });

export const initRepository = (path: string) =>
  invoke<RepoInfo>('init_repository', { path });

// Commits
export const loadCommits = (path: string, limit: number, offset: number, includeRemote = false) =>
  invoke<CommitInfo[]>('load_commits', { path, limit, offset, includeRemote });

export const getCommitDetail = (path: string, commitId: string) =>
  invoke<CommitInfo>('get_commit_detail', { path, commitId });

export const getCommitSignature = (path: string, commitId: string) =>
  invoke<CommitSignatureInfo>('get_commit_signature', { path, commitId });

export const computeGraph = (commits: CommitInfo[]) =>
  invoke<GraphRow[]>('compute_graph', { commits });

export const createCommit = (path: string, message: string, amend: boolean) =>
  invoke<string>('create_commit', { path, message, amend });

// Branches
export const createBranch = (path: string, name: string, commitId?: string) =>
  invoke<void>('create_branch', { path, name, commitId: commitId ?? null });

export const checkoutBranch = (path: string, name: string) =>
  invoke<void>('checkout_branch', { path, name });

export const deleteBranch = (path: string, name: string) =>
  invoke<void>('delete_branch', { path, name });

export const renameBranch = (path: string, oldName: string, newName: string) =>
  invoke<void>('rename_branch', { path, oldName, newName });

export const mergeBranch = (path: string, sourceBranch: string) =>
  invoke<string>('merge_branch', { path, sourceBranch });

export const resetToCommit = (path: string, commitId: string, mode: string) =>
  invoke<void>('reset_to_commit', { path, commitId, mode });

export const checkoutRemoteBranch = (path: string, remoteBranch: string, localName: string, track: boolean) =>
  invoke<void>('checkout_remote_branch', { path, remoteBranch, localName, track });

// Remotes
export const fetchRemote = (path: string, remoteName: string, credentials?: Credentials) =>
  invoke<void>('fetch_remote', { path, remoteName, credentials });

export const pull = (path: string, remoteName: string, credentials?: Credentials) =>
  invoke<string>('pull', { path, remoteName, credentials });

export const push = (path: string, remoteName: string, credentials?: Credentials) =>
  invoke<void>('push', { path, remoteName, credentials });

// Clone
export const cloneRepo = (url: string, path: string, credentials?: Credentials) =>
  invoke<string>('clone_repo', { url, path, credentials });

// Credentials
export const storeCredentials = (url: string, username: string, password: string) =>
  invoke<void>('store_credentials', { url, username, password });

export const deleteStoredCredentials = (url: string, username: string) =>
  invoke<void>('delete_stored_credentials', { url, username });

// Diff
export const getWorkingDiff = (path: string, filePath: string, staged: boolean) =>
  invoke<DiffFile>('get_working_diff', { path, filePath, staged });

export const getCommitDiff = (path: string, commitId: string, filePath?: string) =>
  invoke<DiffFile[]>('get_commit_diff', { path, commitId, filePath });

export const diffRefs = (path: string, fromRef: string, toRef: string) =>
  invoke<DiffFile[]>('diff_refs', { path, fromRef, toRef });

export const readFileAtRef = (path: string, filePath: string, gitRef?: string) =>
  invoke<string | null>('read_file_at_ref', { path, filePath, gitRef: gitRef ?? null });

export const exportCommitAsPatch = (path: string, commitId: string, destPath: string) =>
  invoke<void>('export_commit_as_patch', { path, commitId, destPath });

export const applyPatchFile = (path: string, patchPath: string) =>
  invoke<void>('apply_patch_file', { path, patchPath });

// Status
export const getStatus = (path: string) =>
  invoke<WorkingTreeStatus>('get_status', { path });

export const stageFile = (path: string, filePath: string) =>
  invoke<void>('stage_file', { path, filePath });

export const unstageFile = (path: string, filePath: string) =>
  invoke<void>('unstage_file', { path, filePath });

export const stageAll = (path: string) =>
  invoke<void>('stage_all', { path });

export const unstageAll = (path: string) =>
  invoke<void>('unstage_all', { path });

export const discardFile = (path: string, filePath: string) =>
  invoke<void>('discard_file', { path, filePath });

export const deleteFile = (path: string, filePath: string) =>
  invoke<void>('delete_file', { path, filePath });

export const stageHunk = (
  path: string,
  filePath: string,
  oldStart: number,
  oldLines: number,
  newStart: number,
  newLines: number,
  header: string,
  lines: string[],
) => invoke<void>('stage_hunk', { path, filePath, oldStart, oldLines, newStart, newLines, header, lines });

export const unstageHunk = (
  path: string,
  filePath: string,
  oldStart: number,
  oldLines: number,
  newStart: number,
  newLines: number,
  header: string,
  lines: string[],
) => invoke<void>('unstage_hunk', { path, filePath, oldStart, oldLines, newStart, newLines, header, lines });

export const stageLines = (
  path: string,
  filePath: string,
  oldStart: number,
  oldLines: number,
  newStart: number,
  newLines: number,
  lines: string[],
  selected: number[],
) => invoke<void>('stage_lines', { path, filePath, oldStart, oldLines, newStart, newLines, lines, selected });

export const unstageLines = (
  path: string,
  filePath: string,
  oldStart: number,
  oldLines: number,
  newStart: number,
  newLines: number,
  lines: string[],
  selected: number[],
) => invoke<void>('unstage_lines', { path, filePath, oldStart, oldLines, newStart, newLines, lines, selected });

export const addToGitignore = (path: string, pattern: string) =>
  invoke<void>('add_to_gitignore', { path, pattern });

// Stash
export const stashList = (path: string) =>
  invoke<StashEntry[]>('stash_list', { path });

export const stashSave = (path: string, message: string, includeUntracked?: boolean) =>
  invoke<void>('stash_save', { path, message, includeUntracked: includeUntracked ?? null });

export const stashPop = (path: string, index: number) =>
  invoke<void>('stash_pop', { path, index });

export const stashApply = (path: string, index: number) =>
  invoke<void>('stash_apply', { path, index });

export const stashDiff = (path: string, stashCommitId: string) =>
  invoke<DiffFile[]>('stash_diff', { path, stashCommitId });

export const stashDrop = (path: string, index: number) =>
  invoke<void>('stash_drop', { path, index });

// Blame
export const getBlame = (path: string, filePath: string) =>
  invoke<BlameInfo>('get_blame', { path, filePath });

// Search
export const searchCommits = (path: string, query: string, maxResults: number) =>
  invoke<CommitInfo[]>('search_commits', { path, query, maxResults });

// Theme
export const loadUserThemes = () =>
  invoke<Theme[]>('load_user_themes');

export const saveUserTheme = (themeData: Theme) =>
  invoke<void>('save_user_theme', { themeData });

export const deleteUserTheme = (name: string) =>
  invoke<void>('delete_user_theme', { name });

// Recent repos
export const loadRecentRepos = () =>
  invoke<RecentRepo[]>('load_recent_repos');

export const addRecentRepo = (path: string, name: string) =>
  invoke<RecentRepo[]>('add_recent_repo', { path, name });

export const removeRecentRepo = (path: string) =>
  invoke<RecentRepo[]>('remove_recent_repo', { path });

// File history
export const fileHistory = (path: string, filePath: string, limit: number) =>
  invoke<CommitInfo[]>('file_history', { path, filePath, limit });

// Cherry-pick
export const cherryPickCommit = (path: string, commitId: string) =>
  invoke<string>('cherry_pick_commit', { path, commitId });

// Tags
export const createTag = (path: string, name: string, commitId: string, message?: string) =>
  invoke<void>('create_tag', { path, name, commitId, message: message ?? null });

export const deleteTag = (path: string, name: string) =>
  invoke<void>('delete_tag', { path, name });

// Config
export const getConfigEntries = (path: string) =>
  invoke<ConfigEntry[]>('get_config_entries', { path });

export const setConfigEntry = (path: string, key: string, value: string) =>
  invoke<void>('set_config_entry', { path, key, value });

export const deleteConfigEntry = (path: string, key: string) =>
  invoke<void>('delete_config_entry', { path, key });

// Submodules
export const listSubmodules = (path: string) =>
  invoke<SubmoduleInfo[]>('list_submodules', { path });

// Reflog
export const getReflog = (path: string, limit: number) =>
  invoke<ReflogEntry[]>('get_reflog', { path, limit });

// Rebase
export const rebaseOnto = (path: string, upstreamRef: string) =>
  invoke<string>('rebase_onto', { path, upstreamRef });

export const rebaseAbort = (path: string) =>
  invoke<void>('rebase_abort', { path });

export const rebaseContinue = (path: string) =>
  invoke<string>('rebase_continue', { path });

export const squashCommits = (path: string, count: number, message: string) =>
  invoke<string>('squash_commits', { path, count, message });

// Interactive rebase
export const startInteractiveRebase = (path: string, baseCommitId: string, todo: RebaseTodoItem[]) =>
  invoke<string>('start_interactive_rebase', { path, baseCommitId, todo });

export const interactiveRebaseContinue = (path: string) =>
  invoke<string>('interactive_rebase_continue', { path });

export const interactiveRebaseAbort = (path: string) =>
  invoke<void>('interactive_rebase_abort', { path });

export const getInteractiveRebaseStatus = (path: string) =>
  invoke<InteractiveRebaseStatus>('get_interactive_rebase_status', { path });

// Force push
export const forcePush = (path: string, remoteName: string, credentials?: Credentials) =>
  invoke<void>('force_push', { path, remoteName, credentials });

// Force delete branch
export const forceDeleteBranch = (path: string, name: string) =>
  invoke<void>('force_delete_branch', { path, name });

// Remote management
export const addRemote = (path: string, name: string, url: string) =>
  invoke<void>('add_remote', { path, name, url });

export const removeRemote = (path: string, name: string) =>
  invoke<void>('remove_remote', { path, name });

export const renameRemote = (path: string, oldName: string, newName: string) =>
  invoke<void>('rename_remote', { path, oldName, newName });

// Set upstream
export const setUpstream = (path: string, branchName: string, upstream?: string) =>
  invoke<void>('set_upstream', { path, branchName, upstream: upstream ?? null });

// Shell / OS integration
export const openInFileManager = (path: string) =>
  invoke<void>('open_in_file_manager', { path });

export const openInDefaultApp = (path: string) =>
  invoke<void>('open_in_default_app', { path });

export const openTerminal = (path: string) =>
  invoke<void>('open_terminal', { path });

// File watcher
export const startWatching = (path: string) =>
  invoke<void>('start_watching', { path });

export const stopWatching = () =>
  invoke<void>('stop_watching');

// Conflict resolution
export const getConflictDiff = (path: string, filePath: string) =>
  invoke<ConflictFile>('get_conflict_diff', { path, filePath });

export const resolveConflictOursTheirs = (path: string, filePath: string, useOurs: boolean) =>
  invoke<void>('resolve_conflict_ours_theirs', { path, filePath, useOurs });

export const saveResolvedConflict = (path: string, filePath: string, content: string) =>
  invoke<void>('save_resolved_conflict', { path, filePath, content });
