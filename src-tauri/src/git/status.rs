use git2::{Repository, StatusOptions};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use super::error::GitError;
use super::types::{FileStatus, FileStatusType, WorkingTreeStatus};

pub fn get_status(path: &str) -> Result<WorkingTreeStatus, GitError> {
    let repo = Repository::open(path)?;
    let mut opts = StatusOptions::new();
    opts.include_untracked(true)
        .recurse_untracked_dirs(true)
        .renames_head_to_index(true)
        .renames_index_to_workdir(true);

    let statuses = repo.statuses(Some(&mut opts))?;
    let mut staged = Vec::new();
    let mut unstaged = Vec::new();
    let mut untracked = Vec::new();

    for entry in statuses.iter() {
        let path = entry.path().unwrap_or("").to_string();
        let status = entry.status();

        if status.contains(git2::Status::WT_NEW) {
            untracked.push(path.clone());
        }

        // Staged changes
        if status.intersects(
            git2::Status::INDEX_NEW
                | git2::Status::INDEX_MODIFIED
                | git2::Status::INDEX_DELETED
                | git2::Status::INDEX_RENAMED
                | git2::Status::INDEX_TYPECHANGE,
        ) {
            let file_status = if status.contains(git2::Status::INDEX_NEW) {
                FileStatusType::New
            } else if status.contains(git2::Status::INDEX_MODIFIED) {
                FileStatusType::Modified
            } else if status.contains(git2::Status::INDEX_DELETED) {
                FileStatusType::Deleted
            } else if status.contains(git2::Status::INDEX_RENAMED) {
                FileStatusType::Renamed
            } else {
                FileStatusType::Typechange
            };

            let old_path = entry
                .head_to_index()
                .and_then(|d| d.old_file().path().map(|p| p.to_string_lossy().to_string()));

            staged.push(FileStatus {
                path: path.clone(),
                status: file_status,
                old_path,
            });
        }

        // Unstaged changes (working tree)
        if status.intersects(
            git2::Status::WT_MODIFIED
                | git2::Status::WT_DELETED
                | git2::Status::WT_RENAMED
                | git2::Status::WT_TYPECHANGE,
        ) {
            let file_status = if status.contains(git2::Status::WT_MODIFIED) {
                FileStatusType::Modified
            } else if status.contains(git2::Status::WT_DELETED) {
                FileStatusType::Deleted
            } else if status.contains(git2::Status::WT_RENAMED) {
                FileStatusType::Renamed
            } else {
                FileStatusType::Typechange
            };

            unstaged.push(FileStatus {
                path: path.clone(),
                status: file_status,
                old_path: None,
            });
        }

        // Conflicts
        if status.contains(git2::Status::CONFLICTED) {
            unstaged.push(FileStatus {
                path: path.clone(),
                status: FileStatusType::Conflicted,
                old_path: None,
            });
        }
    }

    Ok(WorkingTreeStatus {
        staged,
        unstaged,
        untracked,
    })
}

pub fn is_clean(path: &str) -> Result<bool, GitError> {
    let status = get_status(path)?;
    Ok(status.staged.is_empty() && status.unstaged.is_empty() && status.untracked.is_empty())
}

pub fn stage_file(path: &str, file_path: &str) -> Result<(), GitError> {
    let repo = Repository::open(path)?;
    let mut index = repo.index()?;
    index.add_path(std::path::Path::new(file_path))?;
    index.write()?;
    Ok(())
}

pub fn unstage_file(path: &str, file_path: &str) -> Result<(), GitError> {
    let repo = Repository::open(path)?;
    let head_commit = repo.head()?.peel_to_commit()?;
    repo.reset_default(Some(head_commit.as_object()), [file_path])?;
    Ok(())
}

pub fn stage_all(path: &str) -> Result<(), GitError> {
    let repo = Repository::open(path)?;
    let mut index = repo.index()?;
    index.add_all(["*"].iter(), git2::IndexAddOption::DEFAULT, None)?;
    index.write()?;
    Ok(())
}

