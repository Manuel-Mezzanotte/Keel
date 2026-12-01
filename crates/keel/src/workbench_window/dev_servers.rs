//! The project's dev servers, from `.claude/launch.json`, the file the
//! desktop app of Claude Code uses: each with its name, its command and
//! the port it answers on. A server starts in a terminal of its own, at
//! the prompt of the user's shell (its PATH has `pnpm`), and once its port
//! answers its page opens, in the page that started it or in a new tab.
//! Stopping it closes its terminal; a server that stops by itself leaves
//! its terminal open, with what it said, and starts there again. A server
//! already answering only gets its page.

use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use gpui::WeakEntity;
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_component::{Icon, Selectable as _, Sizable as _};
use gpui_kit_assets::IconName;

use super::terminal_view::{self, TerminalView};
use super::*;

actions!(keel, [ChooseDevServer]);

/// Starts a server of `.claude/launch.json`; its page goes to `page`, the
/// tab of a page, when there is one.
#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(namespace = keel, no_json)]
pub(crate) struct StartDevServer {
    pub name: String,
    pub page: Option<String>,
}

#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(namespace = keel, no_json)]
pub(crate) struct StopDevServer {
    pub name: String,
}

/// Opens `.claude/launch.json`, from the «Server» menu.
#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(namespace = keel, no_json)]
pub(crate) struct OpenDevServersFile {
    pub path: PathBuf,
}

/// How long a server has to answer on its port.
const PATIENCE: Duration = Duration::from_secs(120);
const KNOCK: Duration = Duration::from_millis(400);

/// A configuration of `.claude/launch.json`.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct LaunchConfig {
    pub(super) name: String,
    /// The program, with `args`; none to open its page only.
    pub(super) program: Option<String>,
    pub(super) args: Vec<String>,
    pub(super) port: Option<u16>,
    pub(super) url: Option<String>,
    /// Its folder, from the project's.
    pub(super) cwd: Option<String>,
    pub(super) env: Vec<(String, String)>,
}

impl LaunchConfig {
    /// The page it serves.
    pub(super) fn page(&self) -> Option<String> {
        self.url
            .clone()
            .or_else(|| self.port.map(|port| format!("http://localhost:{port}")))
    }

    /// The command line it runs.
    pub(super) fn command(&self) -> Option<String> {
        self.program
            .as_deref()
            .map(|program| shell_line(program, &self.args))
    }
}

/// The file of the servers, in the project `root`.
pub(super) fn launch_file(root: &Path) -> PathBuf {
    root.join(".claude").join("launch.json")
}

/// The configurations of `.claude/launch.json` in the project `root`.
pub(super) fn read_launch(root: &Path) -> Vec<LaunchConfig> {
    let Ok(text) = std::fs::read_to_string(launch_file(root)) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return Vec::new();
    };
    value["configurations"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|config| {
            let name = config["name"].as_str()?.trim().to_owned();
            if name.is_empty() {
                return None;
            }
            Some(LaunchConfig {
                name,
                program: config["runtimeExecutable"]
                    .as_str()
                    .filter(|program| !program.trim().is_empty())
                    .map(str::to_owned),
                args: config["runtimeArgs"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|arg| match arg {
                        Value::String(text) => Some(text.clone()),
                        Value::Number(number) => Some(number.to_string()),
                        _ => None,
                    })
                    .collect(),
                port: config["port"]
                    .as_u64()
                    .and_then(|port| u16::try_from(port).ok()),
                url: config["url"].as_str().map(str::to_owned),
                cwd: config["cwd"].as_str().map(str::to_owned),
                env: config["env"]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .filter_map(|(key, value)| Some((key.clone(), value.as_str()?.to_owned())))
                    .collect(),
            })
        })
        .collect()
}

