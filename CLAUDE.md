# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## What is SnazzGit?

A cross-platform Git GUI client built with Tauri 2 (Rust backend) + Svelte 5 (frontend) + Tailwind CSS 4. Uses git2 for all git operations - no shell git commands. The only external processes spawned are `gpg` (commit signing, `git/sign.rs`) and terminal/file-manager launchers (`commands/shell.rs`).

`MISSING_FEATURES.md` tracks the tiered feature roadmap.

## Commands

```bash
# Development (starts both Rust backend and Vite dev server)
cargo tauri dev

# Production build (outputs .deb, .rpm in src-tauri/target/release/bundle/)
cargo tauri build

# Frontend only
npm run build          # Vite build
npm run check          # svelte-check + TypeScript

# Rust only
cd src-tauri && cargo build
cd src-tauri && cargo clippy -- -D warnings   # CI fails on any clippy warning

# Bump version in Cargo.toml, package.json, tauri.conf.json together
./scripts/bump-version.sh 0.2.0

# Generate a multi-branch demo repo (for manual testing and README screenshots)
./scripts/make-demo-repo.sh            # creates ../snazzgit-demo-repo
```

CI (`.github/workflows/`): `ci.yml` runs `npm run check` + clippy with `-D warnings`; `test.yml` runs Rust tests via `cargo llvm-cov --lib` and TS tests via `npm run test:coverage`.

## Testing

```bash
cd src-tauri && cargo test                     # all Rust tests
cd src-tauri && cargo test stash               # Rust tests whose name contains "stash"
cd src-tauri && cargo test git::diff::tests    # one module's tests
cd src-tauri && cargo llvm-cov --lib           # with coverage

npm test                                       # all TS tests (vitest, jsdom)
npx vitest run src/lib/utils/graph.test.ts     # one TS file
npx vitest run -t "some test name"             # by test name
```

TS tests are colocated as `src/**/*.test.ts`; `vitest.config.ts` defines the `$lib` alias. Run `npm run prepare` (svelte-kit sync) first if `.svelte-kit` types are missing.

### Rust test structure

- **`git/`** — Unit tests embedded in each module via `#[cfg(test)]`. Use `tempfile::TempDir` + `git2::Repository::init()` for isolated repos.
- **`commands/`** — Each command file has a `#[cfg(test)]` block. Command functions are plain `async fn` and can be called directly with `#[tokio::test]` — no Tauri runtime needed.
- **`commands/remotes.rs`** and **`commands/clone.rs`** — Not unit-tested (require `AppHandle` for progress events).

When writing new command tests, use the same `init_repo_with_commit()` helper pattern already present in each file.

### Test isolation pitfalls (these have caused CI-only flakes)

- **Process-global state**: `cargo test` runs tests in parallel threads of one process. Never `std::env::set_var` (e.g. `HOME`) in multiple tests — merge such scenarios into one sequential test (see `commands/recent.rs`).
- **Real OS side effects**: don't call `opener::open` or spawn GUI/terminal processes in tests, and don't assert on what is or isn't installed on the host. Extract the pure logic into a helper and test that.
- **Racy git**: when a test writes, commits, then rewrites a file, use before/after contents of *different lengths* — same size within one mtime tick can make git report the file unchanged.

## Architecture

### IPC Boundary (the critical seam)

The frontend calls Rust via Tauri's `invoke()`. The full contract is defined in three places that must stay in sync:

1. **Rust command handlers** — `src-tauri/src/commands/*.rs` — `#[tauri::command]` functions registered in `lib.rs`
2. **TypeScript IPC bindings** — `src/lib/utils/tauri.ts` — typed `invoke()` wrappers
3. **Shared types** — Rust: `src-tauri/src/git/types.rs`, TS: `src/lib/types/index.ts`

When adding/changing a command: update all three layers. Command names use `snake_case` in Rust, matching the invoke string in TS.

### Rust Backend (`src-tauri/src/`)

Two-layer separation:
- **`git/`** — Pure git2 logic, no Tauri dependency. Each file maps to a domain (commit, branch, diff, status, stash, blame, search, remote, graph, rebase, reflog, tag, conflict, config, submodule, credentials, sign, watcher). Error type in `git/error.rs` uses `thiserror`.
- **`commands/`** — Thin Tauri IPC wrappers that call into `git/`. Every command uses `tokio::task::spawn_blocking` because `git2::Repository` is not `Send`.
- **`theme.rs`** / **`recent.rs`** — App-level persistence outside any repo: user themes at `~/.config/snazzgit/themes/`, `recent-repos.json`. Both use `directories::ProjectDirs` config dir, which derives from `HOME` on Linux (why tests override `HOME`, see above).

Key pattern: `git2::Repository` is opened fresh in each `spawn_blocking` closure (the repo path is passed as a String, not stored).

### Frontend (`src/lib/`)

- **`stores/repo.ts`** — Central state. Exports `refreshAll()`, `refreshRepo()`, `refreshCommits()`, `refreshStatus()`, `refreshStashes()`, `setupWatcher()`. All state-modifying UI actions should call the appropriate refresh after completion. The file watcher calls only `refreshStatus()` (not `refreshRepo()`) to avoid full UI re-renders.
- **`stores/theme.ts`** — Theme store. CSS variables are injected at runtime; Tailwind's `@theme` directive maps them.
- **`stores/ui.ts`** — UI state (selected commit, active panel, etc.)
- **`stores/contextmenu.ts`** — Context menu state. Menu entries support submenus via `children` property.
- **`utils/tauri.ts`** — All IPC calls. Components never call `invoke()` directly.
- **`components/`** — Organized by domain: `commit/`, `branch/`, `diff/`, `staging/`, `theme/`, `layout/`, `shared/`.

### Reactivity Pitfall

In `$effect` blocks, avoid depending on full store objects (e.g., `$repoInfo`) when only a primitive field is needed (e.g., the repo path). Use `$derived` to extract the primitive first. Otherwise, the watcher's `refreshStatus()` or any store update that creates a new object reference will re-trigger the effect and cause race conditions with in-flight async calls. See `DiffView.svelte` `repoPath` derived for the pattern.

### Graph Rendering

Commit graph is computed in Rust (`git/graph.rs`), returns `GraphRow[]` with column positions and edges. Frontend renders as SVG. CommitList uses virtual scrolling with 28px row height.

### SvelteKit Config

Uses `adapter-static` with `fallback: 'index.html'`, SSR disabled. This is a single-page Tauri app, not a traditional web app.

## Conventions

- Svelte 5 runes (`$state`, `$derived`, `$effect`) — not legacy `$:` reactive statements
- Tailwind CSS 4 (not v3) — uses `@theme` directive for CSS variable integration
- All Tauri commands are async and return `Result<T, String>` on the command layer
- Theme colors are CSS custom properties (`--color-*`), defined in `src/lib/themes/*.ts`
- The staging area is always visible in the bottom pane when no commit is selected (no toggle button)
- Keyboard shortcuts: Ctrl+K (search), Ctrl+B (branch), Ctrl+D (compare), Ctrl+G (stash), Ctrl+Shift+S (stage all), Ctrl+Shift+U (unstage all), Ctrl+Enter (commit, in message box), Ctrl+A (select all unstaged), Escape (close/deselect)