pub fn unstage_all(path: &str) -> Result<(), GitError> {
    let repo = Repository::open(path)?;
    let head_commit = repo.head()?.peel_to_commit()?;
    repo.reset_default(Some(head_commit.as_object()), ["*"])?;
    Ok(())
}

pub fn discard_file(path: &str, file_path: &str) -> Result<(), GitError> {
    let repo = Repository::open(path)?;
    let mut checkout = git2::build::CheckoutBuilder::new();
    checkout.path(file_path).force();
    repo.checkout_head(Some(&mut checkout))?;
    Ok(())
}

pub fn delete_file(repo_path: &str, file_path: &str) -> Result<(), GitError> {
    let full_path = Path::new(repo_path).join(file_path);
    std::fs::remove_file(&full_path)?;
    Ok(())
}

pub fn stage_hunk(
    path: &str,
    file_path: &str,
    hunk: &super::types::HunkApplyParams,
) -> Result<(), GitError> {
    let repo = Repository::open(path)?;
    let patch = build_hunk_patch(file_path, hunk.old_start, hunk.old_lines, hunk.new_start, hunk.new_lines, &hunk.lines);
    let diff = git2::Diff::from_buffer(patch.as_bytes())?;
    repo.apply(&diff, git2::ApplyLocation::Index, None)?;
    Ok(())
}

pub fn unstage_hunk(
    path: &str,
    file_path: &str,
    hunk: &super::types::HunkApplyParams,
) -> Result<(), GitError> {
    let repo = Repository::open(path)?;
    // Reverse patch: swap old/new and flip +/-
    let reversed_lines = reverse_hunk_lines(&hunk.lines);
    let patch = build_hunk_patch(file_path, hunk.new_start, hunk.new_lines, hunk.old_start, hunk.old_lines, &reversed_lines);
    let diff = git2::Diff::from_buffer(patch.as_bytes())?;
    repo.apply(&diff, git2::ApplyLocation::Index, None)?;
    Ok(())
}

/// Stage only the selected lines of a hunk from the unstaged (index → workdir) diff.
/// `selected` holds indices into `hunk.lines`; only `+`/`-` lines are meaningful.
pub fn stage_lines(
    path: &str,
    file_path: &str,
    hunk: &super::types::HunkApplyParams,
    selected: &[usize],
) -> Result<(), GitError> {
    let (lines, old_lines, new_lines) = filter_hunk_lines(&hunk.lines, selected)
        .ok_or_else(|| GitError::General("No changed lines selected".into()))?;
    apply_to_index(path, file_path, hunk.old_start, old_lines, hunk.new_start, new_lines, &lines)
}

/// Unstage only the selected lines of a hunk from the staged (HEAD → index) diff.
pub fn unstage_lines(
    path: &str,
    file_path: &str,
    hunk: &super::types::HunkApplyParams,
    selected: &[usize],
) -> Result<(), GitError> {
    // Reversing keeps line positions, so indices into `hunk.lines` stay valid.
    let reversed = reverse_hunk_lines(&hunk.lines);
    let (lines, old_lines, new_lines) = filter_hunk_lines(&reversed, selected)
        .ok_or_else(|| GitError::General("No changed lines selected".into()))?;
    // The reversed patch's preimage is the index side (the staged diff's "new" side).
    apply_to_index(path, file_path, hunk.new_start, old_lines, hunk.old_start, new_lines, &lines)
}

fn apply_to_index(
    path: &str,
    file_path: &str,
    old_start: u32,
    old_lines: u32,
    new_start: u32,
    new_lines: u32,
    lines: &[String],
) -> Result<(), GitError> {
    let repo = Repository::open(path)?;
    let patch = build_hunk_patch(file_path, old_start, old_lines, new_start, new_lines, lines);
    let diff = git2::Diff::from_buffer(patch.as_bytes())?;
    repo.apply(&diff, git2::ApplyLocation::Index, None)?;
    Ok(())
}

