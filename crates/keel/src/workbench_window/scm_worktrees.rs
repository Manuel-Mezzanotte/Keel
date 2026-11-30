//! The Worktrees section of Source Control: the repository's working
//! folders, the project's own first, each on its branch, as IntelliJ
//! 2026.3 and VS Code list them. A new one goes in `.claude/worktrees`,
//! where the chats of Claude make theirs, on a branch of its own, with the
//! files git does not carry copied in (`.worktreeinclude`, Claude Code's
//! local settings). A click opens one in a window of its own; one taken
//! away leaves its branch. The section shows only when there is more than
//! this window's folder; "New Worktree…" is also in the view's menu.

use gpui::{AnyElement, ElementId, PromptLevel, StatefulInteractiveElement as _};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::{Input, InputState};
use gpui_component::{Icon, Sizable as _};
use gpui_kit_assets::IconName;

use super::chat_worktrees::{self, clean_name};
use super::shell::{Colors, chevron_turn, own_clicks, section_header};
use super::*;

actions!(keel, [CreateWorktree]);

/// The rows the section shows before it scrolls.
const MOST_ROWS: f32 = 5.;
const ROW_HEIGHT: f32 = 24.;

/// The repository's working folders, as the section lists them.
#[derive(Default)]
pub(super) struct WorktreeList {
    pub(super) listed: Vec<git::Worktree>,
    /// Which of them is this window's folder.
    pub(super) here: Option<usize>,
    pub(super) closed: bool,
    /// Set for a picture: the repository is not read until it is unset.
    pinned: bool,
    task: Option<Task<()>>,
}

