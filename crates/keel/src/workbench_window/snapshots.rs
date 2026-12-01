//! Keel's window drawn off screen into PNG files, to look at the interface
//! without showing anything on the screen. Built only with the `snapshots`
//! feature; `scripts/snapshots.sh` runs it with a data folder of its own.

use std::path::PathBuf;
use std::time::Duration;

use gpui::{AnyWindowHandle, AsyncApp, Bounds, QuitMode, point, size};
use gpui_component::Root;

use super::*;

/// What one picture shows: a change to the window before it is taken.
type Prepare = Box<dyn Fn(&mut Workbench, &mut Window, &mut Context<Workbench>)>;

struct Shot {
    name: &'static str,
    prepare: Prepare,
}

fn shot(
    name: &'static str,
    prepare: impl Fn(&mut Workbench, &mut Window, &mut Context<Workbench>) + 'static,
) -> Shot {
    Shot {
        name,
        prepare: Box::new(prepare),
    }
}

fn set_theme(name: &str, window: &mut Window, cx: &mut App) {
    let choice = crate::theme::ThemeChoice {
        theme: name.to_owned(),
        follow_system: false,
        dark: "Mezzanotte".to_owned(),
        light: "Chiaro".to_owned(),
    };
    crate::theme::apply(&choice, Some(window), cx);
}

fn set_style(
    workbench: &mut Workbench,
    style: &str,
    window: &mut Window,
    cx: &mut Context<Workbench>,
) {
    workbench.change_setting(
        "keel.interfaceStyle",
        Some(Value::String(style.to_owned())),
        window,
        cx,
    );
}

/// Writes `text` in Claude's box and sends it.
fn say(workbench: &mut Workbench, text: &str, window: &mut Window, cx: &mut Context<Workbench>) {
    workbench
        .agent_panel
        .input
        .update(cx, |input, cx| input.set_value(text.to_owned(), window, cx));
    workbench.send_to_agent(window, cx);
}

fn side(view: SideView) -> impl Fn(&mut Workbench, &mut Window, &mut Context<Workbench>) {
    move |workbench, window, cx| {
        window.close_all_dialogs(cx);
        workbench.layout.show_side_view(view);
        cx.notify();
    }
}

/// `KEEL_MEASURE_CLAUDE=wait` (or `edit FILE OLD NEW`, or `idle`): the
/// window opens Claude's panel with the fake agent and sends that, so the
/// CPU of Keel while Claude works or waits can be measured in a real
/// window, without Claude. Only in the build with the pictures.
pub(super) fn measure_claude(window: &mut Window, cx: &mut Context<Workbench>) {
    let Ok(prompt) = std::env::var("KEEL_MEASURE_CLAUDE") else {
        return;
    };
    cx.spawn_in(window, async move |this, cx| {
        cx.background_executor().timer(Duration::from_secs(2)).await;
        this.update_in(cx, |workbench, window, cx| {
            workbench.agent_panel.fake = true;
            workbench.layout.agent = true;
            workbench.agent_panel.view = super::agent_panel::AgentView::Agent;
            workbench.ensure_agent(window, cx);
            cx.notify();
        })
        .ok();
        cx.background_executor().timer(Duration::from_secs(2)).await;
        if prompt != "idle" {
            this.update_in(cx, |workbench, window, cx| {
                // The editor in front: Esc in Claude's box would stop it.
                say(workbench, &prompt, window, cx);
                workbench.focus_pane(0, window, cx);
            })
            .ok();
        }
    })
    .detach();
}

