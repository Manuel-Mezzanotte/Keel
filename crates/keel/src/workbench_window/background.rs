//! What runs in the background of a chat, in one card over the message
//! box, each with its stop:
//!
//! - Claude's subagents, in sessions of their own: Keel takes them so
//!   (`subagents` in `initialize`), the adapter announces each on its chat
//!   with `subagent_update` and its state (working, waiting for you, idle),
//!   and `session/cancel` on its session stops it. Its own updates give
//!   the step it is at;
//! - the commands Claude sent to the background: their call ends at once,
//!   and the adapter keeps their terminal open until the command ends.
//!   Nothing stops them but Claude, so their stop asks Claude to.
//!
//! The adapter gives clients that are not JetBrains' AIR no lifecycle of
//! Claude Code's scheduled tasks: they stay rows of the chat.

use gpui::AnyElement;
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{ActiveTheme as _, Icon, Sizable as _};
use gpui_kit_assets::IconName;

use ai::thread::{Entry, Thread, ToolStatus};

use super::shell::Colors;
use super::*;

/// Where a subagent is, as the adapter says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SubagentState {
    Running,
    /// It asks a permission.
    Waiting,
    /// It ended, with the reason when known (`end_turn`, `cancelled`…).
    Idle(Option<String>),
    /// The adapter can no longer see it.
    Unknown,
}

/// A subagent of a chat.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Subagent {
    pub(super) session: String,
    pub(super) title: String,
    pub(super) description: String,
    pub(super) state: SubagentState,
    pub(super) can_stop: bool,
    /// Its own session's updates, for the step it is at.
    pub(super) thread: Thread,
}

impl Subagent {
    fn working(&self) -> bool {
        matches!(self.state, SubagentState::Running | SubagentState::Waiting)
    }

    /// The step it is at: its last tool, or its last words.
    pub(super) fn step(&self) -> Option<String> {
        self.thread
            .entries
            .iter()
            .rev()
            .find_map(|entry| match entry {
                Entry::Tool(tool) => Some(tool.title.clone()),
                Entry::Agent(text) => text
                    .lines()
                    .rev()
                    .find(|line| !line.trim().is_empty())
                    .map(|line| line.trim().to_owned()),
                _ => None,
            })
    }
}

impl Workbench {
    /// A `subagent_update` on the chat in view: a subagent announced, its
    /// labels, its state.
    pub(super) fn subagent_update(&mut self, update: &Value) {
        let Some(session) = update["sessionId"].as_str() else {
            return;
        };
        let subagents = &mut self.agent_panel.subagents;
        let index = match subagents.iter().position(|known| known.session == session) {
            Some(index) => index,
            None => {
                subagents.push(Subagent {
                    session: session.to_owned(),
                    title: String::new(),
                    description: String::new(),
                    state: SubagentState::Running,
                    can_stop: false,
                    thread: Thread::default(),
                });
                subagents.len() - 1
            }
        };
        let subagent = &mut subagents[index];
        if let Some(title) = update["title"].as_str() {
            subagent.title = title.to_owned();
        }
        if let Some(description) = update["description"].as_str() {
            subagent.description = description.to_owned();
        }
        // `capabilities: null` takes them away.
        if update.get("capabilities").is_some() {
            subagent.can_stop = update["capabilities"]["cancel"].is_object();
        }
        if let Some(state) = update["state"]["state"].as_str() {
            subagent.state = match state {
                "running" => SubagentState::Running,
                "requires_action" => SubagentState::Waiting,
                "idle" => {
                    SubagentState::Idle(update["state"]["stopReason"].as_str().map(str::to_owned))
                }
                _ => SubagentState::Unknown,
            };
        }
    }

    /// The chat whose subagent works in `session`, by when it opened.
    pub(super) fn chat_of_subagent(&self, session: &str) -> Option<u64> {
        let panel = &self.agent_panel;
        std::iter::once(&panel.chat)
            .chain(panel.others.iter())
            .find(|open| open.subagents.iter().any(|known| known.session == session))
            .map(|open| open.opened)
    }

    /// An update of a subagent's own session: the step it is at. Whether
    /// it was one.
    pub(super) fn subagent_session_update(&mut self, params: &Value) -> bool {
        let Some(session) = params["sessionId"].as_str() else {
            return false;
        };
        let Some(chat) = self.chat_of_subagent(session) else {
            return false;
        };
        let update = &params["update"];
        let _ = self.with_chat_where(
            |open| open.opened == chat,
            |this| {
                if let Some(subagent) = this
                    .agent_panel
                    .subagents
                    .iter_mut()
                    .find(|known| known.session == session)
                {
                    subagent.thread.apply(update);
                }
            },
        );
        true
    }

    /// A tool call of the chat in view changed: a command whose call ended
    /// with its terminal open went to the background; one whose terminal
    /// closed ended.
    pub(super) fn track_background_command(&mut self, update: &Value) {
        let Some(id) = update["toolCallId"].as_str() else {
            return;
        };
        let Some(tool) = self.agent_panel.thread.tool(id) else {
            return;
        };
        let open = tool.terminal_open();
        let detached = open && tool.status == ToolStatus::Completed && tool.kind == "execute";
        // A chat read again replays its calls: what they ran is over.
        let replaying = self.agent_panel.replaying;
        let commands = &mut self.agent_panel.background_commands;
        if !open {
            commands.retain(|known| known != id);
        } else if detached && !replaying && !commands.iter().any(|known| known == id) {
            commands.push(id.to_owned());
        }
    }

