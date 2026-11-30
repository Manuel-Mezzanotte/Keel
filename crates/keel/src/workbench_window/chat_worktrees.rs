//! A chat of Claude in a worktree of its own: a working folder of the
//! project in `.claude/worktrees/<name>`, the folder Claude Code and its
//! app use too, on the branch `<prefix>/<name>`, with the files git does
//! not carry copied in (`.worktreeinclude`, as `.env`). Claude works there
//! while the project stays as it is; from the strip over the chat, its
//! changes show against where it parted, go to a pull request, come here
//! with a merge, or the worktree closes.

use gpui::{AnyElement, PromptLevel, StatefulInteractiveElement as _};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{Icon, Selectable as _, Sizable as _};
use gpui_kit_assets::IconName;

use super::shell::Colors;
use super::*;

/// The new worktrees' branches start with it, as `claude/calm-tide`.
pub(super) const PREFIX_SETTING: &str = "keel.worktrees.branchPrefix";
const PREFIX: &str = "claude";

/// A chat's worktree.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ChatWorktree {
    pub(super) name: String,
    pub(super) path: PathBuf,
    pub(super) branch: String,
    /// The branch it started from: this window's, then.
    pub(super) base: String,
    /// Taken away: its branch stays, and the chat can be read.
    pub(super) closed: bool,
}

const FIRST: [&str; 16] = [
    "calm", "bright", "brave", "clear", "eager", "gentle", "keen", "lucid", "merry", "quiet",
    "steady", "swift", "warm", "wise", "bold", "fair",
];
const SECOND: [&str; 16] = [
    "anchor", "beacon", "breeze", "cove", "current", "harbor", "island", "lantern", "mast", "reef",
    "rudder", "sail", "shore", "tide", "wave", "wind",
];

/// A name no folder or branch has yet: two words, as Claude's app names
/// its worktrees, from `seed`; a number after them when every pair is
/// taken.
pub(super) fn fresh_name(seed: usize, taken: impl Fn(&str) -> bool) -> String {
    let pairs = FIRST.len() * SECOND.len();
    (0..pairs)
        // A step prime with the count of the pairs visits every one.
        .map(|attempt| (seed + attempt * 37) % pairs)
        .map(|index| {
            format!(
                "{}-{}",
                FIRST[index / SECOND.len()],
                SECOND[index % SECOND.len()]
            )
        })
        .find(|name| !taken(name))
        .unwrap_or_else(|| {
            (2..)
                .map(|number| format!("chat-{number}"))
                .find(|name| !taken(name))
                .unwrap_or_default()
        })
}

/// Where the worktrees go, in the project's folder.
fn worktrees_folder(repo: &git::Repo) -> PathBuf {
    repo.root().join(".claude").join("worktrees")
}

/// The branch of the worktree `name`: `claude/calm-tide`, or the name
/// alone with no prefix.
fn branch_of(prefix: &str, name: &str) -> String {
    let prefix = prefix.trim().trim_matches('/');
    if prefix.is_empty() {
        name.to_owned()
    } else {
        format!("{prefix}/{name}")
    }
}

/// What a new chat's worktree will be, from the project's repository.
pub(super) fn plan(repo: &git::Repo, prefix: &str, seed: usize) -> ChatWorktree {
    let folder = worktrees_folder(repo);
    let branches: Vec<String> = repo
        .branches()
        .map(|branches| branches.into_iter().map(|branch| branch.name).collect())
        .unwrap_or_default();
    let name = fresh_name(seed, |name| {
        folder.join(name).exists() || branches.contains(&branch_of(prefix, name))
    });
    named(repo, prefix, &name)
}

/// The worktree `name`, from this folder's branch.
pub(super) fn named(repo: &git::Repo, prefix: &str, name: &str) -> ChatWorktree {
    ChatWorktree {
        path: worktrees_folder(repo).join(name),
        branch: branch_of(prefix, name),
        base: repo.current_branch().unwrap_or_else(|| "HEAD".to_owned()),
        name: name.to_owned(),
        closed: false,
    }
}