/// The pictures, in order; each starts from the window the last one left.
fn shots() -> Vec<Shot> {
    let mut shots = Vec::new();
    for (style, theme) in [
        ("floating", "Mezzanotte"),
        ("flat", "Mezzanotte"),
        ("floating", "Chiaro"),
        ("flat", "Chiaro"),
    ] {
        let tag = |view: &str| -> &'static str {
            Box::leak(
                format!("{style}-{theme}-{view}")
                    .to_lowercase()
                    .into_boxed_str(),
            )
        };
        shots.push(shot(tag("explorer"), move |workbench, window, cx| {
            window.close_all_dialogs(cx);
            set_theme(theme, window, cx);
            set_style(workbench, style, window, cx);
            workbench.layout.show_side_view(SideView::Explorer);
            workbench.layout.agent = true;
            workbench.layout.panel = false;
            cx.notify();
        }));
        shots.push(shot(tag("search"), side(SideView::Search)));
        shots.push(shot(tag("scm"), side(SideView::SourceControl)));
        // The Worktrees section, with a chat of Claude in one of them and
        // a folder gone by hand; nothing is made in the project.
        shots.push(shot(tag("scm-worktrees"), |workbench, _, cx| {
            let Some(root) = workbench
                .scm
                .repo
                .as_ref()
                .map(|repo| repo.root().to_path_buf())
            else {
                return;
            };
            let worktree = |name: &str, prunable: bool| git::Worktree {
                path: root.join(".claude/worktrees").join(name),
                branch: Some(format!("claude/{name}")),
                head: "4b29c72".to_owned(),
                main: false,
                locked: false,
                prunable,
            };
            let listed = vec![
                git::Worktree {
                    path: root.clone(),
                    branch: workbench.scm.status.branch.clone(),
                    head: "d4a88f4".to_owned(),
                    main: true,
                    locked: false,
                    prunable: false,
                },
                worktree("calm-tide", false),
                worktree("bold-reef", false),
                worktree("quiet-mast", true),
            ];
            workbench.agent_panel.worktree = Some(chat_worktrees::ChatWorktree {
                name: "calm-tide".to_owned(),
                path: listed[1].path.clone(),
                branch: "claude/calm-tide".to_owned(),
                base: workbench.scm.status.branch.clone().unwrap_or_default(),
                closed: false,
            });
            workbench.show_worktrees(listed, Some(0), cx);
        }));
        shots.push(shot(tag("extensions"), |workbench, window, cx| {
            workbench.agent_panel.worktree = None;
            workbench.unpin_worktrees(cx);
            side(SideView::Extensions)(workbench, window, cx);
        }));
        shots.push(shot(tag("panel"), |workbench, _, cx| {
            workbench.layout.show_side_view(SideView::Explorer);
            workbench.layout.agent = false;
            workbench.layout.show_panel_view(PanelView::Problems);
            cx.notify();
        }));
        shots.push(shot(tag("quick-open"), |workbench, window, cx| {
            workbench.layout.panel = false;
            workbench.layout.agent = true;
            workbench.quick_open(window, cx);
        }));
        shots.push(shot(tag("settings"), |workbench, window, cx| {
            window.close_all_dialogs(cx);
            workbench.open_page(settings_view::PageKind::Settings, window, cx);
        }));
        shots.push(shot(tag("menu"), |workbench, window, cx| {
            // A right click on the first tab opens its menu.
            let look = workbench.look;
            let position = point(
                px(look.gap() * 2. + workbench.sidebar_width + 44.),
                px(look.toolbar_height() + look.gap() + look.bar_height() / 2.),
            );
            window.dispatch_event(
                gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                    button: gpui::MouseButton::Right,
                    position,
                    modifiers: Default::default(),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
            window.dispatch_event(
                gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                    button: gpui::MouseButton::Right,
                    position,
                    modifiers: Default::default(),
                    click_count: 1,
                }),
                cx,
            );
        }));
    }
    // The editors' other pages and the panel's terminal, in one style each.
    for (style, theme) in [("floating", "Mezzanotte"), ("flat", "Chiaro")] {
        let name = |what: &str| -> &'static str {
            Box::leak(
                format!("{style}-{theme}-{what}")
                    .to_lowercase()
                    .into_boxed_str(),
            )
        };
        shots.push(shot(name("find"), move |workbench, window, cx| {
            window.close_all_dialogs(cx);
            set_theme(theme, window, cx);
            set_style(workbench, style, window, cx);
            // Back to the code, with the find bar open on it.
            let code = workbench
                .groups
                .first()
                .and_then(|group| group.tabs.iter().position(|tab| tab.uri.ends_with(".rs")));
            if let Some(index) = code {
                workbench.activate_tab(0, index, true, window, cx);
            }
            workbench.open_find(true, window, cx);
        }));
        shots.push(shot(name("terminal"), |workbench, window, cx| {
            workbench.show_terminal(window, cx);
        }));
        if style == "floating" {
            // Commands with their dots: one fails, with its fix and Claude.
            shots.push(shot(name("terminal-failed"), |workbench, _, cx| {
                let Some(view) = workbench.active_terminal_view().cloned() else {
                    return;
                };
                // After the Esc of the picture before has gone by, so zsh
                // does not read it as Meta.
                cx.spawn(async move |_, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(450))
                        .await;
                    view.update(cx, |view, _| {
                        view.run("echo pronto; echo 'Error: listen EADDRINUSE: address already in use :::3000'; false")
                    });
                })
                .detach();
            }));
            shots.push(shot(name("terminal-menu"), |workbench, _, cx| {
                if let Some(view) = workbench.active_terminal_view().cloned() {
                    view.update(cx, |view, cx| view.open_last_dot_menu(cx));
                }
            }));
            // A long output scrolled into: its command stays at the top.
            shots.push(shot(name("terminal-sticky"), |workbench, _, cx| {
                let Some(view) = workbench.active_terminal_view().cloned() else {
                    return;
                };
                cx.spawn(async move |_, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(450))
                        .await;
                    view.update(cx, |view, _| view.run("seq 1 200"));
                    cx.background_executor()
                        .timer(Duration::from_millis(200))
                        .await;
                    view.update(cx, |view, cx| view.scroll_for_snapshot(60, cx));
                })
                .detach();
            }));
        }
        if style == "floating" {
            // Cmd+I over some lines of the code, a request typed.
            shots.push(shot(name("inline-edit"), |workbench, window, cx| {
                workbench.layout.panel = false;
                let code = workbench
                    .groups
                    .first()
                    .and_then(|group| group.tabs.iter().position(|tab| tab.uri.ends_with(".rs")));
                if let Some(index) = code {
                    workbench.activate_tab(0, index, true, window, cx);
                }
                if let Some(editor) = workbench.active_editor() {
                    editor.update(cx, |editor, cx| editor.set_selected_range(380..560, cx));
                }
                workbench.start_inline_edit(window, cx);
                if let Some(edit) = &workbench.inline_edit {
                    edit.input.update(cx, |input, cx| {
                        input.set_value("Aggiungi un commento a ogni variante", window, cx)
                    });
                }
            }));
        }
        if style == "floating" {
            // The search's results in a tab, to edit.
            shots.push(shot(name("results-tab"), |workbench, window, cx| {
                let query = workbench.search.query.clone();
                query.update(cx, |query, cx| {
                    query.set_value("fn excerpts_of", window, cx)
                });
                workbench.run_search(cx);
                cx.spawn_in(window, async move |this, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(450))
                        .await;
                    this.update_in(cx, |this, window, cx| this.open_search_results(window, cx))
                        .ok();
                })
                .detach();
            }));
            // The blame's card: the whole commit of the line.
            shots.push(shot(name("blame-card"), |workbench, window, cx| {
                let folder = std::env::current_dir().unwrap_or_default();
                workbench.open_file(&folder.join("crates/editor/src/encoding.rs"), window, cx);
                workbench.go_to(30, 1, window, cx);
                workbench.toggle_blame(cx);
                cx.spawn_in(window, async move |this, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(300))
                        .await;
                    this.update_in(cx, |this, window, cx| {
                        let Some(hash) = this.current_line_hash(cx) else {
                            return;
                        };
                        let anchor = gpui::point(
                            px(420.),
                            window.viewport_size().height - px(this.look.status_height()),
                        );
                        this.open_blame_card(hash, anchor, gpui::Anchor::BottomLeft, cx);
                    })
                    .ok();
                })
                .detach();
            }));
            // The pull requests of the project's remote, for real: needs
            // KEEL_SNAPSHOTS_WAIT.
            shots.push(shot(name("pulls-live"), |workbench, window, cx| {
                workbench.close_blame_card(cx);
                workbench.open_pull_requests(window, cx);
            }));
            // The file given stopped at a line, for real: KEEL_DEBUG_LINE
            // (from 1) and KEEL_DEBUG_NAME, the configuration.
            shots.push(shot(name("debug-live"), |workbench, window, cx| {
                workbench.close_blame_card(cx);
                let Some(path) = workbench
                    .groups
                    .first()
                    .and_then(|group| group.tabs.first())
                    .and_then(|tab| workbench.documents.get(&tab.uri))
                    .and_then(|document| document.disk_path().map(Path::to_path_buf))
                else {
                    return;
                };
                let Some(line) = std::env::var("KEEL_DEBUG_LINE")
                    .ok()
                    .and_then(|line| line.parse::<u32>().ok())
                else {
                    return;
                };
                workbench.activate_tab(0, 0, true, window, cx);
                workbench.toggle_breakpoint(&path, line - 1, cx);
                workbench.add_watch("valori.len()".to_owned(), cx);
                workbench.layout.show_side_view(SideView::Debug);
                workbench.layout.show_panel_view(PanelView::DebugConsole);
                let name = std::env::var("KEEL_DEBUG_NAME").unwrap_or_default();
                workbench.start_named(&name, false, window, cx);
            }));
            // The project's build, for real, with its problems: needs
            // KEEL_SNAPSHOTS_WAIT.
            shots.push(shot(name("build-live"), |workbench, window, cx| {
                workbench.close_blame_card(cx);
                workbench.run_task("cargo build", window, cx);
            }));
            shots.push(shot(name("build-problems-live"), |workbench, _, cx| {
                workbench.layout.show_panel_view(PanelView::Problems);
                cx.notify();
            }));
            // The right column of the changes, edited: on the file given,
            // in a repository where it has changed.
            shots.push(shot(name("diff-edit-live"), |workbench, window, cx| {
                workbench.close_blame_card(cx);
                let Some(path) = workbench
                    .groups
                    .first()
                    .and_then(|group| group.tabs.first())
                    .and_then(|tab| workbench.documents.get(&tab.uri))
                    .and_then(|document| document.disk_path().map(Path::to_path_buf))
                else {
                    return;
                };
                let Some(relative) = workbench
                    .scm
                    .repo
                    .as_ref()
                    .and_then(|repo| repo.relative(&path))
                else {
                    return;
                };
                workbench.open_diff(&relative, super::diff_view::DiffSource::Changes, window, cx);
                let uri =
                    super::diff_view::diff_uri(&relative, &super::diff_view::DiffSource::Changes);
                workbench.edit_diff_lines(&uri, 0, None, Some(0), window, cx);
            }));
            // The real server's lenses and types, on the file given:
            // with KEEL_SNAPSHOTS_WAIT and the servers on.
            shots.push(shot(name("line-hints-live"), |workbench, window, cx| {
                workbench.close_blame_card(cx);
                workbench.change_setting(
                    "editor.inlayHints.enabled",
                    Some(serde_json::json!("on")),
                    window,
                    cx,
                );
                workbench.focus_group(0, window, cx);
                workbench.activate_tab(0, 0, true, window, cx);
            }));
            // Rulers at 80 and 100 columns, the second in its own color.
            shots.push(shot(name("rulers"), |workbench, window, cx| {
                workbench.close_blame_card(cx);
                let value = serde_json::json!([80, { "column": 100, "color": "#e0707060" }]);
                workbench.change_setting("editor.rulers", Some(value), window, cx);
                let folder = std::env::current_dir().unwrap_or_default();
                workbench.open_file(
                    &folder.join("crates/keel/src/workbench_window/tabs.rs"),
                    window,
                    cx,
                );
                workbench.go_to(800, 1, window, cx);
            }));
            // Groups side by side and stacked.
            shots.push(shot(name("groups-grid"), |workbench, window, cx| {
                workbench.change_setting("editor.rulers", None, window, cx);
                let folder = std::env::current_dir().unwrap_or_default();
                workbench.open_file(&folder.join("crates/editor/src/encoding.rs"), window, cx);
                let group = workbench.active;
                workbench.split_editor(group, super::tabs::Side::Right, window, cx);
                workbench.open_file(&folder.join("crates/git/src/lib.rs"), window, cx);
                let group = workbench.active;
                workbench.split_editor(group, super::tabs::Side::Below, window, cx);
                workbench.open_file(&folder.join("Cargo.toml"), window, cx);
            }));
            // A file with tests: the ▶ in its margin.
            shots.push(shot(name("tests-margin"), |workbench, window, cx| {
                workbench.close_inline_edit(false, window, cx);
                let file = std::env::current_dir()
                    .unwrap_or_default()
                    .join("crates/editor/src/text_edits.rs");
                workbench.open_file(&file, window, cx);
                workbench.go_to(660, 1, window, cx);
            }));
        }
        shots.push(shot(name("graph"), |workbench, window, cx| {
            workbench.layout.panel = false;
            workbench.open_git_graph(window, cx);
        }));
        shots.push(shot(name("diff"), |workbench, window, cx| {
            let changed = workbench
                .scm
                .status
                .files
                .iter()
                .find(|file| file.is_changed())
                .map(|file| file.path.clone());
            if let Some(path) = changed {
                workbench.open_change(&path, source_control::Section::Changes, window, cx);
            }
        }));
        shots.push(shot(name("diff-inline"), |workbench, _, cx| {
            workbench.set_diff_split(false, cx);
        }));
        shots.push(shot(name("diff-wide"), |workbench, _, cx| {
            workbench.set_diff_split(true, cx);
            workbench.layout.agent = false;
            cx.notify();
        }));
        shots.push(shot(name("all-changes"), |workbench, window, cx| {
            workbench.set_diff_split(true, cx);
            workbench.open_diff("", super::diff_view::DiffSource::AllChanges, window, cx);
        }));
        shots.push(shot(name("notices"), |workbench, window, cx| {
            workbench.notify_pulled((2, 5), window, cx);
            workbench.notify_pushed(
                super::git_feedback::Pushed {
                    commits: 3,
                    published: false,
                    branch: Some("develop".to_owned()),
                    upstream: Some("origin/develop".to_owned()),
                },
                window,
                cx,
            );
        }));
        shots.push(shot(name("notice-center"), |workbench, window, cx| {
            workbench.toggle_notice_center(window, cx);
        }));
        shots.push(shot(name("after-notices"), |workbench, window, cx| {
            workbench.notices.open = false;
            window.clear_notifications(cx);
            cx.notify();
        }));
        // A long commit message, in its big window (Shift+Esc).
        shots.push(shot(name("commit-big"), |workbench, window, cx| {
            workbench.layout.show_side_view(SideView::SourceControl);
            workbench.scm.message.update(cx, |input, cx| {
                input.set_value(
                    "feat: the commit message in a big window\n\nA long message reads better here, with room for the why\nand for the lines under the title.",
                    window,
                    cx,
                )
            });
            workbench.expand_commit_message(window, cx);
        }));
        shots.push(shot(name("after-commit-big"), |workbench, window, cx| {
            window.close_all_dialogs(cx);
            workbench
                .scm
                .message
                .update(cx, |input, cx| input.set_value("", window, cx));
            workbench.layout.show_side_view(SideView::Explorer);
            cx.notify();
        }));
        // The project's page: its console with an error for Claude, and a
        // server of .claude/launch.json that runs (none is started).
        shots.push(shot(name("web-page"), |workbench, window, cx| {
            workbench.layout.panel = false;
            workbench.open_web_page("localhost:5199", window, cx);
            let Some(uri) = workbench.web_pages.keys().next().cloned() else {
                return;
            };
            let said = [
                (web::Level::Log, "[vite] connected.", None),
                (
                    web::Level::Warning,
                    "Each child in a list should have a unique \"key\" prop.",
                    None,
                ),
                (
                    web::Level::Error,
                    "TypeError: Cannot read properties of undefined (reading 'price')\n    at Total (http://localhost:5199/src/Total.tsx:12:31)",
                    Some("http://localhost:5199/src/Total.tsx:12:31"),
                ),
                (web::Level::Debug, "render 4 ms", None),
            ];
            for (level, text, source) in said {
                workbench.web_page_event(
                    &uri,
                    web::PageEvent::Console {
                        level,
                        text: text.to_owned(),
                        source: source.map(str::to_owned),
                    },
                    window,
                    cx,
                );
            }
            if let Some(page) = workbench.web_pages.get_mut(&uri) {
                page.console_open = true;
            }
            if let Some(terminal) = workbench.terminals.first().map(|tab| tab.view.clone()) {
                workbench.pretend_dev_server("site", &terminal);
            }
            cx.notify();
        }));
        // Its «Server» menu, open: a click where the button stands, from
        // the right of the bar above the page.
        shots.push(shot(name("web-servers"), |workbench, window, cx| {
            let Some(room) = workbench
                .web_pages
                .values()
                .next()
                .and_then(|page| page.room.get())
            else {
                return;
            };
            let position = point(room.right() - px(225.), room.top() - px(20.));
            window.dispatch_event(
                gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
                    button: gpui::MouseButton::Left,
                    position,
                    modifiers: Default::default(),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
            window.dispatch_event(
                gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                    button: gpui::MouseButton::Left,
                    position,
                    modifiers: Default::default(),
                    click_count: 1,
                }),
                cx,
            );
        }));
        shots.push(shot(name("after-web"), |workbench, window, cx| {
            workbench.dev_servers.clear();
            let pages: Vec<String> = workbench.web_pages.keys().cloned().collect();
            for uri in pages {
                workbench.close_document_tabs(&uri, window, cx);
            }
            cx.notify();
        }));
    }
    // The Claude panel: its start with the project's real chats, read
    // from disk, then a chat with the tests' fake agent, so nothing is
    // sent to Claude.
    for (round, (style, theme)) in [("floating", "Mezzanotte"), ("flat", "Chiaro")]
        .into_iter()
        .enumerate()
    {
        let name = |what: &str| -> &'static str {
            Box::leak(
                format!("{style}-{theme}-{what}")
                    .to_lowercase()
                    .into_boxed_str(),
            )
        };
        shots.push(shot(name("claude-home"), move |workbench, window, cx| {
            window.close_all_dialogs(cx);
            set_theme(theme, window, cx);
            set_style(workbench, style, window, cx);
            workbench.layout.panel = false;
            workbench.layout.agent = true;
            workbench.agent_panel.view = agent_panel::AgentView::Agent;
            workbench.agent_panel.show_chats = false;
            // The last round's edit is still asked: it ends here.
            workbench.cancel_agent(cx);
            workbench.agent_panel.reset_thread();
            workbench.agent_panel.session = None;
            cx.notify();
        }));
        shots.push(shot(name("claude-chats"), |workbench, _, cx| {
            workbench.agent_panel.show_chats = true;
            cx.notify();
        }));
        // Found in what was said, not only in the titles: the project's
        // real chats, read and searched away from the interface.
        shots.push(shot(
            name("claude-chats-search"),
            |workbench, window, cx| {
                workbench
                    .agent_panel
                    .chat_filter
                    .update(cx, |field, cx| field.set_value("GPUI", window, cx));
                workbench.chat_filter_changed(cx);
                cx.notify();
            },
        ));
        // The chats' words read for the first time take a moment more.
        shots.push(shot(name("claude-chats-search-found"), |_, _, cx| {
            cx.notify();
        }));
        shots.push(shot(name("claude-chat"), move |workbench, window, cx| {
            workbench
                .agent_panel
                .chat_filter
                .update(cx, |field, cx| field.set_value("", window, cx));
            workbench.chat_filter_changed(cx);
            workbench.agent_panel.show_chats = false;
            if round == 0 {
                workbench.agent_panel.fake = true;
                workbench.open_agent(window, cx);
            } else {
                workbench.new_agent_conversation(window, cx);
            }
            workbench.agent_panel.input.update(cx, |input, cx| {
                input.set_value("Come è organizzato il pannello di destra?", window, cx)
            });
            workbench.send_to_agent(window, cx);
        }));
        // The `/` menu with the commands and skills, then `@` with files.
        shots.push(shot(name("claude-slash"), |workbench, window, cx| {
            window.clear_notifications(cx);
            workbench.agent_panel.input.update(cx, |input, cx| {
                input.set_value("/", window, cx);
                input.set_selected_range(1..1, cx);
                input.focus(window, cx);
            });
            workbench.agent_panel.menus.text_changed();
            cx.notify();
        }));
        shots.push(shot(name("claude-mention"), |workbench, window, cx| {
            workbench.agent_panel.input.update(cx, |input, cx| {
                input.set_value("Spiega @agent", window, cx);
                input.set_selected_range(13..13, cx);
            });
            workbench.agent_panel.menus.text_changed();
            cx.notify();
        }));
        // Reasoning as a bar, opened, and a command of several lines.
        shots.push(shot(name("claude-thinking"), |workbench, window, cx| {
            window.clear_notifications(cx);
            workbench.agent_panel.input.update(cx, |input, cx| {
                input.set_value("run il comando", window, cx)
            });
            workbench.send_to_agent(window, cx);
        }));
        shots.push(shot(name("claude-thinking-open"), |workbench, _, cx| {
            let entries = &workbench.agent_panel.thread.entries;
            let thought = entries
                .iter()
                .rposition(|entry| matches!(entry, ai::thread::Entry::Thought(_)));
            let command = entries.iter().rposition(
                |entry| matches!(entry, ai::thread::Entry::Tool(tool) if tool.kind == "execute"),
            );
            if let Some(index) = thought {
                workbench.agent_panel.open_thoughts.insert(index);
            }
            if let Some(index) = command {
                workbench.agent_panel.open_tools.insert(index);
            }
            cx.notify();
        }));
        // A message written while Claude works waits for the turn; the next
        // pictures drop it.
        shots.push(shot(name("claude-queued"), |workbench, _, cx| {
            let said = "Poi aggiorna anche il README";
            workbench.agent_panel.queued = Some((vec![ai::acp::text_block(said)], said.to_owned()));
            cx.notify();
        }));
        // The next message Claude suggests, grey in the empty box, with its
        // Tab key.
        shots.push(shot(name("claude-suggestion"), |workbench, window, cx| {
            window.clear_notifications(cx);
            workbench.agent_panel.queued = None;
            cx.notify();
        }));
        // A real chat, replayed from the updates the adapter sent for it
        // (`KEEL_SNAPSHOTS_REPLAY`, a JSON list of its messages), then
        // with its first rows opened.
        if round == 0
            && let Some(replay) = std::env::var_os("KEEL_SNAPSHOTS_REPLAY")
        {
            let updates: Vec<Value> = std::fs::read(&replay)
                .ok()
                .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                .unwrap_or_default();
            shots.push(shot(name("claude-replay"), move |workbench, window, cx| {
                window.clear_notifications(cx);
                workbench.cancel_agent(cx);
                workbench.agent_panel.reset_thread();
                for update in &updates {
                    if update["method"] == "session/update" {
                        workbench
                            .agent_panel
                            .thread
                            .apply(&update["params"]["update"]);
                    }
                }
                workbench.agent_panel.sync_markdown(cx);
                workbench.agent_panel.scroll.scroll_to_bottom();
                cx.notify();
            }));
            shots.push(shot(name("claude-replay-open"), |workbench, _, cx| {
                let entries = workbench.agent_panel.thread.entries.len();
                for index in entries.saturating_sub(12)..entries {
                    workbench.agent_panel.open_tools.insert(index);
                    workbench.agent_panel.open_thoughts.insert(index);
                }
                workbench.agent_panel.scroll.scroll_to_bottom();
                cx.notify();
            }));
        }
        // The cards over the message box: model, mode, usage.
        for (what, card) in [
            ("claude-model", agent_cards::ComposerPopover::Model),
            ("claude-mode", agent_cards::ComposerPopover::Mode),
            ("claude-usage", agent_cards::ComposerPopover::Usage),
        ] {
            shots.push(shot(name(what), move |workbench, window, cx| {
                window.clear_notifications(cx);
                workbench.agent_panel.queued = None;
                workbench.agent_panel.notice = None;
                workbench.agent_panel.input.update(cx, |input, cx| {
                    input.set_value("", window, cx);
                });
                workbench.agent_panel.more_models = false;
                workbench.agent_panel.popover = None;
                workbench.toggle_composer_popover(card, cx);
            }));
        }
        shots.push(shot(name("claude-tools"), |workbench, window, cx| {
            workbench.agent_panel.popover = None;
            workbench.agent_panel.input.update(cx, |input, cx| {
                input.set_value("", window, cx);
            });
            // A file of the snapshots' own data folder: the edit is only
            // asked, never allowed.
            let file = paths::data_dir().join("prezzi.ts");
            let _ = std::fs::write(&file, "const price = 90;\n");
            workbench.agent_panel.input.update(cx, |input, cx| {
                input.set_value(format!("edit {} 90 95", file.display()), window, cx)
            });
            workbench.send_to_agent(window, cx);
        }));
        // The edit asked again, with the editor in front: the Esc before
        // each picture stops Claude only from its message box. Allowed in
        // the next picture: under the answer, what the turn changed; in the
        // list, the file with its Viewed box and the button of the review.
        shots.push(shot(
            name("claude-turn-changes"),
            |workbench, window, cx| {
                window.clear_notifications(cx);
                let file = paths::data_dir().join("prezzi.ts");
                let _ = std::fs::write(&file, "const price = 90;\n");
                say(
                    workbench,
                    &format!("edit {} 90 95", file.display()),
                    window,
                    cx,
                );
                if let Some(pane) = workbench.panes.get(workbench.active) {
                    pane.editor
                        .update(cx, |editor, cx| editor.focus(window, cx));
                }
            },
        ));
        shots.push(shot(
            name("claude-turn-changes-allowed"),
            |workbench, window, cx| {
                window.clear_notifications(cx);
                if !workbench.agent_panel.permissions.is_empty() {
                    workbench.answer_permission(0, "allow", cx);
                }
            },
        ));
        // Claude reviews its change: the problems in their card.
        shots.push(shot(name("claude-findings"), |workbench, window, cx| {
            window.clear_notifications(cx);
            workbench.ask_claude_review(window, cx);
        }));
        // A question on the side: its card, the chat as it was.
        shots.push(shot(
            name("claude-side-question"),
            |workbench, window, cx| {
                window.clear_notifications(cx);
                say(workbench, "/btw Perché 95 e non 99?", window, cx);
            },
        ));
        // A command in the background and a subagent at work.
        shots.push(shot(name("claude-background"), |workbench, window, cx| {
            window.clear_notifications(cx);
            workbench.close_side_question(cx);
            workbench.clear_findings(cx);
            say(workbench, "bg", window, cx);
            say(
                workbench,
                "agent wait Controlla i prezzi di agosto",
                window,
                cx,
            );
        }));
        shots.push(shot(
            name("after-claude-background"),
            |workbench, window, cx| {
                window.clear_notifications(cx);
                let working: Vec<String> = workbench
                    .agent_panel
                    .subagents
                    .iter()
                    .map(|subagent| subagent.session.clone())
                    .collect();
                for session in working {
                    workbench.stop_subagent(&session, cx);
                }
                workbench.agent_panel.background_commands.clear();
                workbench.accept_all_agent_changes(window, cx);
            },
        ));
        // A chat of another project, open here: the folder Claude works in.
        shots.push(shot(name("claude-elsewhere"), |workbench, window, cx| {
            window.clear_notifications(cx);
            workbench.cancel_agent(cx);
            let folder = workbench
                .agent_folder()
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from("/"));
            workbench.agent_panel.chat_folder = Some(folder);
            cx.notify();
        }));
        // Claude's change in its tab, with comments on its lines.
        shots.push(shot(name("claude-review"), |workbench, window, cx| {
            workbench.agent_panel.chat_folder = None;
            let file = paths::data_dir().join("prezzi.ts");
            let before = "const nights = 3;\nconst price = 90;\nconst total = nights * price;\n";
            let _ = std::fs::write(
                &file,
                "const nights = 3;\nconst price = 95;\nconst total = nights * price + 10;\n",
            );
            workbench
                .agent_panel
                .snapshots
                .push((file.clone(), Some(before.to_owned())));
            workbench.refresh_agent_changes();
            workbench.open_agent_change(&file, window, cx);
            workbench.set_agent_comment(
                &file,
                1..2,
                "Lascia 90: è il prezzo di bassa stagione".to_owned(),
                window,
                cx,
            );
            workbench.set_agent_comment(
                &file,
                2..3,
                "Il 10 è la tassa di soggiorno? Mettila in una costante".to_owned(),
                window,
                cx,
            );
        }));
        // The tab again in front: a search of an earlier picture may end
        // after it opened.
        shots.push(shot(name("claude-review-tab"), |workbench, window, cx| {
            let file = paths::data_dir().join("prezzi.ts");
            workbench.open_agent_change(&file, window, cx);
        }));
        // The same with a narrow Claude panel: the buttons wrap, inside it.
        shots.push(shot(name("claude-review-narrow"), |workbench, _, cx| {
            workbench.agent_width = 280.;
            cx.notify();
        }));
        shots.push(shot(
            name("after-claude-review"),
            |workbench, window, cx| {
                workbench.agent_width = super::claude_code::AGENT_WIDTH;
                workbench.clear_agent_comments(cx);
                let file = paths::data_dir().join("prezzi.ts");
                workbench.accept_agent_change(&file, window, cx);
            },
        ));
        // Several chats at once, each with its state in the row over the
        // chat: the circle turns while Claude works, orange waits for you,
        // blue finished out of view. The first goes on with a long turn,
        // the second asks to edit a file, the third answers.
        shots.push(shot(name("claude-chats-two"), |workbench, window, cx| {
            window.clear_notifications(cx);
            say(workbench, "wait finché i test non sono finiti", window, cx);
            workbench.agent_panel.thread.title = Some("Come è fatto il pannello di destra".into());
            workbench.new_agent_conversation(window, cx);
            let file = paths::data_dir().join("prezzi.ts");
            let _ = std::fs::write(&file, "const price = 90;\n");
            say(
                workbench,
                &format!("edit {} 90 95", file.display()),
                window,
                cx,
            );
        }));
        shots.push(shot(name("claude-chats-three"), |workbench, window, cx| {
            workbench.agent_panel.thread.title = Some("Prezzo di alta stagione".into());
            workbench.new_agent_conversation(window, cx);
            say(workbench, "Riassumi il README in tre righe", window, cx);
        }));
        shots.push(shot(
            name("claude-chats-states"),
            |workbench, window, cx| {
                window.clear_notifications(cx);
                workbench.agent_panel.thread.title = Some("Il README in tre righe".into());
                // Asked again and left: it finishes out of view, and the notice
                // names it.
                say(workbench, "E ora in una riga", window, cx);
                workbench.new_agent_conversation(window, cx);
            },
        ));
        // The first one stopped: a grey square.
        shots.push(shot(
            name("claude-chats-stopped"),
            |workbench, window, cx| {
                window.clear_notifications(cx);
                let _ = workbench
                    .with_chat_where(|chat| chat.running, |workbench| workbench.cancel_agent(cx));
            },
        ));
        // The third chat in a worktree of its own: the strip over it.
        shots.push(shot(name("claude-worktree"), |workbench, window, cx| {
            window.clear_notifications(cx);
            let newest = workbench
                .agent_panel
                .others
                .iter()
                .enumerate()
                .filter(|(_, chat)| chat.session.is_some())
                .max_by_key(|(_, chat)| chat.opened)
                .map(|(index, _)| index);
            if let Some(index) = newest {
                workbench.show_chat(index, window, cx);
            }
            let path = workbench.agent_folder().join(".claude/worktrees/calm-tide");
            workbench.agent_panel.worktree = Some(chat_worktrees::ChatWorktree {
                name: "calm-tide".to_owned(),
                path,
                branch: "claude/calm-tide".to_owned(),
                base: workbench.scm.status.branch.clone().unwrap_or_default(),
                closed: false,
            });
            cx.notify();
        }));
        shots.push(shot(name("after-claude-chats"), |workbench, window, cx| {
            workbench.agent_panel.worktree = None;
            let others: Vec<u64> = workbench
                .agent_panel
                .others
                .iter()
                .map(|chat| chat.opened)
                .collect();
            for opened in others {
                workbench.close_chat(opened, window, cx);
            }
            cx.notify();
        }));
        // "Customize Claude": the servers as /mcp lists them, the rules,
        // CLAUDE.md and the hooks (read, never written, here).
        shots.push(shot(name("claude-customize"), |workbench, window, cx| {
            window.clear_notifications(cx);
            workbench.open_customize(window, cx);
        }));
        // The chat in a tab, beside the code.
        shots.push(shot(name("claude-tab"), |workbench, window, cx| {
            workbench.open_agent_in_tab(window, cx);
        }));
        shots.push(shot(name("after-claude-tab"), |workbench, window, cx| {
            workbench.agent_back_to_panel(window, cx);
            let page = settings_view::PageKind::Customize.uri().to_owned();
            workbench.close_document_tabs(&page, window, cx);
            workbench.documents.remove(&page);
        }));
        // Logged out: the ways in, in place of the chat.
        if round == 1 {
            shots.push(shot(name("claude-login"), |workbench, window, cx| {
                workbench.cancel_agent(cx);
                workbench.logout_agent(window, cx);
            }));
        }
    }
    // The Settings tab's other pages, and a search.
    for (style, theme) in [("flat", "Chiaro"), ("floating", "Mezzanotte")] {
        let name = |what: &str| -> &'static str {
            Box::leak(
                format!("{style}-{theme}-{what}")
                    .to_lowercase()
                    .into_boxed_str(),
            )
        };
        shots.push(shot(
            name("settings-editor"),
            move |workbench, window, cx| {
                window.close_all_dialogs(cx);
                set_theme(theme, window, cx);
                set_style(workbench, style, window, cx);
                workbench.layout.panel = false;
                workbench.layout.agent = false;
                // One group only, so the tab has the window's width.
                for _ in 0..64 {
                    let Some(group) = workbench
                        .groups
                        .iter()
                        .rposition(|group| !group.tabs.is_empty())
                    else {
                        break;
                    };
                    let last = workbench.groups[group].tabs.len() - 1;
                    workbench.close_tab(group, last, window, cx);
                }
                workbench.open_page(settings_view::PageKind::Settings, window, cx);
                workbench.show_settings_page(1, cx);
            },
        ));
        shots.push(shot(name("settings-updates"), |workbench, _, cx| {
            workbench.show_settings_page(7, cx);
        }));
        shots.push(shot(name("settings-search"), |workbench, window, cx| {
            workbench.search_settings("tema", window, cx);
        }));
        // The user's style: the file and the switch.
        shots.push(shot(name("settings-my-style"), |workbench, window, cx| {
            workbench.search_settings("style.css", window, cx);
        }));
        shots.push(shot(name("settings-nothing"), |workbench, window, cx| {
            workbench.search_settings("zzzz", window, cx);
        }));
        shots.push(shot(name("settings-cleared"), |workbench, window, cx| {
            workbench.search_settings("", window, cx);
        }));
        shots.push(shot(name("keybindings"), |workbench, window, cx| {
            workbench.open_page(settings_view::PageKind::Keybindings, window, cx);
        }));
    }
    // Last, with every tab closed: the welcome page.
    for (style, theme) in [("floating", "Mezzanotte"), ("flat", "Chiaro")] {
        let name: &'static str = Box::leak(
            format!("{style}-{theme}-welcome")
                .to_lowercase()
                .into_boxed_str(),
        );
        shots.push(shot(name, move |workbench, window, cx| {
            set_theme(theme, window, cx);
            set_style(workbench, style, window, cx);
            workbench.layout.agent = false;
            for _ in 0..64 {
                let Some(group) = workbench
                    .groups
                    .iter()
                    .rposition(|group| !group.tabs.is_empty())
                else {
                    break;
                };
                let last = workbench.groups[group].tabs.len() - 1;
                workbench.close_tab(group, last, window, cx);
            }
        }));
    }
    // KEEL_SNAPSHOTS_FILM: the whole welcome, fifteen pictures a second,
    // to make a film of it.
    if std::env::var_os("KEEL_SNAPSHOTS_FILM").is_some() {
        for theme in ["Mezzanotte", "Chiaro"] {
            let frames = (0..=60)
                .map(|frame| (frame as f32 / 15., None))
                .chain((1..=22).map(|frame| (4., Some(frame as f32 / 15.))));
            for (index, (seconds, out)) in frames.enumerate() {
                let name: &'static str = Box::leak(
                    format!("film-{theme}-{index:03}")
                        .to_lowercase()
                        .into_boxed_str(),
                );
                shots.push(shot(name, move |workbench, window, cx| {
                    set_theme(theme, window, cx);
                    if !workbench.intro_shown() {
                        workbench.start_intro(window, cx);
                    }
                    workbench.hold_intro(seconds, out, cx);
                }));
            }
        }
    }
    // The welcome of the first start, held at its moments, by night and
    // by day, over the empty window the last pictures left.
    for theme in ["Mezzanotte", "Chiaro"] {
        for (moment, seconds, out) in [
            ("0", 0.55, None),
            ("1", 1.3, None),
            ("2", 2.1, None),
            ("3", 3.6, None),
            ("out-1", 3.6, Some(0.45)),
            ("out-2", 3.6, Some(0.9)),
            ("out-3", 3.6, Some(1.3)),
        ] {
            let name: &'static str = Box::leak(
                format!("intro-{theme}-{moment}")
                    .to_lowercase()
                    .into_boxed_str(),
            );
            shots.push(shot(name, move |workbench, window, cx| {
                set_theme(theme, window, cx);
                if !workbench.intro_shown() {
                    workbench.start_intro(window, cx);
                }
                workbench.hold_intro(seconds, out, cx);
            }));
        }
    }
    // «Prepara Keel», after the welcome, by night and by day.
    for theme in ["Mezzanotte", "Chiaro"] {
        let name: &'static str =
            Box::leak(format!("setup-{theme}").to_lowercase().into_boxed_str());
        shots.push(shot(name, move |workbench, window, cx| {
            set_theme(theme, window, cx);
            workbench.intro = None;
            if !workbench.setup_shown() {
                workbench.open_setup(window, cx);
            }
            cx.notify();
        }));
    }
    shots
}

