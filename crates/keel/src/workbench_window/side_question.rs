//! A side question (⌘; or `/btw`), as Claude Code's own: Claude reads the
//! chat and answers, and neither the question nor the answer goes into it.
//! The adapter does not offer Claude Code's side questions, so Keel asks
//! in a copy of the chat (`session/fork`), deleted once it answered, as
//! `/usage` runs in a session of its own: the copy reads, never writes,
//! and its permissions are refused. The answer shows in a card over the
//! message box of its chat.

use std::future::Future;
use std::pin::Pin;

use gpui::{AnyElement, ClipboardItem, StatefulInteractiveElement as _};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{Icon, Sizable as _};
use gpui_kit_assets::IconName;

use super::shell::Colors;
use super::*;

actions!(keel, [AskSideQuestion]);

/// The command of the message box.
pub(super) const COMMAND: &str = "btw";

/// A question on the side of a chat, and what Claude answers.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct SideQuestion {
    pub(super) question: String,
    /// The copy of the chat it is asked in, once open.
    pub(super) session: Option<String>,
    pub(super) answer: String,
    pub(super) done: bool,
    pub(super) error: Option<String>,
}

/// The question of a message `/btw …`, if it is one.
pub(super) fn side_question_of(text: &str) -> Option<&str> {
    let rest = text.trim_start().strip_prefix('/')?.strip_prefix(COMMAND)?;
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| rest.trim())
}

type Opening = Pin<Box<dyn Future<Output = anyhow::Result<Value>>>>;

impl Workbench {
    /// ⌘;: the message box ready for a side question.
    pub(super) fn start_side_question(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.layout.agent = true;
        self.agent_panel.view = super::agent_panel::AgentView::Agent;
        self.ensure_agent(window, cx);
        let typed = self.agent_panel.input.read(cx).value().to_string();
        let rest = side_question_of(&typed).unwrap_or(typed.trim()).to_owned();
        self.fill_agent_input(format!("/{COMMAND} {rest}"), window, cx);
    }