/// A name typed for a worktree, as a folder and a branch take it: spaces
/// become dashes, and a slash or a dot at the start has no place.
pub(super) fn clean_name(typed: &str) -> String {
    typed
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-")
        .replace(['/', '\\', ':'], "-")
        .trim_start_matches(['.', '-'])
        .to_owned()
}

/// A seed for a fresh name, different at each call.
pub(super) fn seed() -> usize {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |time| time.subsec_nanos() as usize)
}

/// Makes the planned worktree and copies in the files git does not carry.
/// What was copied.
pub(super) fn make(repo: &git::Repo, worktree: &ChatWorktree) -> Result<Vec<String>, String> {
    repo.add_worktree(&worktree.path, &worktree.branch, &worktree.base)
        .map_err(|error| error.to_string())?;
    git::copy_included(repo.root(), &worktree.path).map_err(|error| error.to_string())
}

impl Workbench {
    /// Words in the interface's language.
    pub(super) fn words(&self, italian: &'static str, english: &'static str) -> &'static str {
        match self.language {
            UiLanguage::Italian => italian,
            UiLanguage::English => english,
        }
    }

    /// The prefix of the new worktrees' branches, from the settings.
    pub(super) fn worktree_prefix(&self) -> String {
        self.settings
            .string(PREFIX_SETTING)
            .unwrap_or(PREFIX)
            .to_owned()
    }

    /// A worktree went away from elsewhere, as from Source Control: the
    /// chats working there stop, and stay to be read.
    pub(super) fn worktree_gone(&mut self, path: &Path, cx: &mut Context<Self>) {
        let working_there: Vec<u64> = std::iter::once(&self.agent_panel.chat)
            .chain(self.agent_panel.others.iter())
            .filter(|chat| {
                chat.worktree
                    .as_ref()
                    .is_some_and(|worktree| worktree.path == path && !worktree.closed)
            })
            .map(|chat| chat.opened)
            .collect();
        for opened in working_there {
            let _ = self.with_chat_where(
                |chat| chat.opened == opened,
                |this| {
                    if this.agent_panel.running {
                        this.cancel_agent(cx);
                    }
                    if let Some(worktree) = &mut this.agent_panel.worktree {
                        worktree.closed = true;
                    }
                },
            );
        }
        cx.notify();
    }

    /// The title of the chat of this window working in `path`, if one is.
    pub(super) fn chat_in_worktree(&self, path: &Path) -> Option<String> {
        std::iter::once(&self.agent_panel.chat)
            .chain(self.agent_panel.others.iter())
            .find(|chat| {
                chat.worktree
                    .as_ref()
                    .is_some_and(|worktree| worktree.path == path && !worktree.closed)
            })
            .map(|chat| {
                self.chat_title(chat)
                    .unwrap_or_else(|| self.words("Chat di Claude", "Claude chat").to_owned())
            })
    }

    /// The worktree of a folder of `.claude/worktrees`, when a chat opens
    /// there: the chat goes on in it, with its strip.
    pub(super) fn worktree_of_folder(&self, folder: &Path) -> Option<ChatWorktree> {
        let repo = self.scm.repo.as_ref()?;
        let worktrees = repo.root().join(".claude").join("worktrees");
        let name = folder.strip_prefix(&worktrees).ok()?.to_str()?.to_owned();
        if name.is_empty() || name.contains('/') {
            return None;
        }
        let listed = repo.worktrees().ok()?;
        let found = listed.iter().find(|worktree| {
            worktree.path == folder
                || std::fs::canonicalize(&worktree.path).ok() == std::fs::canonicalize(folder).ok()
        })?;
        Some(ChatWorktree {
            name,
            path: folder.to_path_buf(),
            branch: found.branch.clone()?,
            base: repo.current_branch().unwrap_or_else(|| "HEAD".to_owned()),
            closed: false,
        })
    }

    /// The first message of a chat that wants a worktree of its own: the
    /// worktree first, away from the interface, then a session of Claude
    /// in it, then the message, which waits meanwhile.
    pub(super) fn start_chat_worktree(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(repo) = self.scm.repo.clone() else {
            self.agent_panel.notice = Some(
                self.words(
                    "Il progetto non è in git: un worktree non si può fare.",
                    "The project is not in git: there can be no worktree.",
                )
                .to_owned(),
            );
            return;
        };
        let planned = plan(&repo, &self.worktree_prefix(), seed());
        let chat = self.agent_panel.opened;
        // The session in the project's folder gives way to one in the
        // worktree.
        self.agent_panel.session = None;
        self.agent_panel.notice = Some(
            self.words(
                "Preparo il worktree «{name}»…",
                "Making the worktree “{name}”…",
            )
            .replace("{name}", &planned.name),
        );
        let making = planned.clone();
        let task = cx.background_spawn(async move { make(&repo, &making) });
        cx.spawn_in(window, async move |this, cx| {
            let made = task.await;
            this.update_in(cx, |this, window, cx| {
                let _ = this.with_chat_where(
                    |open| open.opened == chat,
                    |this| match made {
                        Ok(copied) => {
                            this.agent_panel.notice = None;
                            if !copied.is_empty() {
                                let said =
                                    this.words("Copiati nel worktree", "Copied into the worktree");
                                this.log(format!(
                                    "{said} «{}»: {}",
                                    planned.name,
                                    copied.join(", ")
                                ));
                            }
                            let folder = planned.path.clone();
                            this.agent_panel.worktree = Some(planned);
                            this.open_chat_session(folder, window, cx);
                        }
                        Err(error) => {
                            this.agent_panel.waiting = None;
                            this.agent_panel.notice = Some(format!(
                                "{} {error}",
                                this.words(
                                    "Il worktree non si è potuto creare:",
                                    "The worktree could not be made:",
                                )
                            ));
                            let folder = this.agent_folder();
                            this.open_chat_session(folder, window, cx);
                        }
                    },
                );
                this.refresh_git(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The switch under the box of a new chat: Claude works in a worktree
    /// of its own. Off unless chosen, as in Claude's app; only for a chat
    /// with nothing said, in a project in git.
    pub(super) fn render_worktree_switch(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let panel = &self.agent_panel;
        let fresh = panel.thread.entries.is_empty() && !panel.running && panel.worktree.is_none();
        if self.scm.repo.is_none() || !fresh {
            return None;
        }
        Some(
            Button::new("agent-worktree")
                .ghost()
                .xsmall()
                .icon(Icon::new(IconName::GitBranch))
                .label(self.words("In un worktree", "In a worktree"))
                .selected(panel.wants_worktree)
                .tooltip(self.words(
                    "Claude lavora in una copia del progetto su un ramo suo, in .claude/worktrees: il progetto resta com'è",
                    "Claude works in a copy of the project on a branch of its own, in .claude/worktrees: the project stays as it is",
                ))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.agent_panel.wants_worktree = !this.agent_panel.wants_worktree;
                    cx.notify();
                }))
                .into_any_element(),
        )
    }

    /// The strip over a chat in a worktree: where Claude works, and what
    /// can be done with it.
    pub(super) fn render_chat_worktree(
        &self,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let worktree = self.agent_panel.worktree.as_ref()?;
        let line = if worktree.closed {
            self.words(
                "Il worktree «{name}» è chiuso · il ramo {branch} resta",
                "The worktree “{name}” is closed · the branch {branch} stays",
            )
        } else {
            self.words(
                "Lavora nel worktree «{name}» · ramo {branch}",
                "Works in the worktree “{name}” · branch {branch}",
            )
        }
        .replace("{name}", &worktree.name)
        .replace("{branch}", &worktree.branch);
        // All of it, and the folder, when the panel cuts the line.
        let whole = format!("{line}\n{}", worktree.path.display());
        let action =
            |id: &'static str, label: &'static str| Button::new(id).ghost().xsmall().label(label);
        let open = !worktree.closed;
        // Where Claude works on its own line, the actions under it.
        let mut actions: Vec<Button> = Vec::new();
        if open {
            actions.push(
                action(
                    "worktree-differences",
                    self.words("Differenze", "Differences"),
                )
                .on_click(cx.listener(|this, _, window, cx| this.worktree_differences(window, cx))),
            );
            actions.push(
                action("worktree-pull", self.words("Pull request", "Pull request")).on_click(
                    cx.listener(|this, _, window, cx| this.worktree_pull_request(window, cx)),
                ),
            );
        }
        actions.push(
            action("worktree-bring", self.words("Porta qui", "Bring here")).on_click(
                cx.listener(|this, _, window, cx| this.bring_worktree_changes(window, cx)),
            ),
        );
        if open {
            actions.push(
                action("worktree-open", self.words("Apri", "Open"))
                    .on_click(cx.listener(|this, _, _, cx| this.open_chat_worktree(cx))),
            );
            actions.push(
                action("worktree-close", self.words("Chiudi", "Close")).on_click(
                    cx.listener(|this, _, window, cx| this.close_chat_worktree(window, cx)),
                ),
            );
        }
        Some(
            div()
                .id("agent-worktree-strip")
                .debug_selector(|| "agent-worktree-strip".to_owned())
                .flex_none()
                .px(px(10.))
                .pt(px(6.))
                .pb(px(4.))
                .flex()
                .flex_col()
                .gap(px(2.))
                .border_b_1()
                .border_color(colors.border.opacity(0.6))
                .text_size(px(12.))
                .text_color(colors.muted)
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            Icon::new(IconName::GitBranch)
                                .xsmall()
                                .text_color(colors.faint),
                        )
                        .child(
                            div()
                                .id("agent-worktree-line")
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .tooltip(move |window, cx| {
                                    gpui_component::tooltip::Tooltip::new(whole.clone())
                                        .build(window, cx)
                                })
                                .child(line),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(2.))
                        // The buttons' text lines up with the line above.
                        .ml(px(12.))
                        .children(actions),
                )
                .into_any_element(),
        )
    }

    /// What the chat's worktree holds against where it parted, in the page
    /// of the differences.
    pub(super) fn worktree_differences(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(worktree), Some(repo)) =
            (self.agent_panel.worktree.clone(), self.scm.repo.clone())
        else {
            return;
        };
        let from = repo
            .merge_base(&worktree.base, &worktree.branch)
            .unwrap_or_default();
        let changed = repo
            .at(&worktree.path)
            .and_then(|folder| folder.files_changed_since(&from))
            .map(|files| files.len())
            .unwrap_or(0);
        if from.is_empty() || changed == 0 {
            self.status_message = Some(
                self.words(
                    "Nel worktree «{name}» non è cambiato niente rispetto a {base}",
                    "Nothing changed in the worktree “{name}” against {base}",
                )
                .replace("{name}", &worktree.name)
                .replace("{base}", &worktree.base),
            );
            cx.notify();
            return;
        }
        self.open_diff(
            "",
            super::diff_view::DiffSource::Worktree {
                name: worktree.name,
                base: worktree.base,
                from,
                folder: worktree.path,
            },
            window,
            cx,
        );
    }

    /// A pull request from the worktree's branch to the one it started
    /// from: the changes not committed go in a commit, the branch goes to
    /// the remote, and `gh` makes the request from its commits.
    pub(super) fn worktree_pull_request(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(worktree) = self.agent_panel.worktree.clone() else {
            return;
        };
        let title = self.agent_title();
        let question = self
            .words(
                "Creare la pull request da {branch} verso {base}?",
                "Make the pull request from {branch} to {base}?",
            )
            .replace("{branch}", &worktree.branch)
            .replace("{base}", &worktree.base);
        let detail = self.words(
            "Le modifiche non ancora in un commit vanno in un commit col titolo della chat; poi il ramo va sul remoto, e GitHub prende titolo e descrizione dai commit.",
            "The changes not in a commit yet go into one with the chat's title; then the branch goes to the remote, and GitHub takes the title and description from the commits.",
        );
        let make = self.words("Crea la pull request", "Make the pull request");
        let answer = window.prompt(
            PromptLevel::Info,
            &question,
            Some(detail),
            &[make, self.strings().cancel],
            cx,
        );
        let missing = self.strings().pulls_no_gh;
        cx.spawn_in(window, async move |this, cx| {
            if answer.await != Ok(0) {
                return;
            }
            let work = cx.background_spawn(async move {
                let folder = git::Repo::discover(&worktree.path)
                    .ok_or_else(|| worktree.path.display().to_string())?;
                if folder
                    .has_uncommitted_changes()
                    .map_err(|error| error.to_string())?
                {
                    folder
                        .commit_all(&title)
                        .map_err(|error| error.to_string())?;
                }
                folder.push().map_err(|error| error.to_string())?;
                let gh =
                    super::github::Gh::find(&worktree.path).ok_or_else(|| missing.to_owned())?;
                let base = (worktree.base != "HEAD").then_some(worktree.base.as_str());
                gh.create_filled(base)
            });
            let made = work.await;
            this.update_in(cx, |this, window, cx| {
                let strings = this.strings();
                let notice = match made {
                    Ok(url) => {
                        let link = url.lines().last().unwrap_or_default().to_owned();
                        super::notices::Notice::success(strings.pulls_created)
                            .message(link.clone())
                            .action(strings.pulls_open_on_github, move |_, _, cx| {
                                if link.starts_with("https://") {
                                    cx.open_url(&link);
                                }
                            })
                    }
                    Err(error) => {
                        super::notices::Notice::error(strings.pulls_failed).message(error)
                    }
                };
                this.notify_user(notice, window, cx);
                this.refresh_git(cx);
            })
            .ok();
        })
        .detach();
    }

    /// Brings the worktree's branch into this window's, asking first: the
    /// changes not committed go in a commit with the chat's title, then
    /// the merge.
    pub(super) fn bring_worktree_changes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(worktree), Some(repo)) =
            (self.agent_panel.worktree.clone(), self.scm.repo.clone())
        else {
            return;
        };
        let here = repo
            .current_branch()
            .unwrap_or_else(|| worktree.base.clone());
        let uncommitted = !worktree.closed
            && repo
                .at(&worktree.path)
                .and_then(|folder| folder.has_uncommitted_changes())
                .unwrap_or(false);
        let question = self
            .words(
                "Portare in {here} le modifiche di «{name}»?",
                "Bring the changes of “{name}” into {here}?",
            )
            .replace("{here}", &here)
            .replace("{name}", &worktree.name);
        let detail = if uncommitted {
            self.words(
                "Il worktree ha modifiche non ancora in un commit: vanno in un commit col titolo della chat, poi il suo ramo si unisce a questo con un merge.",
                "The worktree has changes not in a commit yet: they go into one with the chat's title, then its branch joins this one with a merge.",
            )
        } else {
            self.words(
                "Il ramo del worktree si unisce a quello di questa finestra con un merge.",
                "The worktree's branch joins this window's with a merge.",
            )
        };
        let bring = self.words("Porta qui", "Bring here");
        let answer = window.prompt(
            PromptLevel::Info,
            &question,
            Some(detail),
            &[bring, self.strings().cancel],
            cx,
        );
        let title = self.agent_title();
        cx.spawn_in(window, async move |this, cx| {
            if answer.await != Ok(0) {
                return;
            }
            let branch = worktree.branch.clone();
            let path = worktree.path.clone();
            let work = cx.background_spawn(async move {
                if uncommitted {
                    let folder =
                        git::Repo::discover(&path).ok_or_else(|| path.display().to_string())?;
                    folder
                        .commit_all(&title)
                        .map_err(|error| error.to_string())?;
                }
                repo.merge(&branch).map_err(|error| error.to_string())
            });
            let merged = work.await;
            this.update_in(cx, |this, window, cx| {
                match merged {
                    Ok(()) => {
                        this.status_message = Some(
                            this.words(
                                "Le modifiche di «{name}» sono in {here}",
                                "The changes of “{name}” are in {here}",
                            )
                            .replace("{name}", &worktree.name)
                            .replace("{here}", &here),
                        );
                    }
                    Err(error) => {
                        let title =
                            this.words("Il merge non è riuscito", "The merge did not go through");
                        this.notify_user(
                            super::notices::Notice::error(title).message(error),
                            window,
                            cx,
                        );
                    }
                }
                this.refresh_git(cx);
                this.refresh_tree(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// The worktree as a project, in a window of its own; the chat stays.
    pub(super) fn open_chat_worktree(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self
            .agent_panel
            .worktree
            .as_ref()
            .filter(|worktree| !worktree.closed)
            .map(|worktree| worktree.path.clone())
        else {
            return;
        };
        cx.defer(move |cx| crate::windows::open(Some(path), cx));
    }

    /// Takes the chat's worktree away, asking first, and more so when it
    /// has changes not committed: they would be lost. Its branch stays.
    pub(super) fn close_chat_worktree(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(worktree), Some(repo)) =
            (self.agent_panel.worktree.clone(), self.scm.repo.clone())
        else {
            return;
        };
        let uncommitted = repo
            .at(&worktree.path)
            .and_then(|folder| folder.has_uncommitted_changes())
            .unwrap_or(false);
        let question = self
            .words(
                "Chiudere il worktree «{name}»?",
                "Close the worktree “{name}”?",
            )
            .replace("{name}", &worktree.name);
        let detail = if uncommitted {
            self.words(
                "Ha modifiche non ancora in un commit: chiudendolo si perdono. Il ramo resta, con i suoi commit.",
                "It has changes not in a commit yet: closing it loses them. The branch stays, with its commits.",
            )
        } else {
            self.words(
                "La sua cartella va via; il ramo resta, con i suoi commit.",
                "Its folder goes; the branch stays, with its commits.",
            )
        };
        let close = self.words("Chiudi il worktree", "Close the worktree");
        let level = if uncommitted {
            PromptLevel::Warning
        } else {
            PromptLevel::Info
        };
        let answer = window.prompt(
            level,
            &question,
            Some(detail),
            &[close, self.strings().cancel],
            cx,
        );
        let chat = self.agent_panel.opened;
        cx.spawn_in(window, async move |this, cx| {
            if answer.await != Ok(0) {
                return;
            }
            let path = worktree.path.clone();
            let removed = cx
                .background_spawn(async move { repo.remove_worktree(&path, true) })
                .await;
            this.update_in(cx, |this, window, cx| {
                let _ = this.with_chat_where(
                    |open| open.opened == chat,
                    |this| match removed {
                        Ok(()) => {
                            if this.agent_panel.running {
                                this.cancel_agent(cx);
                            }
                            if let Some(worktree) = &mut this.agent_panel.worktree {
                                worktree.closed = true;
                            }
                        }
                        Err(error) => {
                            this.agent_panel.notice = Some(error.to_string());
                        }
                    },
                );
                let _ = window;
                this.refresh_git(cx);
                this.refresh_tree(cx);
                this.reload_worktrees(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_name_fits_a_folder_and_a_branch() {
        assert_eq!(clean_name("  prezzi estate "), "prezzi-estate");
        assert_eq!(clean_name("fix/login"), "fix-login");
        assert_eq!(clean_name(".hidden"), "hidden");
        assert_eq!(clean_name("   "), "");
        assert_eq!(branch_of("claude", "calm-tide"), "claude/calm-tide");
        assert_eq!(branch_of(" /team/ ", "calm-tide"), "team/calm-tide");
        assert_eq!(branch_of("", "calm-tide"), "calm-tide");
    }

    #[test]
    fn a_new_worktree_gets_a_name_no_one_has() {
        assert_eq!(fresh_name(0, |_| false), "calm-anchor");
        let first = fresh_name(5, |_| false);
        assert_ne!(fresh_name(5, |name| name == first), first);
        // Every pair taken: a number.
        assert_eq!(fresh_name(0, |name| !name.starts_with("chat-")), "chat-2");
    }
}