/// The name a working folder shows: its folder's.
fn folder_name(worktree: &git::Worktree) -> String {
    worktree.path.file_name().map_or_else(
        || worktree.path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Which of the folders is `root`, as the same place on disk.
fn index_of(listed: &[git::Worktree], root: &Path) -> Option<usize> {
    let real = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    listed.iter().position(|worktree| {
        worktree.path == root
            || std::fs::canonicalize(&worktree.path).is_ok_and(|path| path == real)
    })
}

impl Workbench {
    /// Reads the working folders again, away from the interface.
    pub(super) fn reload_worktrees(&mut self, cx: &mut Context<Self>) {
        if self.scm.worktrees.pinned {
            return;
        }
        let Some(repo) = self.scm.repo.clone() else {
            self.scm.worktrees = WorktreeList::default();
            return;
        };
        let work = cx.background_spawn(async move {
            let listed = repo.worktrees()?;
            let here = index_of(&listed, repo.root());
            Ok::<_, git::GitError>((listed, here))
        });
        self.scm.worktrees.task = Some(cx.spawn(async move |this, cx| {
            let Ok((listed, here)) = work.await else {
                return;
            };
            this.update(cx, |this, cx| {
                let list = &mut this.scm.worktrees;
                if list.listed != listed || list.here != here {
                    list.listed = listed;
                    list.here = here;
                    cx.notify();
                }
            })
            .ok();
        }));
    }

    /// The section with these folders, for a picture: the repository,
    /// which changes meanwhile, is not read until `unpin_worktrees`.
    #[cfg(feature = "snapshots")]
    pub(super) fn show_worktrees(
        &mut self,
        listed: Vec<git::Worktree>,
        here: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        self.scm.worktrees = WorktreeList {
            listed,
            here,
            closed: false,
            pinned: true,
            task: None,
        };
        cx.notify();
    }

    /// The repository's own folders again, after a picture.
    #[cfg(feature = "snapshots")]
    pub(super) fn unpin_worktrees(&mut self, cx: &mut Context<Self>) {
        self.scm.worktrees.pinned = false;
        self.reload_worktrees(cx);
    }

    /// "New Worktree…": its name, a fresh one written already, then the
    /// worktree in `.claude/worktrees` on a branch of its own from this
    /// window's.
    pub(super) fn ask_worktree_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(repo) = self.scm.repo.clone() else {
            return;
        };
        let prefix = self.worktree_prefix();
        let fresh = chat_worktrees::plan(&repo, &prefix, chat_worktrees::seed());
        let placeholder = self.words("Nome del worktree", "Worktree name");
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(placeholder)
                .default_value(fresh.name.clone())
        });
        let title = self.words("Nuovo worktree", "New Worktree");
        let where_it_goes = self
            .words(
                "In .claude/worktrees, sul ramo {branch}, da {base}. I file elencati in .worktreeinclude, come .env, vengono copiati.",
                "In .claude/worktrees, on the branch {branch}, from {base}. The files listed in .worktreeinclude, such as .env, are copied in.",
            )
            .replace("{branch}", &fresh.branch)
            .replace("{base}", &fresh.base);
        let this = cx.weak_entity();
        let field = input.clone();
        window.open_dialog(cx, move |dialog, _, cx| {
            let colors = Colors::new(cx);
            let this = this.clone();
            let shown = field.clone();
            let field = field.clone();
            dialog
                .w(px(420.))
                .title(title)
                .on_ok(move |_, window, cx| {
                    let name = field.read(cx).value().to_string();
                    this.update(cx, |this, cx| this.make_worktree(&name, window, cx))
                        .ok();
                    true
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(Input::new(&shown).small())
                        .child(
                            div()
                                .text_xs()
                                .text_color(colors.faint)
                                .child(where_it_goes.clone()),
                        ),
                )
        });
        input.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
    }

    /// Makes the worktree `name` away from the interface; done, a notice
    /// offers to open it.
    pub(super) fn make_worktree(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(repo) = self.scm.repo.clone() else {
            return;
        };
        let name = clean_name(name);
        if name.is_empty() {
            return;
        }
        let planned = chat_worktrees::named(&repo, &self.worktree_prefix(), &name);
        if planned.path.exists() {
            let taken = self
                .words(
                    "C'è già una cartella «{name}» in .claude/worktrees",
                    "There is a folder “{name}” in .claude/worktrees already",
                )
                .replace("{name}", &name);
            self.notify_user(super::notices::Notice::error(taken), window, cx);
            return;
        }
        let label = self.words("Nuovo worktree", "New Worktree");
        let making = planned.clone();
        self.run_git_with(
            label,
            None,
            move |repo| chat_worktrees::make(repo, &making).map_err(git::GitError),
            move |this, copied, window, cx| {
                this.reload_worktrees(cx);
                let title = this
                    .words("Worktree «{name}» creato", "Worktree “{name}” made")
                    .replace("{name}", &planned.name);
                let mut message = this
                    .words(
                        "Sul ramo {branch}, da {base}.",
                        "On the branch {branch}, from {base}.",
                    )
                    .replace("{branch}", &planned.branch)
                    .replace("{base}", &planned.base);
                if !copied.is_empty() {
                    message.push(' ');
                    message.push_str(this.words("Copiati:", "Copied:"));
                    message.push(' ');
                    message.push_str(&copied.join(", "));
                }
                let path = planned.path.clone();
                let open = this.words("Apri", "Open");
                this.notify_user(
                    super::notices::Notice::success(title)
                        .message(message)
                        .action(open, move |_, _, cx| {
                            let path = path.clone();
                            cx.defer(move |cx| crate::windows::open(Some(path), cx));
                        }),
                    window,
                    cx,
                );
            },
            window,
            cx,
        );
    }

    /// A working folder as a project, in a window of its own.
    pub(super) fn open_worktree(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        cx.defer(move |cx| crate::windows::open(Some(path), cx));
    }

    /// Takes a working folder away, asking first, and more so when it has
    /// changes not committed: they would be lost. Its branch stays; a chat
    /// working there stops and stays to be read. One whose folder is gone
    /// is only forgotten.
    pub(super) fn remove_worktree_at(
        &mut self,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(repo) = self.scm.repo.clone() else {
            return;
        };
        let Some(listed) = self
            .scm
            .worktrees
            .listed
            .iter()
            .find(|worktree| worktree.path == path)
            .cloned()
        else {
            return;
        };
        if listed.main {
            return;
        }
        if listed.prunable {
            let label = self.words("Dimentica il worktree", "Forget the worktree");
            self.run_git(
                label,
                |repo| repo.prune_worktrees(),
                |this, _, cx| this.reload_worktrees(cx),
                window,
                cx,
            );
            return;
        }
        let name = folder_name(&listed);
        let branch = listed.branch.clone().unwrap_or_default();
        let uncommitted = repo
            .at(&path)
            .and_then(|folder| folder.has_uncommitted_changes())
            .unwrap_or(false);
        let question = self
            .words(
                "Togliere il worktree «{name}»?",
                "Remove the worktree “{name}”?",
            )
            .replace("{name}", &name);
        let mut detail = if uncommitted {
            self.words(
                "Ha modifiche non ancora in un commit: togliendolo si perdono. Il ramo {branch} resta, con i suoi commit.",
                "It has changes not in a commit yet: removing it loses them. The branch {branch} stays, with its commits.",
            )
        } else {
            self.words(
                "La sua cartella va via; il ramo {branch} resta, con i suoi commit.",
                "Its folder goes; the branch {branch} stays, with its commits.",
            )
        }
        .replace("{branch}", &branch);
        if self.chat_in_worktree(&path).is_some() {
            detail.push(' ');
            detail.push_str(self.words(
                "La chat di Claude che ci lavora si ferma e resta da leggere.",
                "The Claude chat working there stops and stays to be read.",
            ));
        }
        let remove = self.words("Togli il worktree", "Remove the worktree");
        let level = if uncommitted {
            PromptLevel::Warning
        } else {
            PromptLevel::Info
        };
        let answer = window.prompt(
            level,
            &question,
            Some(&detail),
            &[remove, self.strings().cancel],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            if answer.await != Ok(0) {
                return;
            }
            this.update_in(cx, |this, window, cx| {
                let label = this.words("Togli il worktree", "Remove the worktree");
                let gone = path.clone();
                this.run_git(
                    label,
                    move |repo| repo.remove_worktree(&gone, true),
                    move |this, _, cx| {
                        this.worktree_gone(&path, cx);
                        this.reload_worktrees(cx);
                        this.refresh_tree(cx);
                    },
                    window,
                    cx,
                );
            })
            .ok();
        })
        .detach();
    }

    /// The section, when the repository has more working folders than
    /// this window's: its header with "+", and a row for each.
    pub(super) fn render_scm_worktrees(
        &self,
        colors: Colors,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let list = &self.scm.worktrees;
        if list.listed.len() < 2 {
            return None;
        }
        let open = !list.closed;
        let turn = chevron_turn(
            ElementId::Name("scm-worktrees-turn".into()),
            open,
            self.look,
            window,
            cx,
        );
        let header = section_header(
            "scm-worktrees-header",
            self.words("Worktree", "Worktrees"),
            turn,
            colors,
        )
        .group("scm-worktrees-title")
        .h(px(26.))
        .on_click(cx.listener(|this, _, _, cx| {
            this.scm.worktrees.closed = !this.scm.worktrees.closed;
            cx.notify();
        }))
        .child(
            own_clicks("scm-worktrees-actions")
                .invisible()
                .group_hover("scm-worktrees-title", |buttons| buttons.visible())
                .child(
                    Button::new("scm-new-worktree")
                        .ghost()
                        .with_size(gpui_component::Size::Size(px(22.)))
                        .icon(Icon::new(IconName::Plus))
                        .tooltip(self.words("Nuovo worktree…", "New Worktree…"))
                        .on_click(
                            cx.listener(|this, _, window, cx| this.ask_worktree_name(window, cx)),
                        ),
                ),
        )
        .child(
            div()
                .min_w(px(18.))
                .h(px(16.))
                .px_1()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(colors.hover)
                .text_color(colors.muted)
                .child(list.listed.len().to_string()),
        );
        let rows: Vec<AnyElement> = list
            .listed
            .iter()
            .enumerate()
            .map(|(index, worktree)| {
                self.render_worktree_row(index, worktree, list.here == Some(index), colors, cx)
            })
            .collect();
        Some(
            div()
                .debug_selector(|| "scm-worktrees".to_owned())
                .flex_none()
                .flex()
                .flex_col()
                .px_1()
                .child(header)
                .when(open, |section| {
                    section.child(
                        div()
                            .id("scm-worktree-rows")
                            .max_h(px(MOST_ROWS * ROW_HEIGHT))
                            .overflow_y_scroll()
                            .children(rows),
                    )
                })
                .into_any_element(),
        )
    }

    fn render_worktree_row(
        &self,
        index: usize,
        worktree: &git::Worktree,
        here: bool,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name = folder_name(worktree);
        let branch = worktree
            .branch
            .clone()
            .unwrap_or_else(|| worktree.head.chars().take(7).collect());
        let chat = self.chat_in_worktree(&worktree.path);
        let id = ElementId::Name(format!("scm-worktree-{index}").into());
        let small = |what: &'static str, icon: IconName, tooltip: &'static str| {
            Button::new((id.clone(), what))
                .ghost()
                .with_size(gpui_component::Size::Size(px(22.)))
                .icon(Icon::new(icon))
                .tooltip(tooltip)
        };
        let gone = worktree.prunable;
        let mut buttons = Vec::new();
        if !here && !gone {
            let path = worktree.path.clone();
            buttons.push(
                small(
                    "open",
                    IconName::ExternalLink,
                    self.words("Apri in una finestra", "Open in a Window"),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.open_worktree(path.clone(), cx))),
            );
        }
        if !here && !worktree.main && !worktree.locked {
            let path = worktree.path.clone();
            let tooltip = if gone {
                self.words(
                    "Dimentica: la cartella non c'è più",
                    "Forget: the folder is gone",
                )
            } else {
                self.words("Togli il worktree…", "Remove the Worktree…")
            };
            buttons.push(
                small("remove", IconName::Trash, tooltip).on_click(cx.listener(
                    move |this, _, window, cx| this.remove_worktree_at(path.clone(), window, cx),
                )),
            );
        }
        let open_path = worktree.path.clone();
        let tag = if here {
            Some(self.words("qui", "here"))
        } else if worktree.locked {
            Some(self.words("bloccato", "locked"))
        } else {
            None
        };
        div()
            .id(id.clone())
            .debug_selector(|| format!("scm-worktree-{name}"))
            .group("scm-worktree-row")
            .relative()
            .h(px(ROW_HEIGHT))
            .w_full()
            .pl(px(8.))
            .pr_1()
            .flex()
            .items_center()
            .gap_1p5()
            .rounded(px(6.))
            .text_sm()
            .hover(|row| row.bg(colors.hover))
            .when(!here && !gone, |row| {
                row.cursor_pointer().on_click(
                    cx.listener(move |this, _, _, cx| this.open_worktree(open_path.clone(), cx)),
                )
            })
            .child(
                Icon::new(if worktree.main {
                    IconName::Folder
                } else {
                    IconName::GitBranch
                })
                .small()
                .text_color(if here { colors.accent } else { colors.faint }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .overflow_hidden()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_color(if gone { colors.muted } else { colors.text })
                            .when(gone, |name| name.line_through())
                            .child(name.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(24.))
                            .truncate()
                            .text_xs()
                            .text_color(colors.faint)
                            .child(branch),
                    ),
            )
            // A chat of Claude works there.
            .children(chat.map(|title| {
                div()
                    .id((id.clone(), "chat"))
                    .flex_none()
                    .child(
                        Icon::new(IconName::Sparkles)
                            .xsmall()
                            .text_color(colors.accent),
                    )
                    .tooltip(move |window, cx| {
                        gpui_component::tooltip::Tooltip::new(title.clone()).build(window, cx)
                    })
            }))
            .children(tag.map(|tag| {
                div()
                    .flex_none()
                    .text_xs()
                    .text_color(colors.faint)
                    .child(tag)
            }))
            // On hover the actions cover the end of the row.
            .when(!buttons.is_empty(), |row| {
                row.child(
                    own_clicks((id, "actions"))
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right(px(4.))
                        .pl_1()
                        .gap_0p5()
                        .rounded(px(6.))
                        .bg(colors.hover)
                        .invisible()
                        .group_hover("scm-worktree-row", |buttons| buttons.visible())
                        .children(buttons),
                )
            })
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::process::Command;

    use gpui::{TestAppContext, VisualTestContext};

    use super::super::chat_worktrees::ChatWorktree;
    use super::*;

    fn git(folder: &Path, args: &[&str]) {
        let done = Command::new("git")
            .arg("-C")
            .arg(folder)
            .args(args)
            .output()
            .unwrap();
        assert!(done.status.success(), "git {args:?}");
    }

    /// Lets the background work go on until `done` holds.
    fn wait_for(
        cx: &mut VisualTestContext,
        what: &str,
        done: impl Fn(&mut VisualTestContext) -> bool,
    ) {
        for _ in 0..200 {
            cx.executor().advance_clock(Duration::from_millis(500));
            cx.run_until_parked();
            if done(cx) {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        panic!("waited too long for {what}");
    }

    /// The section lists the working folders, makes one with the files git
    /// does not carry, takes it away leaving its branch (the chat working
    /// there stops and stays), and forgets one whose folder went by hand.
    #[gpui::test]
    fn source_control_lists_makes_and_removes_worktrees(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        cx.update(|cx| {
            gpui_component::init(cx);
            crate::workbench_window::init(cx);
        });
        let folder = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(folder.path()).unwrap().join("booking");
        fs::create_dir_all(&root).unwrap();
        git(&root, &["init", "-q", "-b", "main"]);
        git(&root, &["config", "user.name", "Test"]);
        git(&root, &["config", "user.email", "test@example.com"]);
        git(&root, &["config", "commit.gpgsign", "false"]);
        fs::write(root.join("a.txt"), "uno\n").unwrap();
        fs::write(root.join(".gitignore"), ".env\n.claude/worktrees/\n").unwrap();
        fs::write(root.join(".env"), "KEY=1\n").unwrap();
        fs::write(root.join(".worktreeinclude"), ".env\n").unwrap();
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "first"]);
        let settings = Settings::load("/nonexistent/keel-test/settings.json", None);
        let opening = Opening::new(Some(root.clone()), None);
        let (view, cx) =
            cx.add_window_view(|window, cx| Workbench::new(opening, settings, None, window, cx));
        view.update(cx, |view, cx| {
            view.layout
                .show_side_view(crate::layout::SideView::SourceControl);
            cx.notify();
        });
        wait_for(cx, "the project's own folder", |cx| {
            view.read_with(cx, |view, _| {
                view.scm.worktrees.listed.len() == 1 && view.scm.worktrees.here == Some(0)
            })
        });
        // Only this window's folder: no section.
        cx.update(|window, cx| {
            let _ = window.draw(cx);
        });
        assert!(cx.debug_bounds("scm-worktrees").is_none());

        // A new one, from a name with spaces.
        view.update_in(cx, |view, window, cx| {
            view.make_worktree("prezzi estate", window, cx)
        });
        wait_for(cx, "the new worktree", |cx| {
            view.read_with(cx, |view, _| view.scm.worktrees.listed.len() == 2)
        });
        let path = root.join(".claude/worktrees/prezzi-estate");
        let listed = view.read_with(cx, |view, _| view.scm.worktrees.listed[1].clone());
        assert_eq!(fs::canonicalize(&listed.path).unwrap(), path);
        assert_eq!(listed.branch.as_deref(), Some("claude/prezzi-estate"));
        assert_eq!(fs::read_to_string(path.join(".env")).unwrap(), "KEY=1\n");
        cx.update(|window, cx| {
            let _ = window.draw(cx);
        });
        assert!(cx.debug_bounds("scm-worktrees").is_some());
        assert!(cx.debug_bounds("scm-worktree-booking").is_some());
        assert!(cx.debug_bounds("scm-worktree-prezzi-estate").is_some());

        // A chat of Claude works there; taken away, the chat stops and
        // stays, and the branch stays.
        view.update(cx, |view, _| {
            view.agent_panel.worktree = Some(ChatWorktree {
                name: "prezzi-estate".to_owned(),
                path: listed.path.clone(),
                branch: "claude/prezzi-estate".to_owned(),
                base: "main".to_owned(),
                closed: false,
            });
        });
        assert!(view.read_with(cx, |view, _| view.chat_in_worktree(&listed.path).is_some()));
        view.update_in(cx, |view, window, cx| {
            view.remove_worktree_at(listed.path.clone(), window, cx)
        });
        let remove = view.read_with(cx, |view, _| {
            view.words("Togli il worktree", "Remove the worktree")
        });
        cx.simulate_prompt_answer(remove);
        wait_for(cx, "the worktree removed", |cx| {
            view.read_with(cx, |view, _| view.scm.worktrees.listed.len() == 1)
        });
        assert!(!path.exists());
        assert!(view.read_with(cx, |view, _| {
            view.agent_panel
                .worktree
                .as_ref()
                .is_some_and(|worktree| worktree.closed)
        }));
        let repo = git::Repo::discover(&root).unwrap();
        assert!(
            repo.branches()
                .unwrap()
                .iter()
                .any(|branch| branch.name == "claude/prezzi-estate")
        );

        // A folder gone by hand is only forgotten, with nothing to ask.
        view.update_in(cx, |view, window, cx| {
            view.make_worktree("bold reef", window, cx)
        });
        wait_for(cx, "the second worktree", |cx| {
            view.read_with(cx, |view, _| view.scm.worktrees.listed.len() == 2)
        });
        fs::remove_dir_all(root.join(".claude/worktrees/bold-reef")).unwrap();
        view.update(cx, |view, cx| view.reload_worktrees(cx));
        wait_for(cx, "the folder gone", |cx| {
            view.read_with(cx, |view, _| {
                view.scm
                    .worktrees
                    .listed
                    .get(1)
                    .is_some_and(|worktree| worktree.prunable)
            })
        });
        let gone = view.read_with(cx, |view, _| view.scm.worktrees.listed[1].path.clone());
        view.update_in(cx, |view, window, cx| {
            view.remove_worktree_at(gone, window, cx)
        });
        assert!(!cx.has_pending_prompt());
        wait_for(cx, "the folder forgotten", |cx| {
            view.read_with(cx, |view, _| view.scm.worktrees.listed.len() == 1)
        });
    }
}
