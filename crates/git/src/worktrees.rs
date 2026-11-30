//! Linked worktrees: more working folders of the same repository, each on
//! its own branch, as Claude Code makes them in `.claude/worktrees/<name>`.
//! A chat of Claude can work in one while the project's folder stays as it
//! is, and its changes come back with a merge.

use std::path::{Path, PathBuf};

use crate::{GitError, Repo, Result};

/// A working folder of the repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Worktree {
    pub path: PathBuf,
    /// `develop`, or none for a detached HEAD.
    pub branch: Option<String>,
    pub head: String,
    /// The repository's own folder: the first one, which cannot go.
    pub main: bool,
    pub locked: bool,
    /// Its folder is gone: `git worktree prune` forgets it.
    pub prunable: bool,
}

/// Reads `git worktree list --porcelain`: a block of lines per worktree,
/// blocks apart by an empty line, the repository's own folder first.
pub fn parse_worktrees(text: &str) -> Vec<Worktree> {
    let mut found: Vec<Worktree> = Vec::new();
    for block in text.split("\n\n") {
        let mut worktree: Option<Worktree> = None;
        for line in block.lines() {
            let (key, value) = line.split_once(' ').unwrap_or((line, ""));
            match key {
                "worktree" => {
                    worktree = Some(Worktree {
                        path: PathBuf::from(value),
                        branch: None,
                        head: String::new(),
                        main: found.is_empty(),
                        locked: false,
                        prunable: false,
                    })
                }
                "HEAD" => {
                    if let Some(worktree) = &mut worktree {
                        worktree.head = value.to_owned();
                    }
                }
                "branch" => {
                    if let Some(worktree) = &mut worktree {
                        worktree.branch = Some(
                            value
                                .strip_prefix("refs/heads/")
                                .unwrap_or(value)
                                .to_owned(),
                        );
                    }
                }
                "locked" => {
                    if let Some(worktree) = &mut worktree {
                        worktree.locked = true;
                    }
                }
                "prunable" => {
                    if let Some(worktree) = &mut worktree {
                        worktree.prunable = true;
                    }
                }
                _ => {}
            }
        }
        found.extend(worktree);
    }
    found
}

impl Repo {
    /// The repository's working folders, its own first.
    pub fn worktrees(&self) -> Result<Vec<Worktree>> {
        self.run(&["worktree", "list", "--porcelain"])
            .map(|text| parse_worktrees(&text))
    }

    /// Makes a working folder at `path` on a new branch `branch`, which
    /// starts where `base` is.
    pub fn add_worktree(&self, path: &Path, branch: &str, base: &str) -> Result<()> {
        let path = path.to_string_lossy();
        self.run(&["worktree", "add", "-b", branch, &path, base])
            .map(|_| ())
    }

    /// Takes a working folder away; its branch stays, with its commits.
    /// `force` takes it with the changes not committed in it.
    pub fn remove_worktree(&self, path: &Path, force: bool) -> Result<()> {
        let path = path.to_string_lossy();
        let mut args = vec!["worktree", "remove"];
        if force {
            args.push("--force");
        }
        args.push(&path);
        self.run(&args).map(|_| ())
    }

    /// The branch of this folder, none for a detached HEAD.
    pub fn current_branch(&self) -> Option<String> {
        self.run(&["symbolic-ref", "--quiet", "--short", "HEAD"])
            .ok()
            .map(|name| name.trim().to_owned())
            .filter(|name| !name.is_empty())
    }

    /// Whether this folder has changes not committed: they would not come
    /// with a merge, and taking the folder away would lose them.
    pub fn has_uncommitted_changes(&self) -> Result<bool> {
        self.run(&["status", "--porcelain"])
            .map(|text| !text.trim().is_empty())
    }

    /// The repository of another working folder of it.
    pub fn at(&self, folder: &Path) -> Result<Repo> {
        Repo::discover(folder)
            .ok_or_else(|| GitError(format!("{} is not a git folder", folder.display())))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::tests::{git, repository};

    #[test]
    fn the_list_reads_every_kind_of_worktree() {
        let text = "worktree /p/keel\nHEAD 1111\nbranch refs/heads/develop\n\n\
                    worktree /p/keel/.claude/worktrees/calm-tide\nHEAD 2222\nbranch refs/heads/claude/calm-tide\nlocked\n\n\
                    worktree /tmp/gone\nHEAD 3333\ndetached\nprunable gitdir file points to non-existent location\n";
        let list = parse_worktrees(text);
        assert_eq!(list.len(), 3);
        assert!(list[0].main && !list[1].main);
        assert_eq!(list[0].branch.as_deref(), Some("develop"));
        assert_eq!(list[1].branch.as_deref(), Some("claude/calm-tide"));
        assert!(list[1].locked);
        assert_eq!(list[2].branch, None);
        assert!(list[2].prunable);
        assert_eq!(list[2].head, "3333");
    }

    #[test]
    fn a_worktree_works_apart_and_its_changes_come_back() {
        let folder = tempfile::tempdir().unwrap();
        let repo = repository(folder.path());
        let path = repo.root().join(".claude/worktrees/calm-tide");
        repo.add_worktree(&path, "claude/calm-tide", "main")
            .unwrap();
        let list = repo.worktrees().unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[1].branch.as_deref(), Some("claude/calm-tide"));
        assert!(path.join("a.txt").exists());

        // A change committed in the worktree comes back with a merge.
        let worktree = repo.at(&path).unwrap();
        assert_eq!(
            worktree.current_branch().as_deref(),
            Some("claude/calm-tide")
        );
        fs::write(path.join("b.txt"), "nuovo\n").unwrap();
        assert!(worktree.has_uncommitted_changes().unwrap());
        git(&path, &["add", "."]);
        git(&path, &["commit", "-q", "-m", "b"]);
        assert!(!worktree.has_uncommitted_changes().unwrap());
        assert!(!repo.root().join("b.txt").exists());
        repo.merge("claude/calm-tide").unwrap();
        assert_eq!(
            fs::read_to_string(repo.root().join("b.txt")).unwrap(),
            "nuovo\n"
        );

        // Taken away, with a change not committed only by force; the branch
        // stays.
        fs::write(path.join("c.txt"), "a metà\n").unwrap();
        assert!(repo.remove_worktree(&path, false).is_err());
        repo.remove_worktree(&path, true).unwrap();
        assert!(!path.exists());
        assert_eq!(repo.worktrees().unwrap().len(), 1);
        assert!(
            repo.branches()
                .unwrap()
                .iter()
                .any(|branch| branch.name == "claude/calm-tide")
        );
    }
}
