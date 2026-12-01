//! "Customize Claude", in a tab, as the Customize menu of Claude Code's
//! extension:
//!
//! - the MCP servers with their state, as the adapter's `/mcp` lists them,
//!   read in a session of its own in the project's folder (which sees the
//!   project's servers too), deleted once it answered: no tokens are spent.
//!   Reconnect, Turn on and Turn off run `/mcp …` in the chat in view, where
//!   the servers work, as if written there;
//! - the rules of the permissions (allow, ask, deny) of Claude Code's three
//!   settings files, to add and to take out;
//! - the CLAUDE.md files, to open, or to start;
//! - the hooks, by event, with their file.

use ai::customize::{Hook, McpServer, Rule, RuleKind, Scope};
use gpui::{AnyElement, Entity, StatefulInteractiveElement as _};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::{Input, InputState};
use gpui_component::{ActiveTheme as _, Icon, Selectable as _, Sizable as _};
use gpui_kit_assets::IconName;

use super::shell::Colors;
use super::*;

actions!(keel, [CustomizeClaude]);

/// What the page knows and holds.
pub(super) struct Customize {
    /// The servers, once read; none before.
    pub(super) servers: Option<Vec<McpServer>>,
    pub(super) reading: bool,
    pub(super) error: Option<String>,
    /// The session `/mcp` runs in, and what it answered so far.
    pub(super) session: Option<(String, String)>,
    /// The field of a new rule, and where it goes.
    pub(super) rule: Option<Entity<InputState>>,
    pub(super) rule_kind: RuleKind,
    pub(super) rule_scope: Scope,
    /// Claude Code's folder, for the tests: `~/.claude` otherwise.
    pub(super) claude_dir: Option<PathBuf>,
    task: Option<Task<()>>,
}

impl Default for Customize {
    fn default() -> Self {
        Self {
            servers: None,
            reading: false,
            error: None,
            session: None,
            rule: None,
            rule_kind: RuleKind::Allow,
            rule_scope: Scope::Local,
            claude_dir: None,
            task: None,
        }
    }
}

impl Workbench {
    fn customize_claude_dir(&self) -> Option<PathBuf> {
        self.agent_panel
            .customize
            .claude_dir
            .clone()
            .or_else(ai::history::claude_dir)
    }

    /// Opens the page, and reads the servers once Claude is there.
    pub(super) fn open_customize(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.agent_panel.customize.rule.is_none() {
            let placeholder = "Bash(npm run test:*)";
            self.agent_panel.customize.rule =
                Some(cx.new(|cx| InputState::new(window, cx).placeholder(placeholder)));
        }
        self.open_page(super::settings_view::PageKind::Customize, window, cx);
        self.ensure_agent(window, cx);
        self.read_mcp_servers(cx);
    }