    /// Stops a subagent of the chat in view.
    pub(super) fn stop_subagent(&mut self, session: &str, cx: &mut Context<Self>) {
        if let Some(agent) = self.agent_panel.agent.clone() {
            let _ = agent.cancel(session);
        }
        cx.notify();
    }

    /// A command in the background stops only by Claude: Claude is asked.
    pub(super) fn stop_background_command(
        &mut self,
        tool: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(title) = self
            .agent_panel
            .thread
            .tool(tool)
            .map(|tool| tool.title.clone())
        else {
            return;
        };
        let message = self
            .words(
                "Ferma il comando che hai mandato in sottofondo: `{command}`.",
                "Stop the command you sent to the background: `{command}`.",
            )
            .replace("{command}", title.lines().next().unwrap_or_default());
        let typed = self.agent_panel.input.read(cx).value().to_string();
        self.agent_panel
            .input
            .update(cx, |input, cx| input.set_value(message, window, cx));
        self.send_to_agent(window, cx);
        if !typed.trim().is_empty() {
            self.agent_panel
                .input
                .update(cx, |input, cx| input.set_value(typed, window, cx));
        }
    }

    /// The card: each subagent at work and each command in the background,
    /// with the step it is at and its stop. None when nothing runs there.
    pub(super) fn render_background(
        &self,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let panel = &self.agent_panel;
        let agents: Vec<&Subagent> = panel
            .subagents
            .iter()
            .filter(|subagent| subagent.working())
            .collect();
        let commands: Vec<(String, String, String)> = panel
            .background_commands
            .iter()
            .filter_map(|id| {
                let tool = panel.thread.tool(id)?;
                let last = tool
                    .content
                    .iter()
                    .find_map(|content| match content {
                        ai::thread::ToolContent::Terminal { output, .. } => output
                            .lines()
                            .rev()
                            .find(|line| !line.trim().is_empty())
                            .map(|line| line.trim().to_owned()),
                        _ => None,
                    })
                    .unwrap_or_default();
                Some((
                    id.clone(),
                    tool.title.lines().next().unwrap_or_default().to_owned(),
                    last,
                ))
            })
            .collect();
        if agents.is_empty() && commands.is_empty() {
            return None;
        }
        let warning = cx.theme().warning;
        let row = |id: gpui::ElementId,
                   mark: AnyElement,
                   name: String,
                   step: String,
                   stop: Option<Button>| {
            div()
                .id(id)
                .flex()
                .items_center()
                .gap(px(6.))
                .px_1()
                .min_h(px(24.))
                .text_xs()
                .child(
                    div()
                        .flex_none()
                        .w(px(12.))
                        .flex()
                        .justify_center()
                        .child(mark),
                )
                .child(
                    div()
                        .flex_none()
                        .max_w(px(160.))
                        .truncate()
                        .text_color(colors.text)
                        .child(name),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(colors.muted)
                        .child(step),
                )
                .children(stop)
                .into_any_element()
        };
        let mut rows: Vec<AnyElement> = Vec::new();
        for (index, subagent) in agents.iter().enumerate() {
            let mark = match subagent.state {
                SubagentState::Waiting => div()
                    .size(px(7.))
                    .rounded_full()
                    .bg(warning)
                    .into_any_element(),
                _ => super::agent_view::spinner(colors.accent, self.look.motion),
            };
            let name = [&subagent.title, &subagent.description]
                .into_iter()
                .find(|label| !label.trim().is_empty())
                .cloned()
                .unwrap_or_else(|| self.words("Subagente", "Subagent").to_owned());
            let step = match subagent.state {
                SubagentState::Waiting => self.words("aspetta te", "waits for you").to_owned(),
                _ => subagent.step().unwrap_or_default(),
            };
            let session = subagent.session.clone();
            let stop = subagent.can_stop.then(|| {
                Button::new(("background-agent-stop", index))
                    .ghost()
                    .xsmall()
                    .icon(Icon::new(IconName::Square))
                    .tooltip(self.words("Ferma il subagente", "Stop the subagent"))
                    .on_click(cx.listener(move |this, _, _, cx| this.stop_subagent(&session, cx)))
            });
            rows.push(row(
                ("background-agent", index).into(),
                mark,
                name,
                step,
                stop,
            ));
        }
        for (index, (id, title, last)) in commands.into_iter().enumerate() {
            let stop = Button::new(("background-command-stop", index))
                .ghost()
                .xsmall()
                .icon(Icon::new(IconName::Square))
                .tooltip(self.words("Chiedi a Claude di fermarlo", "Ask Claude to stop it"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.stop_background_command(&id, window, cx)
                }));
            rows.push(row(
                ("background-command", index).into(),
                Icon::new(IconName::SquareTerminal)
                    .xsmall()
                    .text_color(colors.faint)
                    .into_any_element(),
                title,
                last,
                Some(stop),
            ));
        }
        let count = rows.len();
        Some(
            div()
                .id("agent-background")
                .debug_selector(|| "agent-background".to_owned())
                .flex_none()
                .mx_3()
                .mb_1()
                .px_2()
                .py_1p5()
                .rounded(px(8.))
                .border_1()
                .border_color(colors.border)
                .flex()
                .flex_col()
                .gap_0p5()
                .child(div().text_xs().text_color(colors.muted).child(format!(
                    "{} · {count}",
                    self.words("In sottofondo", "In the background")
                )))
                .children(rows)
                .into_any_element(),
        )
    }
}