fn reverse_hunk_lines(lines: &[String]) -> Vec<String> {
    lines.iter().map(|line| {
        if let Some(rest) = line.strip_prefix('+') {
            format!("-{rest}")
        } else if let Some(rest) = line.strip_prefix('-') {
            format!("+{rest}")
        } else {
            line.clone()
        }
    }).collect()
}

/// Reduce a hunk to the selected changes, the way `git add -p` line editing does:
/// an unselected `-` line is kept as context (it stays in the target), an
/// unselected `+` line is dropped (it stays out of the target).
/// Returns the new lines plus recomputed old/new line counts, or `None` if no
/// `+`/`-` line was selected.
fn filter_hunk_lines(lines: &[String], selected: &[usize]) -> Option<(Vec<String>, u32, u32)> {
    let mut out = Vec::with_capacity(lines.len());
    let (mut old_count, mut new_count) = (0u32, 0u32);
    let mut any_change = false;
    for (i, line) in lines.iter().enumerate() {
        let is_selected = selected.contains(&i);
        if line.starts_with('+') {
            if is_selected {
                out.push(line.clone());
                new_count += 1;
                any_change = true;
            }
        } else if let Some(rest) = line.strip_prefix('-') {
            if is_selected {
                out.push(line.clone());
                old_count += 1;
                any_change = true;
            } else {
                out.push(format!(" {rest}"));
                old_count += 1;
                new_count += 1;
            }
        } else {
            out.push(line.clone());
            old_count += 1;
            new_count += 1;
        }
    }
    any_change.then_some((out, old_count, new_count))
}

fn build_hunk_patch(file_path: &str, old_start: u32, old_lines: u32, new_start: u32, new_lines: u32, lines: &[String]) -> String {
    let mut patch = String::new();
    patch.push_str(&format!("diff --git a/{file_path} b/{file_path}\n"));
    patch.push_str(&format!("--- a/{file_path}\n"));
    patch.push_str(&format!("+++ b/{file_path}\n"));
    patch.push_str(&format!("@@ -{old_start},{old_lines} +{new_start},{new_lines} @@\n"));
    for line in lines {
        patch.push_str(line);
        // Diff lines carry their own '\n'; one without it is the last line of a
        // file that has no trailing newline, which git marks explicitly.
        if !line.ends_with('\n') {
            patch.push_str("\n\\ No newline at end of file\n");
        }
    }
    patch
}