/// A file of the project the pictures are taken on.
fn in_project(workbench: &Workbench, file: &str) -> PathBuf {
    workbench
        .project
        .root
        .clone()
        .unwrap_or_default()
        .join(file)
}

/// A window with nothing left from the pictures before: no tab, terminal,
/// debugging, Claude's edit or dialog.
fn tidy(workbench: &mut Workbench, window: &mut Window, cx: &mut Context<Workbench>) {
    window.close_all_dialogs(cx);
    if workbench.inline_edit.is_some() {
        workbench.close_inline_edit(true, window, cx);
    }
    workbench.stop_debugging(window, cx);
    for group in (0..workbench.groups.len()).rev() {
        for tab in (0..workbench.groups[group].tabs.len()).rev() {
            workbench.close_tab(group, tab, window, cx);
        }
    }
    while !workbench.terminals.is_empty() {
        workbench.remove_terminal(0, window, cx);
    }
    workbench.layout.panel = false;
}

/// The pictures of the README (`KEEL_SNAPSHOTS_SET=readme`), named as its
/// files in `assets/readme`, on the project `scripts/demo-project.sh`
/// writes: `scripts/readme-shots.sh` takes them.
fn readme_shots() -> Vec<Shot> {
    let mut shots = Vec::new();
    // The window as it is used: the tree, the code, a terminal, Claude.
    shots.push(shot("setup", |workbench, window, cx| {
        set_theme("Mezzanotte", window, cx);
        set_style(workbench, "floating", window, cx);
        workbench.layout.show_side_view(SideView::Explorer);
        workbench.layout.agent = true;
        // The sidebar with the tree alone.
        workbench.outline.collapsed = true;
        workbench.npm_collapsed = true;
        for file in [
            "src/lib/wind.ts",
            "src/lib/tide.test.ts",
            "src/components/Leaderboard.tsx",
        ] {
            let path = in_project(workbench, file);
            workbench.open_file(&path, window, cx);
        }
        workbench.show_terminal(window, cx);
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(1500))
                .await;
            this.update(cx, |this, cx| {
                if let Some(view) = this.active_terminal_view().cloned() {
                    view.update(cx, |view, _| view.run("python3 scripts/forecast.py"));
                }
            })
            .ok();
        })
        .detach();
    }));
    shots.push(shot("editor", |workbench, window, cx| {
        workbench.focus_group(0, window, cx);
        workbench.go_to(25, 14, window, cx);
    }));
    for (name, theme) in [
        ("theme-nero", "Nero"),
        ("theme-chiaro", "Chiaro"),
        ("theme-mezzanotte", "Mezzanotte"),
    ] {
        shots.push(shot(name, move |_, window, cx| {
            set_theme(theme, window, cx)
        }));
    }

    // Groups beside and below.
    shots.push(shot("split", |workbench, window, cx| {
        window.close_all_dialogs(cx);
        workbench.layout.agent = false;
        workbench.layout.panel = false;
        let group = workbench.active;
        workbench.split_editor(group, super::tabs::Side::Right, window, cx);
        let path = in_project(workbench, "core/src/handicap.rs");
        workbench.open_file(&path, window, cx);
        let group = workbench.active;
        workbench.split_editor(group, super::tabs::Side::Below, window, cx);
        let path = in_project(workbench, "scripts/forecast.py");
        workbench.open_file(&path, window, cx);
    }));
    shots.push(shot("unsplit", |workbench, window, cx| {
        for group in (1..workbench.groups.len()).rev() {
            for tab in (0..workbench.groups[group].tabs.len()).rev() {
                workbench.close_tab(group, tab, window, cx);
            }
        }
    }));

    // Cmd+I: the lines Claude wrote, to keep or put back.
    let select_clears_bar = |workbench: &mut Workbench, cx: &mut Context<Workbench>| {
        if let Some(editor) = workbench.active_editor() {
            let text = editor.read(cx).value().to_string();
            let start = text.find("export function clearsBar").unwrap_or(0);
            editor.update(cx, |editor, cx| {
                editor.set_selected_range(start..text.len(), cx)
            });
        }
    };
    shots.push(shot("claude-ask", move |workbench, window, cx| {
        workbench.layout.agent = true;
        let path = in_project(workbench, "src/lib/tide.ts");
        workbench.open_file(&path, window, cx);
        select_clears_bar(workbench, cx);
        workbench.start_inline_edit(window, cx);
        if let Some(edit) = &workbench.inline_edit {
            edit.input.update(cx, |input, cx| {
                input.set_value("Say by how much it clears, not just whether", window, cx)
            });
        }
    }));
    shots.push(shot("claude", move |workbench, window, cx| {
        let path = in_project(workbench, "src/lib/tide.ts");
        workbench.open_file(&path, window, cx);
        if workbench.inline_edit.is_none() {
            select_clears_bar(workbench, cx);
            workbench.start_inline_edit(window, cx);
        }
        workbench.inline_answer(
            Ok(
                "export function clearance(draught: number, hour: number, bar = 1.1): number {\n  \
                const water = tideAt(hour) + bar;\n  \
                return Number((water - draught - 0.3).toFixed(2));\n}\n"
                    .to_owned(),
            ),
            window,
            cx,
        );
    }));
    shots.push(shot("claude-undo", |workbench, window, cx| {
        workbench.close_inline_edit(true, window, cx);
    }));

    // A file of tests, with their outcomes.
    shots.push(shot("tests", |workbench, window, cx| {
        tidy(workbench, window, cx);
        workbench.layout.agent = false;
        let path = in_project(workbench, "core/src/handicap.rs");
        workbench.open_file(&path, window, cx);
        // The tests in view, each with its outcome.
        workbench.go_to(34, 1, window, cx);
        workbench.run_file_tests(window, cx);
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(3000))
                .await;
            this.update(cx, |this, cx| {
                this.layout.show_panel_view(PanelView::Tests);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }));

    // The changes, and the graph.
    shots.push(shot("changes", |workbench, window, cx| {
        tidy(workbench, window, cx);
        workbench.layout.agent = false;
        workbench.layout.show_side_view(SideView::SourceControl);
        workbench.open_change(
            "src/components/Leaderboard.tsx",
            source_control::Section::Changes,
            window,
            cx,
        );
    }));
    shots.push(shot("graph", |workbench, window, cx| {
        workbench.open_git_graph(window, cx);
    }));

    // Search results in a tab.
    shots.push(shot("search", |workbench, window, cx| {
        tidy(workbench, window, cx);
        workbench.layout.show_side_view(SideView::Search);
        let query = workbench.search.query.clone();
        query.update(cx, |query, cx| query.set_value("corrected", window, cx));
        workbench.run_search(cx);
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(900))
                .await;
            this.update_in(cx, |this, window, cx| this.open_search_results(window, cx))
                .ok();
        })
        .detach();
    }));

    // Stopped at a breakpoint, in the Rust of the project. The console
    // stays closed: lldb's first lines there name the home's toolchain.
    shots.push(shot("debug", |workbench, window, cx| {
        tidy(workbench, window, cx);
        let path = in_project(workbench, "core/src/main.rs");
        workbench.open_file(&path, window, cx);
        workbench.go_to(14, 1, window, cx);
        workbench.toggle_breakpoint(&path, 13, cx);
        workbench.add_watch("knots".to_owned(), cx);
        workbench.layout.show_side_view(SideView::Debug);
        workbench.start_named("Classification", false, window, cx);
        cx.spawn_in(window, async move |this, cx| {
            for _ in 0..8 {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                this.update(cx, |this, cx| {
                    this.layout.panel = false;
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }));
    shots.push(shot("debug-end", |workbench, window, cx| {
        workbench.stop_debugging(window, cx);
    }));

    // The pull requests, from the `gh` in the path.
    shots.push(shot("pulls", |workbench, window, cx| {
        tidy(workbench, window, cx);
        workbench.layout.show_side_view(SideView::SourceControl);
        workbench.open_pull_requests(window, cx);
    }));

    // A command that failed, and what to do about it: the dev server, on a
    // port the script keeps busy.
    shots.push(shot("terminal", |workbench, window, cx| {
        tidy(workbench, window, cx);
        workbench.layout.show_side_view(SideView::Explorer);
        let path = in_project(workbench, "src/components/Leaderboard.tsx");
        workbench.open_file(&path, window, cx);
        workbench.show_terminal(window, cx);
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(900))
                .await;
            this.update(cx, |this, cx| {
                if let Some(view) = this.active_terminal_view().cloned() {
                    view.update(cx, |view, _| view.run("npm run dev"));
                }
            })
            .ok();
        })
        .detach();
    }));
    shots
}

/// Draws a frame, so that what changed starts moving.
fn draw(handle: AnyWindowHandle, cx: &mut AsyncApp) {
    let _ = cx.update_window(handle, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

/// Draws the window now and writes what it shows to `file`.
fn take(handle: AnyWindowHandle, file: PathBuf, cx: &mut AsyncApp) {
    let result = cx.update_window(handle, |_, window, cx| {
        // Twice: lists measure themselves on the first frame.
        for _ in 0..2 {
            window.refresh();
            window.draw(cx).clear(cx);
        }
        window.render_to_image()
    });
    match result {
        Ok(Ok(image)) => match image.save(&file) {
            Ok(()) => println!("{}", file.display()),
            Err(error) => eprintln!("keel: could not write {}: {error}", file.display()),
        },
        Ok(Err(error)) => eprintln!("keel: could not draw {}: {error:#}", file.display()),
        Err(error) => eprintln!("keel: the window is gone: {error:#}"),
    }
}

/// Opens `project` (and `file`) in a window nobody sees, takes the
/// pictures into `out`, and quits.
pub(crate) fn run(out: PathBuf, project: Option<PathBuf>, file: Option<PathBuf>) {
    let _ = std::fs::create_dir_all(&out);
    let app = gpui_platform::application()
        .with_assets(crate::assets::KeelAssets)
        .with_quit_mode(QuitMode::Explicit);
    app.run(move |cx: &mut App| {
        gpui_component::init(cx);
        crate::theme::init(cx);
        language::register_grammars();
        for warning in init_with_user_bindings(&[], cx) {
            eprintln!("keel: {warning}");
        }
        let data = paths::data_dir();
        crate::recent::init(paths::recent_projects_file(&data), cx);
        let settings = Settings::load(paths::user_settings_file(&data), project.as_deref());
        // The style of the data folder, as at a start: the script puts one
        // there for KEEL_SNAPSHOTS_STYLE.
        crate::user_style::init(paths::user_style_file(&data), true, false, cx);
        crate::theme::apply(
            &crate::theme::ThemeChoice::from_settings(&settings),
            None,
            cx,
        );
        crate::menus::set(
            UiLanguage::from_setting(settings.string("keel.language"), None),
            cx,
        );
        let setup = crate::windows::extension_setup(&data);

        let bounds = Bounds::new(point(px(-10000.), px(-10000.)), size(px(1440.), px(900.)));
        let look = super::look::Look::from_settings(&settings);
        let mut options = window_options(bounds, look);
        options.show = false;
        options.focus = false;
        let opening = Opening::new(project.clone(), file.clone()).with_data_dir(data);
        let created: Rc<RefCell<Option<Entity<Workbench>>>> = Rc::default();
        let opened = cx.open_window(options, {
            let created = created.clone();
            move |window, cx| {
                let view = cx.new(|cx| Workbench::new(opening, settings, setup, window, cx));
                *created.borrow_mut() = Some(view.clone());
                cx.new(|cx| Root::new(view, window, cx))
            }
        });
        let (Ok(handle), Some(workbench)) = (opened, created.take()) else {
            eprintln!("keel: could not open the window");
            cx.quit();
            return;
        };
        let handle: AnyWindowHandle = handle.into();
        cx.spawn(async move |cx| {
            // The tree, git and the extensions arrive in the background.
            cx.background_executor()
                .timer(Duration::from_millis(2500))
                .await;
            // `KEEL_SNAPSHOTS_ONLY=scm,search` takes only the pictures whose
            // names hold one of the words; the others still set the window up.
            let only: Vec<String> = std::env::var("KEEL_SNAPSHOTS_ONLY")
                .unwrap_or_default()
                .split(',')
                .filter(|word| !word.is_empty())
                .map(str::to_owned)
                .collect();
            // `KEEL_SNAPSHOTS_SET=readme`: the README's, on the demo project.
            let shots = match std::env::var("KEEL_SNAPSHOTS_SET").as_deref() {
                Ok("readme") => readme_shots(),
                _ => shots(),
            };
            for shot in shots {
                // Esc first, outside the window's own update: it closes a
                // menu the last picture left open.
                let _ = cx.update_window(handle, |_, window, cx| {
                    window.dispatch_keystroke(gpui::Keystroke::parse("escape").unwrap(), cx);
                });
                let _ = cx.update_window(handle, |_, window, cx| {
                    workbench.update(cx, |workbench, cx| (shot.prepare)(workbench, window, cx))
                });
                if !only.is_empty() && !only.iter().any(|word| shot.name.contains(word.as_str())) {
                    draw(handle, cx);
                    continue;
                }
                // KEEL_SNAPSHOTS_WAIT: milliseconds more, for a language
                // server to read a small project.
                if let Some(wait) = std::env::var("KEEL_SNAPSHOTS_WAIT")
                    .ok()
                    .and_then(|wait| wait.parse::<u64>().ok())
                {
                    cx.background_executor()
                        .timer(Duration::from_millis(wait))
                        .await;
                }
                // Animations start on the first frame drawn: let them end.
                for _ in 0..6 {
                    draw(handle, cx);
                    cx.background_executor()
                        .timer(Duration::from_millis(120))
                        .await;
                }
                take(handle, out.join(format!("{}.png", shot.name)), cx);
            }
            cx.update(|cx| cx.quit());
        })
        .detach();
    });
}
