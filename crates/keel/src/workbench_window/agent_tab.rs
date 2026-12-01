//! The chat of Claude in a tab of the editor, beside the code, as the
//! extension's "Open in New Tab" and Xcode 27 have it. The chat in view
//! moves there and the panel on the right gives way: a chat shows in one
//! place at a time, and the panel, opened meanwhile, says where it is.

use gpui::AnyElement;
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{Icon, Sizable as _};
use gpui_kit_assets::IconName;

use super::settings_view::PageKind;
use super::shell::{Colors, empty_state};
use super::*;

actions!(keel, [OpenAgentInTab]);

impl Workbench {
    /// The chat is in its tab.
    pub(super) fn agent_in_tab(&self) -> bool {
        self.documents.contains_key(PageKind::AgentChat.uri())
    }

    /// The chat in a tab of the editor; the panel gives way.
    pub(super) fn open_agent_in_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.agent_panel.view = super::agent_panel::AgentView::Agent;
        self.agent_panel.show_chats = false;
        self.ensure_agent(window, cx);
        self.open_page(PageKind::AgentChat, window, cx);
        self.layout.agent = false;
        self.agent_panel
            .input
            .update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    /// The chat back in the panel: its tab closes.
    pub(super) fn agent_back_to_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let uri = PageKind::AgentChat.uri().to_owned();
        self.close_document_tabs(&uri, window, cx);
        self.documents.remove(&uri);
        self.layout.agent = true;
        self.agent_panel
            .input
            .update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    /// The tab: the chat's title and buttons, then the chat as the panel
    /// shows it.
    pub(super) fn render_agent_tab(
        &self,
        colors: Colors,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let header = div()
            .h(px(self.look.bar_height()))
            .flex_none()
            .px_3()
            .flex()
            .items_center()
            .gap_1()
            .border_b_1()
            .border_color(colors.border)
            .child(super::agent_view::claude_mark(14.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .ml_1()
                    .truncate()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.text)
                    .child(self.agent_title()),
            )
            .child(self.render_agent_header_buttons(cx))
            .child(
                Button::new("agent-back-to-panel")
                    .ghost()
                    .small()
                    .icon(Icon::new(IconName::PanelRight))
                    .tooltip(self.words("Riporta nel pannello", "Back to the Panel"))
                    .on_click(
                        cx.listener(|this, _, window, cx| this.agent_back_to_panel(window, cx)),
                    ),
            );
        div()
            .id("agent-tab")
            .debug_selector(|| "agent-tab".to_owned())
            .size_full()
            .flex()
            .flex_col()
            .bg(colors.panel)
            .child(header)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    // A readable line, in a wide group.
                    .max_w(px(900.))
                    .w_full()
                    .mx_auto()
                    .child(self.render_agent_conversation(colors, window, cx)),
            )
            .into_any_element()
    }

    /// The panel while the chat is in its tab: where it is, and the way
    /// back.
    pub(super) fn render_agent_elsewhere(
        &self,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .debug_selector(|| "agent-elsewhere".to_owned())
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .px_4()
            .child(empty_state(
                IconName::MessageSquare,
                self.words("La chat è in una scheda", "The chat is in a tab"),
                self.words(
                    "Accanto al codice, nell'editor.",
                    "Beside the code, in the editor.",
                ),
                colors,
            ))
            .child(
                Button::new("agent-bring-back")
                    .outline()
                    .small()
                    .label(self.words("Riporta qui", "Bring It Back Here"))
                    .on_click(
                        cx.listener(|this, _, window, cx| this.agent_back_to_panel(window, cx)),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn agent_tab_actions(&self, root: gpui::Div, cx: &mut Context<Self>) -> gpui::Div {
        root.on_action(
            cx.listener(|this, _: &OpenAgentInTab, window, cx| this.open_agent_in_tab(window, cx)),
        )
    }
}