    /// Reads the servers with `/mcp`, in a session of its own in the
    /// project's folder, deleted once it answered.
    pub(super) fn read_mcp_servers(&mut self, cx: &mut Context<Self>) {
        if self.agent_panel.customize.reading {
            return;
        }
        self.agent_panel.customize.reading = true;
        self.agent_panel.customize.error = None;
        let folder = self.agent_chat_folder();
        self.agent_panel.customize.task = Some(cx.spawn(async move |this, cx| {
            // Claude may still be starting: it is waited for, a while.
            let mut agent = None;
            for _ in 0..120 {
                agent = this
                    .update(cx, |this, _| this.agent_panel.agent.clone())
                    .ok()
                    .flatten();
                if agent.is_some() {
                    break;
                }
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(250))
                    .await;
            }
            let Some(agent) = agent else {
                this.update(cx, |this, cx| {
                    let said = this.words("Claude non è partito", "Claude did not start");
                    let customize = &mut this.agent_panel.customize;
                    customize.reading = false;
                    customize.error = Some(said.to_owned());
                    cx.notify();
                })
                .ok();
                return;
            };
            let answered = async {
                let session = agent.new_session(&folder).await?;
                let id = session["sessionId"]
                    .as_str()
                    .ok_or_else(|| anyhow::anyhow!("no session"))?
                    .to_owned();
                this.update(cx, |this, _| {
                    this.agent_panel.customize.session = Some((id.clone(), String::new()))
                })?;
                let turn = agent.prompt(&id, vec![ai::acp::text_block("/mcp")]).await;
                let _ = agent.delete_session(&id).await;
                turn.map(|_| ())
            }
            .await;
            this.update(cx, |this, cx| {
                let customize = &mut this.agent_panel.customize;
                customize.reading = false;
                let text = customize
                    .session
                    .take()
                    .map(|(_, text)| text)
                    .unwrap_or_default();
                match answered {
                    Ok(()) => customize.servers = Some(ai::customize::parse_mcp_status(&text)),
                    Err(error) => customize.error = Some(format!("{error:#}")),
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// An update of the session `/mcp` runs in: its answer. Whether it was
    /// one.
    pub(super) fn customize_update(&mut self, params: &Value) -> bool {
        let Some((session, text)) = &mut self.agent_panel.customize.session else {
            return false;
        };
        if params["sessionId"].as_str() != Some(session.as_str()) {
            return false;
        }
        if params["update"]["sessionUpdate"] == "agent_message_chunk" {
            text.push_str(
                params["update"]["content"]["text"]
                    .as_str()
                    .unwrap_or_default(),
            );
        }
        true
    }

    /// Reconnect, Turn on, Turn off: `/mcp …` in the chat in view, where
    /// the servers work; the list is read again after.
    fn mcp_action(
        &mut self,
        action: &str,
        server: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let typed = self.agent_panel.input.read(cx).value().to_string();
        self.layout.agent = true;
        self.agent_panel.view = super::agent_panel::AgentView::Agent;
        self.agent_panel.input.update(cx, |input, cx| {
            input.set_value(format!("/mcp {action} {server}"), window, cx)
        });
        self.send_to_agent(window, cx);
        if !typed.trim().is_empty() {
            self.agent_panel
                .input
                .update(cx, |input, cx| input.set_value(typed, window, cx));
        }
        self.agent_panel.customize.servers = None;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(2))
                .await;
            this.update(cx, |this, cx| this.read_mcp_servers(cx)).ok();
        })
        .detach();
    }

    /// Adds the rule written in the field to its list and file.
    fn add_permission_rule(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(field) = self.agent_panel.customize.rule.clone() else {
            return;
        };
        let text = field.read(cx).value().trim().to_owned();
        let (Some(claude), Some(root)) = (self.customize_claude_dir(), self.project.root.clone())
        else {
            return;
        };
        if text.is_empty() {
            return;
        }
        let rule = Rule {
            kind: self.agent_panel.customize.rule_kind,
            scope: self.agent_panel.customize.rule_scope,
            text,
        };
        match ai::customize::add_rule(&claude, &root, &rule) {
            Ok(()) => field.update(cx, |field, cx| field.set_value("", window, cx)),
            Err(error) => self.report(format!("{error:#}")),
        }
        cx.notify();
    }

    fn remove_permission_rule(&mut self, rule: &Rule, cx: &mut Context<Self>) {
        let (Some(claude), Some(root)) = (self.customize_claude_dir(), self.project.root.clone())
        else {
            return;
        };
        if let Err(error) = ai::customize::remove_rule(&claude, &root, rule) {
            self.report(format!("{error:#}"));
        }
        cx.notify();
    }

    /// Opens a CLAUDE.md, starting it with a title when it is not there.
    fn open_memory_file(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if !path.exists() {
            let title = self
                .project
                .root
                .as_ref()
                .and_then(|root| root.file_name())
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Claude".to_owned());
            if let Some(folder) = path.parent() {
                let _ = std::fs::create_dir_all(folder);
            }
            if let Err(error) = std::fs::write(&path, format!("# {title}\n\n")) {
                self.report(format!("{}: {error}", path.display()));
                return;
            }
        }
        self.open_file(&path, window, cx);
    }

    fn scope_label(&self, scope: Scope) -> &'static str {
        match scope {
            Scope::User => self.words("tue", "yours"),
            Scope::Project => self.words("progetto", "project"),
            Scope::Local => self.words("locali", "local"),
        }
    }

    fn rule_kind_label(&self, kind: RuleKind) -> &'static str {
        match kind {
            RuleKind::Allow => self.words("Consenti", "Allow"),
            RuleKind::Ask => self.words("Chiedi", "Ask"),
            RuleKind::Deny => self.words("Nega", "Deny"),
        }
    }

    /// The page.
    pub(super) fn render_customize_page(
        &self,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let claude = self.customize_claude_dir();
        let root = self.project.root.clone();
        let section = |title: &'static str, about: &'static str| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_base()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(colors.text)
                        .child(title),
                )
                .child(div().text_sm().text_color(colors.muted).child(about))
        };
        let card = || {
            div()
                .flex()
                .flex_col()
                .rounded(px(8.))
                .border_1()
                .border_color(colors.border)
                .p_1()
        };
        let line = |id: gpui::ElementId| {
            div()
                .id(id)
                .min_h(px(30.))
                .px_2()
                .flex()
                .items_center()
                .gap_2()
                .rounded(px(6.))
                .text_sm()
        };
        let theme = cx.theme();
        let (green, red, orange) = (theme.success, theme.danger, theme.warning);