pub fn add_to_gitignore(repo_path: &str, pattern: &str) -> Result<(), GitError> {
    let gitignore_path = Path::new(repo_path).join(".gitignore");

    // Read existing content to check for duplicates and trailing newline
    let existing = std::fs::read_to_string(&gitignore_path).unwrap_or_default();
    if existing.lines().any(|line| line.trim() == pattern.trim()) {
        return Ok(());
    }

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&gitignore_path)?;

    // Ensure we start on a new line
    if !existing.is_empty() && !existing.ends_with('\n') {
        writeln!(file)?;
    }
    writeln!(file, "{}", pattern)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn init_repo_with_commit() -> (tempfile::TempDir, String) {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().to_str().unwrap().to_string();
        let repo = git2::Repository::init(&path).unwrap();
        let sig = git2::Signature::now("Test User", "test@test.com").unwrap();
        let tree_id = repo.index().unwrap().write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "Initial commit", &tree, &[]).unwrap();
        (dir, path)
    }

    fn write_file(repo_path: &str, name: &str, content: &str) {
        let p = std::path::Path::new(repo_path).join(name);
        let mut f = std::fs::File::create(&p).unwrap();
        f.write_all(content.as_bytes()).unwrap();
    }

    #[test]
    fn test_get_status_clean_repo() {
        let (_dir, path) = init_repo_with_commit();
        let status = get_status(&path).unwrap();
        assert!(status.staged.is_empty());
        assert!(status.unstaged.is_empty());
        assert!(status.untracked.is_empty());
    }

    #[test]
    fn test_is_clean_true_for_fresh_repo() {
        let (_dir, path) = init_repo_with_commit();
        assert!(is_clean(&path).unwrap());
    }

    #[test]
    fn test_is_clean_false_with_untracked_file() {
        let (_dir, path) = init_repo_with_commit();
        write_file(&path, "new_file.txt", "hello");
        assert!(!is_clean(&path).unwrap());
    }

    #[test]
    fn test_is_clean_false_with_staged_file() {
        let (_dir, path) = init_repo_with_commit();
        write_file(&path, "staged.txt", "content");
        stage_file(&path, "staged.txt").unwrap();
        assert!(!is_clean(&path).unwrap());
    }

    #[test]
    fn test_untracked_file_appears_in_status() {
        let (_dir, path) = init_repo_with_commit();
        write_file(&path, "new_file.txt", "hello");
        let status = get_status(&path).unwrap();
        assert!(status.untracked.contains(&"new_file.txt".to_string()));
    }

    #[test]
    fn test_stage_file_moves_to_staged() {
        let (_dir, path) = init_repo_with_commit();
        write_file(&path, "staged.txt", "content");
        stage_file(&path, "staged.txt").unwrap();
        let status = get_status(&path).unwrap();
        assert!(!status.staged.is_empty());
        assert_eq!(status.staged[0].path, "staged.txt");
        assert!(matches!(status.staged[0].status, FileStatusType::New));
    }

    #[test]
    fn test_stage_file_not_in_untracked() {
        let (_dir, path) = init_repo_with_commit();
        write_file(&path, "staged.txt", "content");
        stage_file(&path, "staged.txt").unwrap();
        let status = get_status(&path).unwrap();
        assert!(!status.untracked.contains(&"staged.txt".to_string()));
    }

    #[test]
    fn test_stage_all_stages_multiple_files() {
        let (_dir, path) = init_repo_with_commit();
        write_file(&path, "a.txt", "a");
        write_file(&path, "b.txt", "b");
        stage_all(&path).unwrap();
        let status = get_status(&path).unwrap();
        assert_eq!(status.staged.len(), 2);
    }

    #[test]
    fn test_add_to_gitignore_creates_entry() {
        let (_dir, path) = init_repo_with_commit();
        add_to_gitignore(&path, "*.log").unwrap();
        let content =
            std::fs::read_to_string(std::path::Path::new(&path).join(".gitignore")).unwrap();
        assert!(content.contains("*.log"));
    }

    #[test]
    fn test_add_to_gitignore_no_duplicate() {
        let (_dir, path) = init_repo_with_commit();
        add_to_gitignore(&path, "*.log").unwrap();
        add_to_gitignore(&path, "*.log").unwrap();
        let content =
            std::fs::read_to_string(std::path::Path::new(&path).join(".gitignore")).unwrap();
        let count = content.lines().filter(|l| l.trim() == "*.log").count();
        assert_eq!(count, 1);
    }

    #[test]
    fn test_add_multiple_patterns_to_gitignore() {
        let (_dir, path) = init_repo_with_commit();
        add_to_gitignore(&path, "*.log").unwrap();
        add_to_gitignore(&path, "target/").unwrap();
        let content =
            std::fs::read_to_string(std::path::Path::new(&path).join(".gitignore")).unwrap();
        assert!(content.contains("*.log"));
        assert!(content.contains("target/"));
    }

    #[test]
    fn test_delete_file_removes_it() {
        let (_dir, path) = init_repo_with_commit();
        write_file(&path, "to_delete.txt", "bye");
        delete_file(&path, "to_delete.txt").unwrap();
        assert!(!std::path::Path::new(&path).join("to_delete.txt").exists());
    }

    /// Write, stage, and commit a file on top of the existing HEAD.
    fn commit_file(repo_path: &str, name: &str, content: &str) {
        write_file(repo_path, name, content);
        stage_file(repo_path, name).unwrap();
        let repo = git2::Repository::open(repo_path).unwrap();
        let sig = git2::Signature::now("Test User", "test@test.com").unwrap();
        let parent = repo.head().unwrap().peel_to_commit().unwrap();
        let tree_id = repo.index().unwrap().write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "add file", &tree, &[&parent])
            .unwrap();
    }

    #[test]
    fn test_unstage_file_moves_back() {
        let (_dir, path) = init_repo_with_commit();
        commit_file(&path, "tracked.txt", "original");
        write_file(&path, "tracked.txt", "modified");
        stage_file(&path, "tracked.txt").unwrap();
        assert!(!get_status(&path).unwrap().staged.is_empty());
        unstage_file(&path, "tracked.txt").unwrap();
        let status = get_status(&path).unwrap();
        assert!(status.staged.is_empty());
        assert!(status.unstaged.iter().any(|f| f.path == "tracked.txt"));
    }

    #[test]
    fn test_unstage_all_clears_staged() {
        let (_dir, path) = init_repo_with_commit();
        write_file(&path, "a.txt", "a");
        write_file(&path, "b.txt", "b");
        stage_file(&path, "a.txt").unwrap();
        stage_file(&path, "b.txt").unwrap();
        assert_eq!(get_status(&path).unwrap().staged.len(), 2);
        unstage_all(&path).unwrap();
        assert!(get_status(&path).unwrap().staged.is_empty());
    }

    #[test]
    fn test_discard_file_reverts_to_head() {
        let (_dir, path) = init_repo_with_commit();
        commit_file(&path, "revert.txt", "original content");
        write_file(&path, "revert.txt", "changed content");
        discard_file(&path, "revert.txt").unwrap();
        let content =
            std::fs::read_to_string(std::path::Path::new(&path).join("revert.txt")).unwrap();
        assert_eq!(content, "original content");
    }

    #[test]
    fn test_get_status_modified_unstaged() {
        let (_dir, path) = init_repo_with_commit();
        commit_file(&path, "mod.txt", "original");
        write_file(&path, "mod.txt", "changed");
        let status = get_status(&path).unwrap();
        let modified = status.unstaged.iter().find(|f| f.path == "mod.txt");
        assert!(modified.is_some());
        assert!(matches!(modified.unwrap().status, FileStatusType::Modified));
    }

    #[test]
    fn test_stage_hunk_stages_partial_change() {
        let (_dir, path) = init_repo_with_commit();
        commit_file(&path, "file.txt", "line1\nline2\nline3\n");
        write_file(&path, "file.txt", "line1\nmodified\nline3\n");

        let hunk = super::super::types::HunkApplyParams {
            old_start: 1,
            old_lines: 3,
            new_start: 1,
            new_lines: 3,
            lines: vec![
                " line1\n".to_string(),
                "-line2\n".to_string(),
                "+modified\n".to_string(),
                " line3\n".to_string(),
            ],
        };

        stage_hunk(&path, "file.txt", &hunk).unwrap();

        let status = get_status(&path).unwrap();
        assert!(status.staged.iter().any(|f| f.path == "file.txt"));
    }

    #[test]
    fn test_unstage_hunk_reverses_staged_change() {
        let (_dir, path) = init_repo_with_commit();
        commit_file(&path, "file.txt", "line1\nline2\nline3\n");
        write_file(&path, "file.txt", "line1\nmodified\nline3\n");

        // Stage the whole file first
        stage_file(&path, "file.txt").unwrap();
        assert!(!get_status(&path).unwrap().staged.is_empty());

        // Unstage the hunk
        let hunk = super::super::types::HunkApplyParams {
            old_start: 1,
            old_lines: 3,
            new_start: 1,
            new_lines: 3,
            lines: vec![
                " line1\n".to_string(),
                "-line2\n".to_string(),
                "+modified\n".to_string(),
                " line3\n".to_string(),
            ],
        };

        unstage_hunk(&path, "file.txt", &hunk).unwrap();

        let status = get_status(&path).unwrap();
        assert!(status.staged.is_empty(), "staged should be empty after unstaging the hunk");
        assert!(status.unstaged.iter().any(|f| f.path == "file.txt"), "file should appear in unstaged");
    }

    fn index_content(path: &str, file: &str) -> String {
        let repo = Repository::open(path).unwrap();
        let index = repo.index().unwrap();
        let entry = index.get_path(std::path::Path::new(file), 0).unwrap();
        let blob = repo.find_blob(entry.id).unwrap();
        String::from_utf8(blob.content().to_vec()).unwrap()
    }

    /// One hunk with two independent changes: b→B and d→DD.
    /// (Replacement lines differ in length from the originals to avoid racy-git.)
    fn two_change_hunk() -> super::super::types::HunkApplyParams {
        super::super::types::HunkApplyParams {
            old_start: 1,
            old_lines: 4,
            new_start: 1,
            new_lines: 4,
            lines: vec![
                " a\n".to_string(),
                "-b\n".to_string(),
                "+BB\n".to_string(),
                " c\n".to_string(),
                "-d\n".to_string(),
                "+DD\n".to_string(),
            ],
        }
    }

    #[test]
    fn test_stage_lines_stages_only_selected_change() {
        let (_dir, path) = init_repo_with_commit();
        commit_file(&path, "file.txt", "a\nb\nc\nd\n");
        write_file(&path, "file.txt", "a\nBB\nc\nDD\n");

        stage_lines(&path, "file.txt", &two_change_hunk(), &[1, 2]).unwrap();

        assert_eq!(index_content(&path, "file.txt"), "a\nBB\nc\nd\n");
        let status = get_status(&path).unwrap();
        assert!(status.staged.iter().any(|f| f.path == "file.txt"));
        assert!(status.unstaged.iter().any(|f| f.path == "file.txt"), "rest stays unstaged");
    }

    #[test]
    fn test_stage_lines_deletion_only_keeps_unselected_addition_out() {
        let (_dir, path) = init_repo_with_commit();
        commit_file(&path, "file.txt", "a\nb\nc\nd\n");
        write_file(&path, "file.txt", "a\nBB\nc\nDD\n");

        // Select only "-b": b is removed, "+BB" is not added.
        stage_lines(&path, "file.txt", &two_change_hunk(), &[1]).unwrap();

        assert_eq!(index_content(&path, "file.txt"), "a\nc\nd\n");
    }

    #[test]
    fn test_stage_lines_twice_reaches_full_change() {
        let (_dir, path) = init_repo_with_commit();
        commit_file(&path, "file.txt", "a\nb\nc\nd\n");
        write_file(&path, "file.txt", "a\nBB\nc\nDD\n");

        stage_lines(&path, "file.txt", &two_change_hunk(), &[1, 2]).unwrap();

        // Stage the rest from the freshly computed unstaged diff, as the UI would.
        let diff = crate::git::diff::get_working_diff(&path, "file.txt", false).unwrap();
        assert_eq!(diff.hunks.len(), 1);
        let h = &diff.hunks[0];
        let lines: Vec<String> = h.lines.iter().map(|l| {
            let prefix = match l.line_type {
                super::super::types::DiffLineType::Addition => '+',
                super::super::types::DiffLineType::Deletion => '-',
                _ => ' ',
            };
            format!("{prefix}{}", l.content)
        }).collect();
        let selected: Vec<usize> = (0..lines.len()).filter(|&i| !lines[i].starts_with(' ')).collect();
        let params = super::super::types::HunkApplyParams {
            old_start: h.old_start, old_lines: h.old_lines,
            new_start: h.new_start, new_lines: h.new_lines, lines,
        };
        stage_lines(&path, "file.txt", &params, &selected).unwrap();

        assert_eq!(index_content(&path, "file.txt"), "a\nBB\nc\nDD\n");
        assert!(get_status(&path).unwrap().unstaged.is_empty());
    }

    #[test]
    fn test_unstage_lines_unstages_only_selected_change() {
        let (_dir, path) = init_repo_with_commit();
        commit_file(&path, "file.txt", "a\nb\nc\nd\n");
        write_file(&path, "file.txt", "a\nBB\nc\nDD\n");
        stage_file(&path, "file.txt").unwrap();

        // Unstage the d→DD change only.
        unstage_lines(&path, "file.txt", &two_change_hunk(), &[4, 5]).unwrap();

        assert_eq!(index_content(&path, "file.txt"), "a\nBB\nc\nd\n");
    }

    #[test]
    fn test_stage_lines_without_changed_selection_errors() {
        let (_dir, path) = init_repo_with_commit();
        commit_file(&path, "file.txt", "a\nb\nc\nd\n");
        write_file(&path, "file.txt", "a\nBB\nc\nDD\n");

        assert!(stage_lines(&path, "file.txt", &two_change_hunk(), &[]).is_err());
        // Context lines alone are not a change.
        assert!(stage_lines(&path, "file.txt", &two_change_hunk(), &[0, 3]).is_err());
        assert_eq!(index_content(&path, "file.txt"), "a\nb\nc\nd\n");
    }

    #[test]
    fn test_stage_hunk_and_lines_without_trailing_newline() {
        let (_dir, path) = init_repo_with_commit();
        commit_file(&path, "file.txt", "a\nb\nc");
        write_file(&path, "file.txt", "a\nBB\nc");

        // As the UI sends it: the last context line has no '\n'.
        let lines = vec![" a\n".to_string(), "-b\n".to_string(), "+BB\n".to_string(), " c".to_string()];
        let hunk = super::super::types::HunkApplyParams {
            old_start: 1, old_lines: 3, new_start: 1, new_lines: 3, lines,
        };

        stage_lines(&path, "file.txt", &hunk, &[1]).unwrap();
        assert_eq!(index_content(&path, "file.txt"), "a\nc");

        stage_file(&path, "file.txt").unwrap();
        unstage_hunk(&path, "file.txt", &hunk).unwrap();
        assert_eq!(index_content(&path, "file.txt"), "a\nb\nc");

        stage_hunk(&path, "file.txt", &hunk).unwrap();
        assert_eq!(index_content(&path, "file.txt"), "a\nBB\nc");
    }

    #[test]
    fn test_filter_hunk_lines_counts() {
        let lines = two_change_hunk().lines;
        let (out, old, new) = filter_hunk_lines(&lines, &[2]).unwrap();
        // "-b" becomes context, "+BB" kept, "-d" becomes context, "+DD" dropped.
        assert_eq!(out, vec![" a\n", " b\n", "+BB\n", " c\n", " d\n"]);
        assert_eq!((old, new), (4, 5));
    }

    #[test]
    fn test_build_hunk_patch_format() {
        let patch = build_hunk_patch("test.txt", 1, 3, 1, 3, &[
            " context\n".to_string(),
            "-old\n".to_string(),
            "+new\n".to_string(),
            " context2\n".to_string(),
        ]);
        assert!(patch.contains("diff --git a/test.txt b/test.txt"));
        assert!(patch.contains("--- a/test.txt"));
        assert!(patch.contains("+++ b/test.txt"));
        assert!(patch.contains("@@ -1,3 +1,3 @@"));
        assert!(patch.contains("-old"));
        assert!(patch.contains("+new"));
    }
}