/// A command line as a shell reads it: a word with spaces or other signs
/// goes in single quotes.
pub(super) fn shell_line(program: &str, args: &[String]) -> String {
    let quoted = |word: &str| {
        let plain = !word.is_empty()
            && word
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_./:=@%+,".contains(c));
        if plain {
            word.to_owned()
        } else {
            format!("'{}'", word.replace('\'', r"'\''"))
        }
    };
    std::iter::once(program)
        .chain(args.iter().map(String::as_str))
        .map(quoted)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether something answers on `port` here, on IPv4 or on IPv6: Vite may
/// listen on `::1` alone.
pub(super) fn port_answers(port: u16) -> bool {
    let wait = Duration::from_millis(250);
    [
        SocketAddr::from(([127, 0, 0, 1], port)),
        SocketAddr::from(([0, 0, 0, 0, 0, 0, 0, 1], port)),
    ]
    .iter()
    .any(|address| TcpStream::connect_timeout(address, wait).is_ok())
}

/// A server started from here, and its terminal.
pub(super) struct DevServer {
    pub(super) name: String,
    /// The command line it runs, as the shell tells it back when it ends.
    pub(super) command: String,
    pub(super) terminal: WeakEntity<TerminalView>,
    /// Its command runs; when it ends the terminal stays, with what it said.
    pub(super) running: bool,
    /// Its port answers.
    pub(super) ready: bool,
    _waiting: Option<Task<()>>,
}

impl Workbench {
    /// The configurations of the project's `.claude/launch.json`.
    pub(super) fn launch_configs(&self) -> Vec<LaunchConfig> {
        self.project
            .root
            .as_deref()
            .map(read_launch)
            .unwrap_or_default()
    }

    /// The server `name`, while it runs.
    pub(super) fn running_dev_server(&self, name: &str) -> Option<&DevServer> {
        self.dev_servers.iter().find(|server| {
            server.name == name && server.running && server.terminal.upgrade().is_some()
        })
    }

    /// Starts the server `name`; its page opens once its port answers, in
    /// the page `page` when it is open.
    pub(super) fn start_dev_server(
        &mut self,
        name: &str,
        page: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(config) = self
            .launch_configs()
            .into_iter()
            .find(|config| config.name == name)
        else {
            let message = self
                .words(
                    "«{name}» non è in .claude/launch.json",
                    "“{name}” is not in .claude/launch.json",
                )
                .replace("{name}", name);
            self.report(message);
            cx.notify();
            return;
        };
        if self.running_dev_server(name).is_some() {
            if let Some(url) = config.page() {
                self.open_dev_page(&url, page, window, cx);
            }
            return;
        }
        // Answering already, or nothing to run: its page only.
        let answering = config.port.is_some_and(port_answers);
        let Some(command) = config.command().filter(|_| !answering) else {
            if let Some(url) = config.page() {
                self.open_dev_page(&url, page, window, cx);
            }
            return;
        };
        // Its terminal, when it stopped by itself, or a new one.
        let kept = self
            .dev_servers
            .iter()
            .find(|server| server.name == name)
            .and_then(|server| server.terminal.upgrade());
        let view = match kept {
            Some(view) => view,
            None => {
                let root = self
                    .project
                    .root
                    .clone()
                    .unwrap_or_else(|| self.terminal_folder());
                let cwd = config
                    .cwd
                    .as_deref()
                    .map_or_else(|| root.clone(), |folder| root.join(folder));
                let mut spawn = terminal_view::shell_spawn(cwd, cx);
                spawn.env.extend(config.env.iter().cloned());
                let Some(view) = self.add_terminal(spawn, None, false, window, cx) else {
                    return;
                };
                self.name_terminal(&view, config.name.clone());
                view
            }
        };
        if let Some(index) = self.terminal_index(&view) {
            self.active_terminal = index;
            self.layout.show_panel_view(PanelView::Terminal);
        }
        view.update(cx, |view, cx| view.run_at_prompt(&command, cx));
        let waiting = config
            .port
            .map(|port| self.wait_for_dev_server(name, port, config.page(), page, window, cx));
        self.dev_servers.retain(|server| server.name != name);
        self.dev_servers.push(DevServer {
            name: name.to_owned(),
            command,
            terminal: view.downgrade(),
            running: true,
            ready: config.port.is_none(),
            _waiting: waiting,
        });
        cx.notify();
    }

    /// Knocks on the server's port until it answers, then opens its page.
    fn wait_for_dev_server(
        &mut self,
        name: &str,
        port: u16,
        url: Option<String>,
        page: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        let name = name.to_owned();
        cx.spawn_in(window, async move |this, cx| {
            let started = std::time::Instant::now();
            while started.elapsed() < PATIENCE {
                let answers = cx.background_spawn(async move { port_answers(port) }).await;
                let going = this
                    .update_in(cx, |this, window, cx| {
                        if this.running_dev_server(&name).is_none() {
                            return false;
                        }
                        if !answers {
                            return true;
                        }
                        if let Some(server) = this
                            .dev_servers
                            .iter_mut()
                            .find(|server| server.name == name)
                        {
                            server.ready = true;
                        }
                        if let Some(url) = &url {
                            this.open_dev_page(url, page.clone(), window, cx);
                        }
                        cx.notify();
                        false
                    })
                    .unwrap_or(false);
                if !going {
                    return;
                }
                cx.background_executor().timer(KNOCK).await;
            }
        })
    }

    /// The server's page: in the page that started it, or in a new tab.
    fn open_dev_page(
        &mut self,
        url: &str,
        page: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match page.filter(|uri| self.web_pages.contains_key(uri)) {
            Some(uri) => self.show_web_address(&uri, url, window, cx),
            None => self.open_web_page(url, window, cx),
        }
    }

    /// Stops the server `name`: its terminal closes, and its shell with it.
    pub(super) fn stop_dev_server(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let terminal = self
            .dev_servers
            .iter()
            .find(|server| server.name == name)
            .and_then(|server| server.terminal.upgrade());
        self.dev_servers.retain(|server| server.name != name);
        if let Some(index) = terminal.and_then(|view| self.terminal_index(&view)) {
            self.remove_terminal(index, window, cx);
        }
        cx.notify();
    }

    /// A command ended in a terminal: if it was a server's, the server
    /// stopped by itself, and its terminal keeps what it said.
    pub(super) fn dev_server_command_finished(
        &mut self,
        view: &Entity<TerminalView>,
        command: &terminal::ShellCommand,
        cx: &mut Context<Self>,
    ) {
        let Some(text) = command.text.as_deref() else {
            return;
        };
        let Some(server) = self.dev_servers.iter_mut().find(|server| {
            server.running
                && server.command.trim() == text.trim()
                && server.terminal.upgrade().as_ref() == Some(view)
        }) else {
            return;
        };
        server.running = false;
        server.ready = false;
        server._waiting = None;
        let name = server.name.clone();
        let exit = command.exit.map_or("?".to_owned(), |exit| exit.to_string());
        let message = self
            .words(
                "Il server «{name}» si è fermato (uscita {exit})",
                "The server “{name}” stopped (exit {exit})",
            )
            .replace("{name}", &name)
            .replace("{exit}", &exit);
        self.report(message);
        cx.notify();
    }

    /// The palette's choice of a server of `.claude/launch.json`: a server
    /// that runs stops, the others start.
    fn choose_dev_server(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let configs = self.launch_configs();
        if configs.is_empty() {
            let message = self
                .words(
                    "Il progetto non ha server in .claude/launch.json",
                    "The project has no servers in .claude/launch.json",
                )
                .to_owned();
            self.report(message);
            cx.notify();
            return;
        }
        let items = configs
            .iter()
            .map(|config| {
                let mut item = crate::quick_pick::PickItem::new(config.name.clone());
                item.detail = Some(if self.running_dev_server(&config.name).is_some() {
                    self.words(
                        "in corso: sceglilo per fermarlo",
                        "running: choose it to stop it",
                    )
                    .to_owned()
                } else {
                    config
                        .command()
                        .or_else(|| config.page())
                        .unwrap_or_default()
                });
                item
            })
            .collect();
        let chosen = crate::quick_pick::show(
            Some(self.words("Server di sviluppo", "Dev Servers").to_owned()),
            None,
            items,
            window,
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Some(index)) = chosen.await else {
                return;
            };
            this.update_in(cx, |this, window, cx| {
                let Some(config) = configs.get(index) else {
                    return;
                };
                if this.running_dev_server(&config.name).is_some() {
                    this.stop_dev_server(&config.name, window, cx);
                } else {
                    this.start_dev_server(&config.name, None, window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// The «Server» menu of a page's bar: the servers of
    /// `.claude/launch.json`, each to start or to stop, and the file.
    pub(super) fn render_dev_server_menu(
        &self,
        uri: &str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let root = self.project.root.clone();
        let page = uri.to_owned();
        let workbench = cx.entity().downgrade();
        let shown = uri.to_owned();
        // By name, whether it answers.
        let running: Vec<(String, bool)> = self
            .dev_servers
            .iter()
            .filter(|server| server.running && server.terminal.upgrade().is_some())
            .map(|server| (server.name.clone(), server.ready))
            .collect();
        let words = match self.language {
            UiLanguage::Italian => [
                "Avvia",
                "Ferma",
                "in avvio…",
                "Nessun server in .claude/launch.json",
                "Apri .claude/launch.json",
            ],
            UiLanguage::English => [
                "Start",
                "Stop",
                "starting…",
                "No servers in .claude/launch.json",
                "Open .claude/launch.json",
            ],
        };
        Button::new(gpui::SharedString::from(format!("web-servers-{uri}")))
            .ghost()
            .small()
            .icon(Icon::new(IconName::Server))
            .selected(!running.is_empty())
            .debug_selector(|| "web-servers".to_owned())
            .tooltip(self.words(
                "Server di sviluppo (.claude/launch.json)",
                "Dev Servers (.claude/launch.json)",
            ))
            .dropdown_menu(move |menu, _, _| {
                let [start, stop, starting, none, open] = words;
                let configs = root.as_deref().map(read_launch).unwrap_or_default();
                let mut menu = menu.min_w(px(220.));
                if configs.is_empty() {
                    menu = menu.label(none);
                }
                for config in configs {
                    let state = running
                        .iter()
                        .find(|(name, _)| name == &config.name)
                        .map(|(_, ready)| *ready);
                    let name = config.name.clone();
                    let item = match state {
                        Some(ready) => PopupMenuItem::new(if ready {
                            format!("{stop} {name}")
                        } else {
                            format!("{stop} {name} ({starting})")
                        })
                        .icon(Icon::new(IconName::Square))
                        .on_click(move |_, window, cx| {
                            window
                                .dispatch_action(Box::new(StopDevServer { name: name.clone() }), cx)
                        }),
                        None => {
                            let page = page.clone();
                            PopupMenuItem::new(format!("{start} {name}"))
                                .icon(Icon::new(IconName::Play))
                                .on_click(move |_, window, cx| {
                                    window.dispatch_action(
                                        Box::new(StartDevServer {
                                            name: name.clone(),
                                            page: Some(page.clone()),
                                        }),
                                        cx,
                                    )
                                })
                        }
                    };
                    menu = menu.item(item);
                }
                if let Some(file) = root
                    .as_deref()
                    .map(launch_file)
                    .filter(|file| file.is_file())
                {
                    menu = menu.separator().item(PopupMenuItem::new(open).on_click(
                        move |_, window, cx| {
                            window.dispatch_action(
                                Box::new(OpenDevServersFile { path: file.clone() }),
                                cx,
                            )
                        },
                    ));
                }
                menu
            })
            // The page is drawn over the window: it gives way to the menu.
            // After the event that opened or closed it, which may come
            // while the window is busy.
            .on_open_change(move |open, _, cx| {
                let (open, workbench, shown) = (*open, workbench.clone(), shown.clone());
                cx.defer(move |cx| {
                    workbench
                        .update(cx, |this, cx| {
                            if let Some(page) = this.web_pages.get_mut(&shown) {
                                page.covered = open;
                            }
                            cx.notify();
                        })
                        .ok();
                });
            })
    }

    /// A server that runs in `terminal`, for the snapshots: none starts.
    #[cfg(feature = "snapshots")]
    pub(super) fn pretend_dev_server(&mut self, name: &str, terminal: &Entity<TerminalView>) {
        self.dev_servers.push(DevServer {
            name: name.to_owned(),
            command: String::new(),
            terminal: terminal.downgrade(),
            running: true,
            ready: true,
            _waiting: None,
        });
    }

    pub(super) fn dev_server_actions(&self, root: gpui::Div, cx: &mut Context<Self>) -> gpui::Div {
        root.on_action(cx.listener(|this, action: &StartDevServer, window, cx| {
            this.start_dev_server(&action.name, action.page.clone(), window, cx)
        }))
        .on_action(cx.listener(|this, action: &StopDevServer, window, cx| {
            this.stop_dev_server(&action.name, window, cx)
        }))
        .on_action(
            cx.listener(|this, action: &OpenDevServersFile, window, cx| {
                this.open_file(&action.path, window, cx)
            }),
        )
        .on_action(
            cx.listener(|this, _: &ChooseDevServer, window, cx| this.choose_dev_server(window, cx)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_servers_are_read_from_launch_json() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join(".claude")).unwrap();
        std::fs::write(
            launch_file(root.path()),
            r#"{ "version": "0.0.1", "configurations": [
                { "name": "site", "runtimeExecutable": "pnpm", "runtimeArgs": ["-C", "../KeelSite", "dev", "--port", 5199], "port": 5199 },
                { "name": "api", "runtimeExecutable": "cargo", "runtimeArgs": ["run"], "port": 8080, "url": "http://localhost:8080/health", "cwd": "server", "env": { "RUST_LOG": "info" } },
                { "name": "staging", "url": "https://staging.example.com" },
                { "runtimeExecutable": "nameless" }
            ] }"#,
        )
        .unwrap();
        let configs = read_launch(root.path());
        assert_eq!(configs.len(), 3);
        assert_eq!(configs[0].name, "site");
        assert_eq!(
            configs[0].command().as_deref(),
            Some("pnpm -C ../KeelSite dev --port 5199")
        );
        assert_eq!(configs[0].page().as_deref(), Some("http://localhost:5199"));
        assert_eq!(
            configs[1].page().as_deref(),
            Some("http://localhost:8080/health")
        );
        assert_eq!(configs[1].cwd.as_deref(), Some("server"));
        assert_eq!(configs[1].env, [("RUST_LOG".to_owned(), "info".to_owned())]);
        assert_eq!(configs[2].command(), None);
        assert!(read_launch(&root.path().join("nothing")).is_empty());
    }

    #[test]
    fn a_command_line_is_quoted_for_the_shell() {
        assert_eq!(
            shell_line("pnpm", &["-C".into(), "../KeelSite".into(), "dev".into()]),
            "pnpm -C ../KeelSite dev"
        );
        assert_eq!(
            shell_line(
                "node",
                &["my server.js".into(), "it's".into(), String::new()]
            ),
            r"node 'my server.js' 'it'\''s' ''"
        );
    }

    #[test]
    fn a_port_answers_when_something_listens() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(port_answers(port));
        drop(listener);
        assert!(!port_answers(port));
    }
}

#[cfg(test)]
mod server_tests {
    use std::fs;
    use std::time::Instant;

    use gpui::{TestAppContext, VisualTestContext};

    use super::*;

    /// A port nothing listens on.
    fn free_port() -> u16 {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    }

    fn project<'a>(
        launch: &str,
        cx: &'a mut TestAppContext,
    ) -> (
        tempfile::TempDir,
        Entity<Workbench>,
        &'a mut VisualTestContext,
    ) {
        cx.executor().allow_parking();
        cx.update(|cx| {
            gpui_component::init(cx);
            crate::workbench_window::init(cx);
        });
        let folder = tempfile::tempdir().unwrap();
        let base = fs::canonicalize(folder.path()).unwrap();
        let home = base.join("home");
        fs::create_dir(&home).unwrap();
        fs::write(home.join(".zshrc"), "PS1='$ '\n").unwrap();
        terminal_view::TEST_HOME.with(|test| *test.borrow_mut() = Some(home));
        let root = base.join("app");
        fs::create_dir_all(root.join(".claude")).unwrap();
        fs::create_dir_all(root.join("public")).unwrap();
        fs::write(root.join("public/index.html"), "<h1>ciao</h1>").unwrap();
        fs::write(launch_file(&root), launch).unwrap();
        let settings = Settings::load(base.join("settings.json"), None);
        let opening = Opening::new(Some(root), None);
        let (view, cx) =
            cx.add_window_view(|window, cx| Workbench::new(opening, settings, None, window, cx));
        (folder, view, cx)
    }

    fn wait_until(
        cx: &mut VisualTestContext,
        what: &str,
        check: impl Fn(&mut VisualTestContext) -> bool,
    ) {
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            cx.executor().advance_clock(Duration::from_millis(100));
            cx.run_until_parked();
            if check(cx) {
                return;
            }
            assert!(Instant::now() < deadline, "gave up waiting for {what}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn terminal_names(view: &Entity<Workbench>, cx: &mut VisualTestContext) -> Vec<String> {
        view.read_with(cx, |view, _| {
            view.terminals
                .iter()
                .filter_map(|tab| tab.name.clone())
                .collect()
        })
    }

    #[gpui::test]
    fn a_server_starts_in_its_terminal_its_page_opens_and_it_stops(cx: &mut TestAppContext) {
        let port = free_port();
        let launch = format!(
            r#"{{ "version": "0.0.1", "configurations": [
                {{ "name": "files", "runtimeExecutable": "python3",
                   "runtimeArgs": ["-m", "http.server", "--bind", "127.0.0.1", {port}],
                   "cwd": "public", "port": {port} }},
                {{ "name": "docs", "url": "http://localhost:{port}/index.html" }}
            ] }}"#
        );
        let (_folder, view, cx) = project(&launch, cx);
        // The page it starts from, in its bar.
        let uri = view.update_in(cx, |view, window, cx| {
            view.open_web_page("about:blank", window, cx);
            let uri = view.web_pages.keys().next().unwrap().clone();
            view.start_dev_server("files", Some(uri.clone()), window, cx);
            uri
        });
        assert_eq!(terminal_names(&view, cx), ["files"]);
        wait_until(cx, "the server's page", |cx| {
            view.read_with(cx, |view, _| {
                view.running_dev_server("files")
                    .is_some_and(|server| server.ready)
            })
        });
        view.read_with(cx, |view, cx| {
            let page = &view.web_pages[&uri];
            let url = format!("http://localhost:{port}");
            assert_eq!(page.state.url, url);
            // The bar shows it.
            assert_eq!(page.address.read(cx).value().as_ref(), url);
            assert_eq!(view.web_pages.len(), 1);
        });
        assert!(port_answers(port));

        // Started again while it runs: its page, no other terminal.
        view.update_in(cx, |view, window, cx| {
            view.start_dev_server("files", None, window, cx)
        });
        cx.run_until_parked();
        assert_eq!(terminal_names(&view, cx), ["files"]);
        assert_eq!(view.read_with(cx, |view, _| view.web_pages.len()), 2);

        // A server that is only a page opens it.
        view.update_in(cx, |view, window, cx| {
            view.start_dev_server("docs", None, window, cx)
        });
        view.read_with(cx, |view, _| {
            assert_eq!(view.web_pages.len(), 3);
            assert!(
                view.web_pages.values().any(|page| {
                    page.state.url == format!("http://localhost:{port}/index.html")
                })
            );
            assert!(view.running_dev_server("docs").is_none());
        });

        // Stopped: its terminal closes, and the server with its shell.
        view.update_in(cx, |view, window, cx| {
            view.stop_dev_server("files", window, cx)
        });
        assert!(terminal_names(&view, cx).is_empty());
        wait_until(cx, "the server to end", |_| !port_answers(port));
        assert!(view.read_with(cx, |view, _| view.dev_servers.is_empty()));
    }

    #[gpui::test]
    fn the_server_menu_has_the_page_give_way_while_it_is_open(cx: &mut TestAppContext) {
        let launch = r#"{ "configurations": [ { "name": "files", "runtimeExecutable": "true", "port": 1 } ] }"#;
        let (_folder, view, cx) = project(launch, cx);
        let uri = view.update_in(cx, |view, window, cx| {
            view.open_web_page("about:blank", window, cx);
            view.web_pages.keys().next().unwrap().clone()
        });
        let covered =
            |cx: &mut VisualTestContext| view.read_with(cx, |view, _| view.web_pages[&uri].covered);
        cx.run_until_parked();
        let button = cx.debug_bounds("web-servers").unwrap();
        cx.simulate_click(button.center(), gpui::Modifiers::default());
        cx.run_until_parked();
        assert!(covered(cx));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(!covered(cx));
    }

    #[gpui::test]
    fn a_server_that_stops_by_itself_keeps_its_terminal_and_starts_there_again(
        cx: &mut TestAppContext,
    ) {
        let port = free_port();
        let launch = format!(
            r#"{{ "configurations": [
                {{ "name": "broken", "runtimeExecutable": "sh",
                   "runtimeArgs": ["-c", "echo 'porta occupata'; exit 3"], "port": {port} }}
            ] }}"#
        );
        let (_folder, view, cx) = project(&launch, cx);
        view.update_in(cx, |view, window, cx| {
            view.start_dev_server("broken", None, window, cx)
        });
        let stopped = |cx: &mut VisualTestContext| {
            view.read_with(cx, |view, _| {
                view.running_dev_server("broken").is_none()
                    && view
                        .status_message
                        .as_deref()
                        .is_some_and(|message| message.contains("broken"))
            })
        };
        wait_until(cx, "the server to stop", stopped);
        let message = view.read_with(cx, |view, _| view.status_message.clone().unwrap());
        assert!(message.contains('3'), "{message}");
        // Its terminal stays, with what it said; no page opened.
        assert_eq!(terminal_names(&view, cx), ["broken"]);
        assert!(view.read_with(cx, |view, _| view.web_pages.is_empty()));

        // Started again, there.
        view.update(cx, |view, _| view.status_message = None);
        view.update_in(cx, |view, window, cx| {
            view.start_dev_server("broken", None, window, cx)
        });
        assert!(view.read_with(cx, |view, _| view.running_dev_server("broken").is_some()));
        wait_until(cx, "the server to stop again", stopped);
        assert_eq!(terminal_names(&view, cx), ["broken"]);

        // A name the file does not have is said so.
        view.update_in(cx, |view, window, cx| {
            view.start_dev_server("other", None, window, cx)
        });
        let message = view.read_with(cx, |view, _| view.status_message.clone().unwrap());
        assert!(message.contains("other"), "{message}");
    }
}