        // MCP servers.
        let customize = &self.agent_panel.customize;
        let mut servers = card();
        match (&customize.servers, customize.reading, &customize.error) {
            (_, true, _) => {
                servers = servers.child(
                    line("mcp-reading".into())
                        .text_color(colors.muted)
                        .child(self.words("Leggo i server…", "Reading the servers…")),
                )
            }
            (_, _, Some(error)) => {
                servers = servers.child(
                    line("mcp-error".into())
                        .text_color(red)
                        .child(error.clone()),
                )
            }
            (Some(list), _, _) if list.is_empty() => {
                servers = servers.child(line("mcp-none".into()).text_color(colors.muted).child(
                    self.words(
                        "Nessun server MCP in questo progetto.",
                        "No MCP servers in this project.",
                    ),
                ))
            }
            (Some(list), _, _) => {
                for (index, server) in list.iter().enumerate() {
                    let (dot, state) = match server.status.as_str() {
                        "connected" => (green, self.words("collegato", "connected")),
                        "failed" => (red, self.words("non riuscito", "failed")),
                        "needs-auth" => {
                            (orange, self.words("da autenticare", "needs authentication"))
                        }
                        "pending" => (colors.faint, self.words("si collega", "connecting")),
                        "disabled" => (colors.faint, self.words("spento", "off")),
                        _ => (colors.faint, ""),
                    };
                    let (name, detail) = (server.name.clone(), server.detail.clone());
                    let mut actions: Vec<Button> = Vec::new();
                    let action = |id: &'static str, label: &'static str, verb: &'static str| {
                        let name = name.clone();
                        Button::new((id, index))
                            .ghost()
                            .xsmall()
                            .label(label)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.mcp_action(verb, &name, window, cx)
                            }))
                    };
                    if matches!(server.status.as_str(), "failed" | "needs-auth" | "pending") {
                        actions.push(action(
                            "mcp-reconnect",
                            self.words("Riconnetti", "Reconnect"),
                            "reconnect",
                        ));
                    }
                    if server.status == "disabled" {
                        actions.push(action(
                            "mcp-enable",
                            self.words("Accendi", "Turn On"),
                            "enable",
                        ));
                    } else {
                        actions.push(action(
                            "mcp-disable",
                            self.words("Spegni", "Turn Off"),
                            "disable",
                        ));
                    }
                    servers = servers.child(
                        line(("mcp-server", index).into())
                            .debug_selector(move || format!("mcp-server-{index}"))
                            .child(div().flex_none().size(px(8.)).rounded_full().bg(dot))
                            .child(div().flex_none().text_color(colors.text).child(name))
                            .child(
                                div()
                                    .flex_none()
                                    .text_xs()
                                    .text_color(colors.muted)
                                    .child(state),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_xs()
                                    .text_color(colors.faint)
                                    .child(detail),
                            )
                            .children(actions),
                    );
                }
            }
            (None, false, None) => {}
        }
        let mcp = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_start()
                    .child(div().flex_1().min_w_0().child(section(
                        self.words("Server MCP", "MCP Servers"),
                        self.words(
                            "Come li vede Claude in questo progetto. Riconnetti, Accendi e Spegni agiscono nella chat aperta.",
                            "As Claude sees them in this project. Reconnect, Turn On and Turn Off work in the open chat.",
                        ),
                    )))
                    .child(
                        Button::new("mcp-refresh")
                            .ghost()
                            .small()
                            .icon(Icon::new(IconName::RefreshCw))
                            .tooltip(self.words("Leggi di nuovo", "Read Again"))
                            .on_click(cx.listener(|this, _, _, cx| this.read_mcp_servers(cx))),
                    ),
            )
            .child(servers);

        // Rules of the permissions.
        let rules = match (&claude, &root) {
            (Some(claude), Some(root)) => ai::customize::rules(claude, root),
            _ => Vec::new(),
        };
        let mut rule_card = card();
        for kind in RuleKind::ALL {
            let listed: Vec<&Rule> = rules.iter().filter(|rule| rule.kind == kind).collect();
            if listed.is_empty() {
                continue;
            }
            rule_card = rule_card.child(
                div()
                    .px_2()
                    .pt_1()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.faint)
                    .child(self.rule_kind_label(kind)),
            );
            for rule in listed {
                let index = rules
                    .iter()
                    .position(|known| known == rule)
                    .unwrap_or_default();
                let gone = rule.clone();
                rule_card = rule_card.child(
                    line(("permission-rule", index).into())
                        .debug_selector(move || format!("permission-rule-{index}"))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .font_family(cx.theme().mono_font_family.clone())
                                .text_color(colors.text)
                                .child(rule.text.clone()),
                        )
                        .child(
                            div()
                                .flex_none()
                                .text_xs()
                                .text_color(colors.faint)
                                .child(self.scope_label(rule.scope)),
                        )
                        .child(
                            Button::new(("permission-rule-remove", index))
                                .ghost()
                                .xsmall()
                                .icon(Icon::new(IconName::X))
                                .tooltip(self.words("Togli la regola", "Remove the Rule"))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.remove_permission_rule(&gone, cx)
                                })),
                        ),
                );
            }
        }
        if rules.is_empty() {
            rule_card = rule_card.child(
                line("permission-none".into())
                    .text_color(colors.muted)
                    .child(self.words("Nessuna regola ancora.", "No rules yet.")),
            );
        }
        let choice = |id: &'static str, label: &'static str, selected: bool| {
            Button::new(id)
                .ghost()
                .xsmall()
                .label(label)
                .selected(selected)
        };
        let adding = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_1()
            .children(customize.rule.as_ref().map(|field| {
                div()
                    .flex_1()
                    .min_w(px(220.))
                    .child(Input::new(field).small())
            }))
            .children(RuleKind::ALL.into_iter().map(|kind| {
                choice(
                    match kind {
                        RuleKind::Allow => "rule-allow",
                        RuleKind::Ask => "rule-ask",
                        RuleKind::Deny => "rule-deny",
                    },
                    self.rule_kind_label(kind),
                    customize.rule_kind == kind,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.agent_panel.customize.rule_kind = kind;
                    cx.notify();
                }))
            }))
            .child(div().w(px(1.)).h(px(16.)).bg(colors.border))
            .children(Scope::ALL.into_iter().map(|scope| {
                choice(
                    match scope {
                        Scope::Local => "rule-local",
                        Scope::Project => "rule-project",
                        Scope::User => "rule-user",
                    },
                    self.scope_label(scope),
                    customize.rule_scope == scope,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.agent_panel.customize.rule_scope = scope;
                    cx.notify();
                }))
            }))
            .child(
                Button::new("rule-add")
                    .primary()
                    .small()
                    .label(self.words("Aggiungi", "Add"))
                    .on_click(
                        cx.listener(|this, _, window, cx| this.add_permission_rule(window, cx)),
                    ),
            );
        let permissions = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(section(
                self.words("Regole dei permessi", "Permission Rules"),
                self.words(
                    "Cosa Claude fa senza chiedere, cosa chiede sempre e cosa non fa mai. Locali: solo su questo Mac; progetto: condivise in git; tue: in ogni progetto.",
                    "What Claude does without asking, what it always asks and what it never does. Local: on this Mac only; project: shared in git; yours: in every project.",
                ),
            ))
            .child(rule_card)
            .child(adding);

        // CLAUDE.md.
        let memory = match (&claude, &root) {
            (Some(claude), Some(root)) => ai::customize::memory_files(claude, root).to_vec(),
            _ => Vec::new(),
        };
        let mut memory_card = card();
        for (index, (scope, path)) in memory.into_iter().enumerate() {
            let exists = path.exists();
            let shown = path.display().to_string();
            memory_card = memory_card.child(
                line(("claude-md", index).into())
                    .child(
                        Icon::new(IconName::FileText)
                            .small()
                            .text_color(colors.faint),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(colors.text)
                            .child(shown),
                    )
                    .child(div().text_xs().text_color(colors.faint).child(match scope {
                        Scope::User => {
                            self.words("tuo, per ogni progetto", "yours, for every project")
                        }
                        _ => self.words("del progetto", "the project's"),
                    }))
                    .child(
                        Button::new(("claude-md-open", index))
                            .ghost()
                            .xsmall()
                            .label(if exists {
                                self.words("Apri", "Open")
                            } else {
                                self.words("Crea", "Create")
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_memory_file(path.clone(), window, cx)
                            })),
                    ),
            );
        }
        let memory = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(section(
                "CLAUDE.md",
                self.words(
                    "Quello che Claude legge all'inizio di ogni chat: come è fatto il progetto, le sue regole.",
                    "What Claude reads at the start of every chat: how the project is made, its rules.",
                ),
            ))
            .child(memory_card);

        // Hooks.
        let hooks: Vec<Hook> = match (&claude, &root) {
            (Some(claude), Some(root)) => ai::customize::hooks(claude, root),
            _ => Vec::new(),
        };
        let mut hook_card = card();
        if hooks.is_empty() {
            hook_card = hook_card.child(
                line("hooks-none".into())
                    .text_color(colors.muted)
                    .child(self.words("Nessun hook.", "No hooks.")),
            );
        }
        for (index, hook) in hooks.iter().enumerate() {
            let file = match (&claude, &root) {
                (Some(claude), Some(root)) => Some(hook.scope.file(claude, root)),
                _ => None,
            };
            hook_card = hook_card.child(
                line(("hook", index).into())
                    .child(
                        div()
                            .flex_none()
                            .text_color(colors.text)
                            .child(hook.event.clone()),
                    )
                    .when(!hook.matcher.is_empty(), |row| {
                        row.child(
                            div()
                                .flex_none()
                                .text_xs()
                                .text_color(colors.muted)
                                .child(hook.matcher.clone()),
                        )
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_family(cx.theme().mono_font_family.clone())
                            .text_xs()
                            .text_color(colors.faint)
                            .child(hook.command.clone()),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_xs()
                            .text_color(colors.faint)
                            .child(self.scope_label(hook.scope)),
                    )
                    .children(file.map(|file| {
                        Button::new(("hook-open", index))
                            .ghost()
                            .xsmall()
                            .label(self.words("Apri il file", "Open the File"))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_file(&file, window, cx)
                            }))
                    })),
            );
        }
        let hooks = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(section(
                "Hook",
                self.words(
                    "I comandi che Claude Code fa girare da solo in certi momenti, come dopo ogni modifica.",
                    "The commands Claude Code runs by itself at some moments, such as after each edit.",
                ),
            ))
            .child(hook_card);

        div()
            .id("claude-customize")
            .debug_selector(|| "claude-customize".to_owned())
            .size_full()
            .overflow_y_scroll()
            .bg(colors.editor)
            .child(
                div()
                    .max_w(px(780.))
                    .mx_auto()
                    .px_6()
                    .py_6()
                    .flex()
                    .flex_col()
                    .gap_6()
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(colors.text)
                            .child(self.words("Personalizza Claude", "Customize Claude")),
                    )
                    .child(mcp)
                    .child(permissions)
                    .child(memory)
                    .child(hooks),
            )
            .into_any_element()
    }

    pub(super) fn customize_actions(&self, root: gpui::Div, cx: &mut Context<Self>) -> gpui::Div {
        root.on_action(
            cx.listener(|this, _: &CustomizeClaude, window, cx| this.open_customize(window, cx)),
        )
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use gpui::{TestAppContext, VisualTestContext};

    use super::super::tests::test_settings;
    use super::*;

    fn wait_until(
        cx: &mut VisualTestContext,
        what: &str,
        check: impl Fn(&mut VisualTestContext) -> bool,
    ) {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            cx.executor().advance_clock(Duration::from_millis(250));
            cx.run_until_parked();
            if check(cx) {
                return;
            }
            assert!(Instant::now() < deadline, "timed out waiting for {what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// The page: the servers as `/mcp` lists them, a rule added and one
    /// taken out in their files, Reconnect in the chat, a CLAUDE.md started,
    /// the hooks read. Claude Code's folder is the test's own.
    #[gpui::test]
    fn claude_is_customized_from_its_page(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        cx.update(|cx| {
            gpui_component::init(cx);
            language::register_grammars();
            init(cx);
        });
        let project = tempfile::tempdir().unwrap();
        let root = std::path::absolute(project.path()).unwrap();
        std::fs::create_dir_all(root.join(".git")).unwrap();
        std::fs::create_dir_all(root.join(".claude")).unwrap();
        std::fs::write(
            root.join(".claude/settings.json"),
            r#"{ "permissions": { "deny": ["Read(./.env)"] },
                 "hooks": { "PostToolUse": [ { "matcher": "Edit", "hooks": [ { "type": "command", "command": "cargo fmt" } ] } ] } }"#,
        )
        .unwrap();
        let claude = tempfile::tempdir().unwrap();
        let path = root.join("booking.ts");
        std::fs::write(&path, "const price = 90;\n").unwrap();
        let document = Document::open(&path).unwrap();
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut workbench = Workbench::new(Some(document), test_settings(), None, window, cx);
            workbench.agent_panel.fake = true;
            workbench.layout.agent = true;
            workbench.agent_panel.customize.claude_dir = Some(claude.path().to_path_buf());
            workbench
        });
        view.update_in(cx, |view, window, cx| view.open_customize(window, cx));
        wait_until(cx, "the servers", |cx| {
            view.read_with(cx, |view, _| {
                view.agent_panel
                    .customize
                    .servers
                    .as_ref()
                    .is_some_and(|servers| servers.len() == 2)
            })
        });
        view.read_with(cx, |view, _| {
            let servers = view.agent_panel.customize.servers.clone().unwrap();
            assert_eq!(servers[0].name, "github");
            assert_eq!(servers[0].status, "failed");
            assert_eq!(servers[1].detail, "3 tools");
            // The session `/mcp` ran in is not one of the chats.
            assert!(view.agent_panel.customize.session.is_none());
        });
        cx.update(|window, cx| {
            let _ = window.draw(cx);
        });
        for selector in [
            "claude-customize",
            "mcp-server-0",
            "mcp-server-1",
            "permission-rule-0",
        ] {
            assert!(cx.debug_bounds(selector).is_some(), "{selector}");
        }

        // A rule written, asked, for this Mac only; one taken out.
        view.update_in(cx, |view, window, cx| {
            let field = view.agent_panel.customize.rule.clone().unwrap();
            field.update(cx, |field, cx| {
                field.set_value("Bash(git push:*)", window, cx)
            });
            view.agent_panel.customize.rule_kind = RuleKind::Ask;
            view.agent_panel.customize.rule_scope = Scope::Local;
            view.add_permission_rule(window, cx);
        });
        let local = std::fs::read_to_string(root.join(".claude/settings.local.json")).unwrap();
        assert!(
            local.contains("\"ask\"") && local.contains("git push"),
            "{local}"
        );
        let deny = ai::customize::rules(claude.path(), &root)
            .into_iter()
            .find(|rule| rule.kind == RuleKind::Deny)
            .unwrap();
        view.update(cx, |view, cx| view.remove_permission_rule(&deny, cx));
        let project_settings = std::fs::read_to_string(root.join(".claude/settings.json")).unwrap();
        assert!(!project_settings.contains(".env") && project_settings.contains("cargo fmt"));

        // Reconnect goes in the chat, as if written there.
        view.update_in(cx, |view, window, cx| {
            view.mcp_action("reconnect", "github", window, cx)
        });
        wait_until(cx, "the reconnect", |cx| {
            view.read_with(cx, |view, _| {
                view.agent_panel.thread.entries.iter().any(|entry| {
                    matches!(entry, ai::thread::Entry::Agent(text) if text == "Done: reconnect github.")
                })
            })
        });

        // A CLAUDE.md not there yet starts with the project's name.
        let memory = root.join("CLAUDE.md");
        view.update_in(cx, |view, window, cx| {
            view.open_memory_file(memory.clone(), window, cx)
        });
        let started = std::fs::read_to_string(&memory).unwrap();
        assert!(started.starts_with("# "), "{started}");
        assert_eq!(ai::customize::hooks(claude.path(), &root).len(), 1);
    }
}