    /// Asks `question` on the side of the chat in view: in a copy of it,
    /// or in a session of its own for a chat with nothing said yet.
    pub(super) fn ask_side_question(
        &mut self,
        question: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(agent) = self.agent_panel.agent.clone() else {
            return;
        };
        self.close_side_question(cx);
        let folder = self.agent_chat_folder();
        let opening: Opening = match self.agent_panel.session.clone() {
            Some(session) if !self.agent_panel.thread.entries.is_empty() => {
                Box::pin(agent.fork_session(&session, &folder, None))
            }
            _ => Box::pin(agent.new_session(&folder)),
        };
        self.agent_panel.side = Some(SideQuestion {
            question: question.clone(),
            ..SideQuestion::default()
        });
        let chat = self.agent_panel.opened;
        let asked = format!(
            "{question}\n\n{}",
            self.words(
                "(Domanda a lato: rispondi in breve, solo a parole, senza usare strumenti e senza cambiare niente.)",
                "(A side question: answer briefly, in words only, without tools and without changing anything.)",
            )
        );
        cx.spawn_in(window, async move |this, cx| {
            let answered = async {
                let session = opening.await?;
                let id = session["sessionId"]
                    .as_str()
                    .ok_or_else(|| anyhow::anyhow!("no session"))?
                    .to_owned();
                // Still asked, once the copy is open: it is the chat's.
                let asked_still = this.update(cx, |this, cx| {
                    let found = this.with_chat_where(
                        |open| open.opened == chat,
                        |this| match this.agent_panel.side.as_mut() {
                            Some(side) if side.session.is_none() => {
                                side.session = Some(id.clone());
                                true
                            }
                            _ => false,
                        },
                    );
                    cx.notify();
                    found.unwrap_or(false)
                })?;
                let turn = if asked_still {
                    agent
                        .prompt(&id, vec![ai::acp::text_block(&asked)])
                        .await
                        .map(|_| ())
                } else {
                    Ok(())
                };
                // The copy goes, with every file Claude Code kept of it.
                let _ = agent.delete_session(&id).await;
                turn.map(|()| id)
            }
            .await;
            this.update(cx, |this, cx| {
                let copy = answered.as_ref().ok().cloned();
                // A list read meanwhile may name the copy.
                if let Some(copy) = &copy {
                    this.agent_panel.chats.retain(|listed| listed.id != *copy);
                }
                let _ = this.with_chat_where(
                    |open| open.opened == chat,
                    |this| {
                        if let Some(side) = this.agent_panel.side.as_mut()
                            && (copy.is_none() || side.session == copy)
                        {
                            side.done = true;
                            if let Err(error) = &answered {
                                side.error = Some(format!("{error:#}"));
                            }
                        }
                    },
                );
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Takes the card of the chat in view away; a question still asked is
    /// stopped, and its copy of the chat deleted.
    pub(super) fn close_side_question(&mut self, cx: &mut Context<Self>) {
        let Some(side) = self.agent_panel.side.take() else {
            return;
        };
        if let (Some(session), Some(agent), false) =
            (side.session, self.agent_panel.agent.clone(), side.done)
        {
            let _ = agent.cancel(&session);
        }
        cx.notify();
    }

    /// Which open chat asks in the copy `session`, by when it opened.
    fn side_question_chat(&self, session: &str) -> Option<u64> {
        let panel = &self.agent_panel;
        std::iter::once(&panel.chat)
            .chain(panel.others.iter())
            .find(|open| {
                open.side.as_ref().and_then(|side| side.session.as_deref()) == Some(session)
            })
            .map(|open| open.opened)
    }

    /// An update of a copy a side question is asked in goes to its card.
    /// Whether it was one.
    pub(super) fn side_question_update(&mut self, params: &Value) -> bool {
        let Some(chat) = params["sessionId"]
            .as_str()
            .and_then(|session| self.side_question_chat(session))
        else {
            return false;
        };
        if params["update"]["sessionUpdate"] == "agent_message_chunk" {
            let text = params["update"]["content"]["text"]
                .as_str()
                .unwrap_or_default()
                .to_owned();
            let _ = self.with_chat_where(
                |open| open.opened == chat,
                |this| {
                    if let Some(side) = this.agent_panel.side.as_mut() {
                        side.answer.push_str(&text);
                    }
                },
            );
        }
        true
    }

    /// A request of a copy a side question is asked in: it reads, never
    /// writes, and its permissions are refused. Whether it was one.
    pub(super) fn side_question_request(
        &mut self,
        id: &Value,
        method: &str,
        params: &Value,
    ) -> bool {
        let asked_in_copy = params["sessionId"]
            .as_str()
            .is_some_and(|session| self.side_question_chat(session).is_some());
        if !asked_in_copy || method == "fs/read_text_file" {
            return false;
        }
        if let Some(agent) = self.agent_panel.agent.clone() {
            let answer = match method {
                "session/request_permission" => {
                    Ok(json!({ "outcome": { "outcome": "cancelled" } }))
                }
                _ => Err((-32603, "a side question changes nothing".to_owned())),
            };
            let _ = agent.respond(id.clone(), answer);
        }
        true
    }

    /// The card over the message box: the question, then the answer as it
    /// comes, with Copy and ✕.
    pub(super) fn render_side_question(
        &self,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let side = self.agent_panel.side.as_ref()?;
        let waiting = !side.done && side.answer.trim().is_empty();
        let answer = if let Some(error) = &side.error {
            error.clone()
        } else if waiting {
            self.words("Claude legge la chat…", "Claude is reading the chat…")
                .to_owned()
        } else {
            side.answer.trim().to_owned()
        };
        let copied = side.answer.trim().to_owned();
        Some(
            div()
                .id("agent-side-question")
                .debug_selector(|| "agent-side-question".to_owned())
                .flex_none()
                .mx_3()
                .mb_1()
                .px_2()
                .py_1p5()
                .rounded(px(8.))
                .border_1()
                .border_color(colors.accent.opacity(0.45))
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_1()
                        .text_xs()
                        .child(
                            Icon::new(IconName::MessageSquare)
                                .xsmall()
                                .text_color(colors.accent),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_color(colors.muted)
                                .child(format!(
                                    "{} · {}",
                                    self.words("Domanda a lato", "Side question"),
                                    side.question
                                )),
                        )
                        .when(side.done && !copied.is_empty(), |header| {
                            header.child(
                                Button::new("agent-side-copy")
                                    .ghost()
                                    .xsmall()
                                    .icon(Icon::new(IconName::Copy))
                                    .tooltip(self.words("Copia la risposta", "Copy the answer"))
                                    .on_click(move |_, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(
                                            copied.clone(),
                                        ))
                                    }),
                            )
                        })
                        .child(
                            Button::new("agent-side-close")
                                .ghost()
                                .xsmall()
                                .icon(Icon::new(IconName::X))
                                .tooltip(self.words(
                                    "Chiudi: la chat resta com'era",
                                    "Close: the chat stays as it was",
                                ))
                                .on_click(
                                    cx.listener(|this, _, _, cx| this.close_side_question(cx)),
                                ),
                        ),
                )
                .child(
                    div()
                        .id("agent-side-answer")
                        .max_h(px(220.))
                        .overflow_y_scroll()
                        .text_size(px(12.5))
                        .text_color(if waiting || side.error.is_some() {
                            colors.muted
                        } else {
                            colors.text
                        })
                        .child(answer),
                )
                .into_any_element(),
        )
    }

    pub(super) fn side_question_actions(
        &self,
        root: gpui::Div,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        root.on_action(
            cx.listener(|this, _: &AskSideQuestion, window, cx| {
                this.start_side_question(window, cx)
            }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_side_question_is_known_by_its_command() {
        assert_eq!(side_question_of("/btw why 95?"), Some("why 95?"));
        assert_eq!(side_question_of("  /btw   why?  "), Some("why?"));
        assert_eq!(side_question_of("/btw"), Some(""));
        assert_eq!(side_question_of("/btwx"), None);
        assert_eq!(side_question_of("btw why"), None);
        assert_eq!(side_question_of("/review"), None);
    }
}
