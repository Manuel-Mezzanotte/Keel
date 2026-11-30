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

    /// Forgets the working folders whose folder is gone.
    pub fn prune_worktrees(&self) -> Result<()> {
        self.run(&["worktree", "prune"]).map(|_| ())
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

    /// What the files of this folder changed since the commit `from`, the
    /// changes not committed and the new files included: what a worktree
    /// holds against where it parted.
    pub fn files_changed_since(&self, from: &str) -> Result<Vec<crate::ChangedFile>> {
        let mut files = self.files_between(from, "--")?;
        let untracked = self.run(&["ls-files", "--others", "--exclude-standard", "-z"])?;
        for path in untracked.split('\0').filter(|path| !path.is_empty()) {
            if !files.iter().any(|file| file.path == path) {
                files.push(crate::ChangedFile {
                    status: 'A',
                    path: path.to_owned(),
                    original: None,
                });
            }
        }
        files.sort_by(|one, other| one.path.cmp(&other.path));
        Ok(files)
    }

    /// Commits every change of this folder, new and deleted files too.
    pub fn commit_all(&self, message: &str) -> Result<()> {
        self.run(&["add", "-A"])?;
        self.commit(message, false)
    }

    /// The repository of another working folder of it.
    pub fn at(&self, folder: &Path) -> Result<Repo> {
        Repo::discover(folder)
            .ok_or_else(|| GitError(format!("{} is not a git folder", folder.display())))
    }
}

/// The files a new working folder needs that git does not carry: those
/// `.worktreeinclude` lists, in `.gitignore`'s syntax (as `.env`), and
/// Claude Code's local settings of the project. Copied from `root` to the
/// same places in `worktree`; what was copied, from the top.
pub fn copy_included(root: &Path, worktree: &Path) -> std::io::Result<Vec<String>> {
    let mut wanted: Vec<PathBuf> = Vec::new();
    let local = root.join(".claude/settings.local.json");
    if local.is_file() {
        wanted.push(local);
    }
    let include = root.join(".worktreeinclude");
    if include.is_file() {
        let mut builder = ignore::gitignore::GitignoreBuilder::new(root);
        if let Some(error) = builder.add(&include) {
            return Err(std::io::Error::other(error.to_string()));
        }
        let matcher = builder
            .build()
            .map_err(|error| std::io::Error::other(error.to_string()))?;
        let worktrees = root.join(".claude/worktrees");
        // Every file, ignored ones too: `.env` is ignored by git.
        let walk = ignore::WalkBuilder::new(root)
            .hidden(false)
            .ignore(false)
            .git_ignore(false)
            .git_global(false)
            .git_exclude(false)
            .parents(false)
            .filter_entry(move |entry| {
                let name = entry.file_name();
                name != ".git"
                    && name != "node_modules"
                    && name != "target"
                    && entry.path() != worktrees
            })
            .build();
        for entry in walk.flatten() {
            let path = entry.path();
            if entry.file_type().is_some_and(|kind| kind.is_file())
                && matcher.matched_path_or_any_parents(path, false).is_ignore()
                && !wanted.iter().any(|known| known == path)
            {
                wanted.push(path.to_path_buf());
            }
        }
    }
    let mut copied = Vec::new();
    for path in wanted {
        let Ok(relative) = path.strip_prefix(root) else {
            continue;
        };
        let target = worktree.join(relative);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(&path, &target)?;
        copied.push(relative.to_string_lossy().replace('\\', "/"));
    }
    copied.sort();
    Ok(copied)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::tests::{git, repository};

    #[test]
    fn a_new_worktree_gets_the_files_git_does_not_carry() {
        let folder = tempfile::tempdir().unwrap();
        let repo = repository(folder.path());
        let root = repo.root();
        fs::write(root.join(".gitignore"), ".env\nconfig/*.local.json\n").unwrap();
        fs::write(root.join(".env"), "KEY=1\n").unwrap();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(root.join("config/db.local.json"), "{}").unwrap();
        fs::write(root.join("config/other.json"), "{}").unwrap();
        fs::create_dir_all(root.join(".claude")).unwrap();
        fs::write(root.join(".claude/settings.local.json"), "{}").unwrap();
        fs::write(
            root.join(".worktreeinclude"),
            "# for the worktrees\n.env\nconfig/*.local.json\n",
        )
        .unwrap();
        let path = root.join(".claude/worktrees/calm-tide");
        repo.add_worktree(&path, "claude/calm-tide", "main")
            .unwrap();
        let copied = copy_included(root, &path).unwrap();
        assert_eq!(
            copied,
            [
                ".claude/settings.local.json",
                ".env",
                "config/db.local.json"
            ]
        );
        assert_eq!(fs::read_to_string(path.join(".env")).unwrap(), "KEY=1\n");
        assert!(!path.join("config/other.json").exists());
        // The worktree itself is never copied into itself.
        assert!(!path.join(".claude/worktrees").exists());
        // Without the file, only Claude's local settings.
        fs::remove_file(root.join(".worktreeinclude")).unwrap();
        let other = tempfile::tempdir().unwrap();
        assert_eq!(
            copy_included(root, other.path()).unwrap(),
            [".claude/settings.local.json"]
        );
    }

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

        // What it holds against where it parted, the changes not committed
        // and the new files too: after the merge, they parted at its last
        // commit.
        let from = repo.merge_base("main", "claude/calm-tide").unwrap();
        fs::write(path.join("a.txt"), "uno\n").unwrap();
        fs::write(path.join("d.txt"), "nuovo anche questo\n").unwrap();
        let changed: Vec<(char, String)> = worktree
            .files_changed_since(&from)
            .unwrap()
            .into_iter()
            .map(|file| (file.status, file.path))
            .collect();
        assert_eq!(
            changed,
            [('M', "a.txt".to_owned()), ('A', "d.txt".to_owned())]
        );
        worktree.commit_all("the rest").unwrap();
        assert!(!worktree.has_uncommitted_changes().unwrap());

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

        // A folder gone by hand stays listed until git forgets it.
        let other = repo.root().join(".claude/worktrees/bold-reef");
        repo.add_worktree(&other, "claude/bold-reef", "main")
            .unwrap();
        fs::remove_dir_all(&other).unwrap();
        assert!(repo.worktrees().unwrap()[1].prunable);
        repo.prune_worktrees().unwrap();
        assert_eq!(repo.worktrees().unwrap().len(), 1);
    }
}
