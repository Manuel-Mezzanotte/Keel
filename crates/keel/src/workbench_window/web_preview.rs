//! A web page in a tab, beside the code: the page of the project that runs
//! (`localhost:3000` of `pnpm dev`), opened from Ports or the palette. It is
//! macOS's WebKit laid over the window, as Sail shows its pages (crate
//! `web`): Keel draws the bar above it and leaves the room below, where the
//! page stands while its tab is in view. A picture of it goes to Claude.

use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use gpui::{AnyElement, StatefulInteractiveElement as _, canvas};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::{ActiveTheme as _, Disableable as _, Icon, Selectable as _, Sizable as _};
use gpui_kit_assets::IconName;

use super::shell::Colors;
use super::*;

actions!(keel, [OpenWebPreview]);

/// How often an open page is asked for its address and title.
const WATCH: Duration = Duration::from_millis(400);

/// How wide the page is drawn: the whole tab, or a phone's or a tablet's
/// width, to see how a page fits on them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum PageWidth {
    #[default]
    Full,
    Tablet,
    Phone,
}

impl PageWidth {
    fn points(self) -> Option<f32> {
        match self {
            PageWidth::Full => None,
            PageWidth::Tablet => Some(820.),
            PageWidth::Phone => Some(390.),
        }
    }
}

/// What the bar shows of the page, read from WebKit now and then.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct PageState {
    pub(super) url: String,
    pub(super) title: Option<String>,
    pub(super) loading: bool,
    pub(super) back: bool,
    pub(super) forward: bool,
}

/// The most lines a page's console keeps: its last.
const CONSOLE_LINES: usize = 500;

/// An element picked in a page, for Claude.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PickedElement {
    pub(super) selector: String,
    pub(super) html: String,
    pub(super) css: String,
    /// Where it stands in the page, `x, y, width, height`, in points.
    pub(super) rect: [f64; 4],
}

/// A line of a page's console, or an error it did not catch.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ConsoleLine {
    pub(super) level: web::Level,
    pub(super) text: String,
    pub(super) source: Option<String>,
}

/// An open page: WebKit's view (none in the tests, which have no window of
/// macOS), its address field and what it shows.
pub(super) struct WebPage {
    pub(super) view: Option<Rc<web::WebView>>,
    pub(super) address: Entity<InputState>,
    pub(super) state: PageState,
    pub(super) width: PageWidth,
    /// What its console said since it opened, the last lines.
    pub(super) console: Vec<ConsoleLine>,
    /// The console is open under the page.
    pub(super) console_open: bool,
    /// "Pick an element" is on.
    pub(super) picking: bool,
    /// A menu of its bar is open, where the page stands: the page gives
    /// way, as it does to a dialog.
    pub(super) covered: bool,
    /// Where the page stood when last drawn, for the snapshots' clicks.
    #[cfg(feature = "snapshots")]
    pub(super) room: Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    _events: Subscription,
}

/// The `NSView` of the window, where the pages go.
fn host_view(window: &Window) -> Option<std::ptr::NonNull<std::ffi::c_void>> {
    use raw_window_handle::RawWindowHandle;
    let handle = raw_window_handle::HasWindowHandle::window_handle(window).ok()?;
    match handle.as_raw() {
        RawWindowHandle::AppKit(appkit) => Some(appkit.ns_view),
        _ => None,
    }
}

impl Workbench {
    /// Opens `url` in a tab of its own, in the active group.
    pub(super) fn open_web_page(&mut self, url: &str, window: &mut Window, cx: &mut Context<Self>) {
        let url = web::address(url);
        self.next_web_page += 1;
        let uri = format!(
            "{}{}",
            settings_view::PageKind::Web.uri(),
            self.next_web_page
        );
        let address = cx.new(|cx| {
            let mut input = InputState::new(window, cx).placeholder("localhost:3000");
            input.set_value(url.clone(), window, cx);
            input
        });
        let page_uri = uri.clone();
        let events = cx.subscribe_in(
            &address,
            window,
            move |this, input, event: &InputEvent, _, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    let typed = input.read(cx).value().to_string();
                    this.open_typed_address(&page_uri, &typed, cx);
                }
            },
        );
        let listener = self.web_listener(&uri, window, cx);
        let view = host_view(window)
            .and_then(|host| web::WebView::new(host, listener))
            .map(Rc::new);
        if let Some(view) = &view {
            view.load(&url);
        }
        self.web_pages.insert(
            uri.clone(),
            WebPage {
                view,
                address,
                state: PageState {
                    url,
                    ..PageState::default()
                },
                width: PageWidth::Full,
                console: Vec::new(),
                console_open: false,
                picking: false,
                covered: false,
                #[cfg(feature = "snapshots")]
                room: Rc::default(),
                _events: events,
            },
        );
        self.add_document(
            uri.clone(),
            Backing::Page(settings_view::PageKind::Web),
            "plaintext".to_owned(),
            String::new(),
        );
        let column = self.active.min(self.panes.len().saturating_sub(1));
        self.open_in_pane(&uri, column, true, window, cx);
        self.watch_web_pages(cx);
        cx.notify();
    }

    /// Where a page tells what it says: the window's channel, which brings
    /// each event here with the uri of its tab.
    fn web_listener(
        &mut self,
        uri: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> web::Listener {
        let sender = match &self.web_events {
            Some(sender) => sender.clone(),
            None => {
                let (sender, mut receiver) =
                    futures::channel::mpsc::unbounded::<(String, web::PageEvent)>();
                cx.spawn_in(window, async move |this, cx| {
                    use futures::StreamExt as _;
                    while let Some((uri, event)) = receiver.next().await {
                        let gone = this
                            .update_in(cx, |this, window, cx| {
                                this.web_page_event(&uri, event, window, cx)
                            })
                            .is_err();
                        if gone {
                            break;
                        }
                    }
                })
                .detach();
                self.web_events = Some(sender.clone());
                sender
            }
        };
        let uri = uri.to_owned();
        Rc::new(move |event| {
            let _ = sender.unbounded_send((uri.clone(), event));
        })
    }

    /// What a page told.
    pub(super) fn web_page_event(
        &mut self,
        uri: &str,
        event: web::PageEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(page) = self.web_pages.get_mut(uri) else {
            return;
        };
        match event {
            web::PageEvent::Console {
                level,
                text,
                source,
            } => {
                page.console.push(ConsoleLine {
                    level,
                    text,
                    source,
                });
                let over = page.console.len().saturating_sub(CONSOLE_LINES);
                page.console.drain(..over);
            }
            web::PageEvent::PickStart => page.picking = true,
            web::PageEvent::PickEnd => page.picking = false,
            web::PageEvent::Pick {
                selector,
                html,
                css,
                rect,
                more,
            } => {
                if !more {
                    page.picking = false;
                }
                let picked = PickedElement {
                    selector,
                    html,
                    css,
                    rect,
                };
                self.element_to_claude(uri, picked, window, cx);
            }
        }
        cx.notify();
    }

    /// "Pick an element" on or off, from the bar.
    pub(super) fn toggle_page_pick(&mut self, uri: &str, cx: &mut Context<Self>) {
        let Some(page) = self.web_pages.get_mut(uri) else {
            return;
        };
        page.picking = !page.picking;
        if let Some(view) = &page.view {
            view.pick(page.picking);
            if page.picking {
                view.focus();
            }
        }
        cx.notify();
    }

    /// ⌘⇧S on a page: picking starts, if it was not on. (On a file it
    /// is Save As: a page is no file.)
    pub(super) fn start_page_pick(&mut self, uri: &str, cx: &mut Context<Self>) {
        if self.web_pages.get(uri).is_some_and(|page| !page.picking) {
            self.toggle_page_pick(uri, cx);
        }
    }

    /// A picked element goes to Claude: its selector, HTML and CSS in the
    /// message box, after what is written there, and a picture of it alone
    /// with the message.
    pub(super) fn element_to_claude(
        &mut self,
        uri: &str,
        picked: PickedElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(page) = self.web_pages.get(uri) else {
            return;
        };
        let mut text = self
            .words(
                "Questo elemento della pagina `{url}`: `{selector}`",
                "This element of the page `{url}`: `{selector}`",
            )
            .replace("{url}", &page.state.url)
            .replace("{selector}", &picked.selector);
        text.push_str(&format!("\n\n```html\n{}\n```", picked.html.trim()));
        if !picked.css.trim().is_empty() {
            text.push_str(&format!("\n\n```css\n{}\n```", picked.css.trim()));
        }
        let view = page.view.clone();
        self.add_to_agent_message(&text, window, cx);
        // Its picture, as a pasted screenshot is.
        let (Some(view), Some(folder)) = (
            view,
            self.data_dir
                .as_ref()
                .map(|data| data.join("pasted-images")),
        ) else {
            return;
        };
        let (sender, picture) = futures::channel::oneshot::channel();
        view.snapshot_rect(picked.rect, move |png| {
            let _ = sender.send(png);
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Some(png)) = picture.await else {
                return;
            };
            this.update_in(cx, |this, window, cx| {
                if std::fs::create_dir_all(&folder).is_err() {
                    return;
                }
                let path = super::clipboard_history::free_image_name(&folder, "png");
                if std::fs::write(&path, png).is_ok() {
                    this.add_paths_to_agent(vec![path], window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Adds `text` to the message box of Claude, after what is written
    /// there, and brings the box forward.
    pub(super) fn add_to_agent_message(
        &mut self,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.agent_in_tab() {
            self.layout.agent = true;
        }
        self.agent_panel.view = super::agent_panel::AgentView::Agent;
        self.ensure_agent(window, cx);
        let typed = self
            .agent_panel
            .input
            .read(cx)
            .value()
            .trim_end()
            .to_owned();
        let joined = if typed.is_empty() {
            text.to_owned()
        } else {
            format!("{typed}\n\n{text}")
        };
        self.fill_agent_input(joined, window, cx);
    }

    /// "Show to Claude" on a line of the console: the error, where it came
    /// from and the page, in the next message.
    pub(super) fn show_console_line_to_claude(
        &mut self,
        uri: &str,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(page) = self.web_pages.get(uri) else {
            return;
        };
        let Some(line) = page.console.get(index).cloned() else {
            return;
        };
        let mut text = self
            .words(
                "Questo errore nella console della pagina `{url}`:",
                "This error in the console of the page `{url}`:",
            )
            .replace("{url}", &page.state.url);
        text.push_str(&format!("\n\n```\n{}\n```", line.text.trim()));
        if let Some(source) = &line.source {
            text.push_str(&format!("\n\n{source}"));
        }
        self.add_to_agent_message(&text, window, cx);
    }

    /// The console under the page: its header with the errors and the
    /// warnings counted, and when open its last lines, an error a click
    /// away from Claude.
    fn render_page_console(
        &self,
        uri: &str,
        page: &WebPage,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme();
        let (red, orange) = (theme.danger, theme.warning);
        let errors = page
            .console
            .iter()
            .filter(|line| line.level == web::Level::Error)
            .count();
        let warnings = page
            .console
            .iter()
            .filter(|line| line.level == web::Level::Warning)
            .count();
        let toggle_uri = uri.to_owned();
        let clear_uri = uri.to_owned();
        let open = page.console_open;
        let header = div()
            .id(gpui::SharedString::from(format!(
                "web-console-header-{uri}"
            )))
            .debug_selector(|| "web-console".to_owned())
            .flex_none()
            .h(px(28.))
            .px_2()
            .flex()
            .items_center()
            .gap_2()
            .border_t_1()
            .border_color(colors.border)
            .text_xs()
            .cursor_pointer()
            .hover(|row| row.bg(colors.hover))
            .on_click(cx.listener(move |this, _, _, cx| {
                if let Some(page) = this.web_pages.get_mut(&toggle_uri) {
                    page.console_open = !page.console_open;
                }
                cx.notify();
            }))
            .child(
                Icon::new(if open {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                })
                .xsmall()
                .text_color(colors.faint),
            )
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.muted)
                    .child("Console"),
            )
            .when(errors > 0, |header| {
                header.child(div().text_color(red).child(format!(
                    "{errors} {}",
                    if errors == 1 {
                        self.words("errore", "error")
                    } else {
                        self.words("errori", "errors")
                    }
                )))
            })
            .when(warnings > 0, |header| {
                header.child(div().text_color(orange).child(format!(
                    "{warnings} {}",
                    if warnings == 1 {
                        self.words("avviso", "warning")
                    } else {
                        self.words("avvisi", "warnings")
                    }
                )))
            })
            .child(div().flex_1())
            .when(!page.console.is_empty(), |header| {
                header.child(
                    Button::new(gpui::SharedString::from(format!("web-console-clear-{uri}")))
                        .ghost()
                        .xsmall()
                        .icon(Icon::new(IconName::Eraser))
                        .tooltip(self.words("Svuota la console", "Clear the Console"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            if let Some(page) = this.web_pages.get_mut(&clear_uri) {
                                page.console.clear();
                            }
                            cx.notify();
                        })),
                )
            });
        let mut lines = div()
            .id(gpui::SharedString::from(format!("web-console-lines-{uri}")))
            .flex_none()
            .max_h(px(180.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .font_family(cx.theme().mono_font_family.clone())
            .text_xs();
        if page.console.is_empty() {
            lines = lines.child(
                div()
                    .px_3()
                    .py_1()
                    .text_color(colors.faint)
                    .child(self.words(
                        "La console della pagina è vuota.",
                        "The page's console is empty.",
                    )),
            );
        }
        for (index, line) in page.console.iter().enumerate() {
            let (color, background) = match line.level {
                web::Level::Error => (red, Some(red.opacity(0.08))),
                web::Level::Warning => (orange, Some(orange.opacity(0.08))),
                web::Level::Debug => (colors.faint, None),
                _ => (colors.text, None),
            };
            let first = line.text.lines().next().unwrap_or_default().to_owned();
            let whole = match &line.source {
                Some(source) => format!("{}\n{source}", line.text),
                None => line.text.clone(),
            };
            let shown_uri = uri.to_owned();
            lines = lines.child(
                div()
                    .id(("web-console-line", index))
                    .debug_selector(move || format!("web-console-line-{index}"))
                    .min_h(px(22.))
                    .px_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .border_b_1()
                    .border_color(colors.border.opacity(0.5))
                    .when_some(background, |row, background| row.bg(background))
                    .tooltip(move |window, cx| {
                        gpui_component::tooltip::Tooltip::new(whole.clone()).build(window, cx)
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(color)
                            .child(first),
                    )
                    .children(line.source.as_ref().map(|source| {
                        div()
                            .flex_none()
                            .max_w(px(220.))
                            .truncate()
                            .text_color(colors.faint)
                            .child(source.rsplit('/').next().unwrap_or(source).to_owned())
                    }))
                    .when(line.level == web::Level::Error, |row| {
                        row.child(
                            Button::new(("web-console-claude", index))
                                .ghost()
                                .xsmall()
                                .label(self.words("Mostra a Claude", "Show to Claude"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.show_console_line_to_claude(&shown_uri, index, window, cx)
                                })),
                        )
                    }),
            );
        }
        div()
            .flex_none()
            .flex()
            .flex_col()
            .child(header)
            .when(open, |console| console.child(lines))
            .into_any_element()
    }

    /// Opens `url` in the page `uri`, and shows it in its bar.
    pub(super) fn show_web_address(
        &mut self,
        uri: &str,
        url: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(page) = self.web_pages.get(uri) else {
            return;
        };
        let shown = web::address(url);
        page.address
            .update(cx, |input, cx| input.set_value(shown, window, cx));
        self.open_typed_address(uri, url, cx);
    }

    /// The address typed in the bar, opened.
    fn open_typed_address(&mut self, uri: &str, typed: &str, cx: &mut Context<Self>) {
        let Some(page) = self.web_pages.get_mut(uri) else {
            return;
        };
        let url = web::address(typed);
        if let Some(view) = &page.view {
            view.load(&url);
            view.focus();
        }
        page.state.url = url;
        cx.notify();
    }

    /// Reads the open pages' address and title while any is open, and draws
    /// the bar again when they change.
    fn watch_web_pages(&mut self, cx: &mut Context<Self>) {
        if self.web_watch.is_some() {
            return;
        }
        self.web_watch = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(WATCH).await;
                let going = this
                    .update(cx, |this, cx| {
                        let mut changed = false;
                        for page in this.web_pages.values_mut() {
                            let Some(view) = &page.view else { continue };
                            let state = PageState {
                                url: view.url().unwrap_or_else(|| page.state.url.clone()),
                                title: view.title(),
                                loading: view.is_loading(),
                                back: view.can_go_back(),
                                forward: view.can_go_forward(),
                            };
                            if state != page.state {
                                page.state = state;
                                changed = true;
                            }
                        }
                        if changed {
                            cx.notify();
                        }
                        !this.web_pages.is_empty()
                    })
                    .unwrap_or(false);
                if !going {
                    break;
                }
            }
            this.update(cx, |this, _| this.web_watch = None).ok();
        }));
    }

    /// Every page hidden: before each frame, so only those whose tab is drawn
    /// show again, where it stands now.
    pub(super) fn hide_web_pages(&self) {
        for page in self.web_pages.values() {
            if let Some(view) = &page.view {
                view.set_visible(false);
            }
        }
    }

    /// A page closed with its tab: WebKit's view goes with it.
    pub(super) fn forget_web_page(&mut self, uri: &str) {
        self.web_pages.remove(uri);
    }

    /// The tab's name: the page's title, or its address.
    pub(super) fn web_page_title(&self, uri: &str) -> String {
        self.web_pages
            .get(uri)
            .map(|page| {
                page.state.title.clone().unwrap_or_else(|| {
                    page.state
                        .url
                        .split("://")
                        .nth(1)
                        .unwrap_or(&page.state.url)
                        .trim_end_matches('/')
                        .to_owned()
                })
            })
            .unwrap_or_default()
    }

    /// Ports or the palette: the page of a port of the project, the only one
    /// open, or one to choose; `localhost:3000` when none is open.
    pub(super) fn open_web_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ports: Vec<u16> = self.ports.iter().map(|port| port.port).collect();
        match ports.as_slice() {
            [] => self.open_web_page("localhost:3000", window, cx),
            [port] => self.open_web_page(&format!("localhost:{port}"), window, cx),
            _ => {
                let items = ports
                    .iter()
                    .map(|port| crate::quick_pick::PickItem::new(format!("localhost:{port}")))
                    .collect();
                let chosen = crate::quick_pick::show(
                    Some(self.strings().web_choose_port.to_owned()),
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
                        if let Some(port) = ports.get(index) {
                            this.open_web_page(&format!("localhost:{port}"), window, cx);
                        }
                    })
                    .ok();
                })
                .detach();
            }
        }
    }

    /// "Show to Claude": a picture of the page goes with the next message,
    /// as a pasted screenshot does.
    pub(super) fn show_web_page_to_claude(
        &mut self,
        uri: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(view) = self.web_pages.get(uri).and_then(|page| page.view.clone()) else {
            return;
        };
        let Some(folder) = self
            .data_dir
            .as_ref()
            .map(|data| data.join("pasted-images"))
        else {
            return;
        };
        let (sender, picture) = futures::channel::oneshot::channel();
        view.snapshot(1280., move |png| {
            let _ = sender.send(png);
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Some(png)) = picture.await else {
                return;
            };
            this.update_in(cx, |this, window, cx| {
                if std::fs::create_dir_all(&folder).is_err() {
                    return;
                }
                let path = super::clipboard_history::free_image_name(&folder, "png");
                if std::fs::write(&path, png).is_ok() {
                    this.add_paths_to_agent(vec![path], window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn render_web_page(
        &self,
        uri: &str,
        colors: Colors,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(page) = self.web_pages.get(uri) else {
            return div().into_any_element();
        };
        let strings = self.strings();
        let state = &page.state;
        let button = |id: &'static str, icon: IconName, tooltip: &'static str| {
            Button::new(gpui::SharedString::from(format!("{id}-{uri}")))
                .ghost()
                .small()
                .icon(Icon::new(icon))
                .tooltip(tooltip)
        };
        let servers = self.render_dev_server_menu(uri, cx);
        let width_button =
            |id: &'static str, icon: IconName, tooltip: &'static str, width: PageWidth| {
                let page_uri = uri.to_owned();
                button(id, icon, tooltip)
                    .selected(page.width == width)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(page) = this.web_pages.get_mut(&page_uri) {
                            page.width = width;
                        }
                        cx.notify();
                    }))
            };
        let act = |action: fn(&web::WebView)| {
            let view = page.view.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, _: &mut App| {
                if let Some(view) = &view {
                    action(view);
                }
            }
        };
        let url = state.url.clone();
        let shown_uri = uri.to_owned();
        let bar = div()
            .flex_none()
            .h(px(40.))
            .px_2()
            .flex()
            .items_center()
            .gap_1()
            .border_b_1()
            .border_color(colors.border)
            .child(
                button("web-back", IconName::ArrowLeft, strings.web_back)
                    .disabled(!state.back)
                    .on_click(act(web::WebView::go_back)),
            )
            .child(
                button("web-forward", IconName::ArrowRight, strings.web_forward)
                    .disabled(!state.forward)
                    .on_click(act(web::WebView::go_forward)),
            )
            .child(if state.loading {
                button("web-stop", IconName::X, strings.web_stop).on_click(act(web::WebView::stop))
            } else {
                button("web-reload", IconName::RefreshCw, strings.web_reload)
                    .on_click(act(web::WebView::reload))
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&page.address).small()),
            )
            .child(servers)
            .child(width_button(
                "web-full",
                IconName::Monitor,
                strings.web_width_full,
                PageWidth::Full,
            ))
            .child(width_button(
                "web-tablet",
                IconName::Tablet,
                strings.web_width_tablet,
                PageWidth::Tablet,
            ))
            .child(width_button(
                "web-phone",
                IconName::Smartphone,
                strings.web_width_phone,
                PageWidth::Phone,
            ))
            .child(div().w(px(1.)).h(px(16.)).mx_0p5().bg(colors.border))
            .child({
                let pick_uri = uri.to_owned();
                button(
                    "web-pick",
                    IconName::SquareDashedMousePointer,
                    self.words(
                        "Scegli un elemento per Claude (⌘⇧S); con Maiusc, più di uno",
                        "Pick an element for Claude (⌘⇧S); with Shift, more than one",
                    ),
                )
                .selected(page.picking)
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_page_pick(&pick_uri, cx)))
            })
            .child(
                button("web-claude", IconName::Camera, strings.web_show_claude).on_click(
                    cx.listener(move |this, _, window, cx| {
                        this.show_web_page_to_claude(&shown_uri, window, cx)
                    }),
                ),
            )
            .child(
                button("web-inspect", IconName::Inspector, strings.web_inspect)
                    .on_click(act(web::WebView::show_inspector)),
            )
            .child(
                button(
                    "web-browser",
                    IconName::ExternalLink,
                    strings.open_in_browser,
                )
                .on_click(move |_, _, cx| cx.open_url(&url)),
            );
        // The room the page stands in. While a dialog of Keel's or a menu of
        // the bar is open the page stays hidden: it would be drawn over it.
        let view = page.view.clone();
        let width = page.width.points();
        let covered = page.covered;
        #[cfg(feature = "snapshots")]
        let stood = page.room.clone();
        let room = canvas(
            move |bounds, window, cx| {
                #[cfg(feature = "snapshots")]
                stood.set(Some(bounds));
                let Some(view) = &view else { return };
                if covered || window.has_active_dialog(cx) {
                    view.set_visible(false);
                    return;
                }
                let full = bounds.size.width.as_f32();
                let shown = width.map_or(full, |width| width.min(full));
                let x = bounds.origin.x.as_f32() + (full - shown) / 2.;
                view.set_frame(
                    x as f64,
                    bounds.origin.y.as_f32() as f64,
                    shown as f64,
                    bounds.size.height.as_f32() as f64,
                );
                view.set_visible(true);
            },
            |_, _, _, _| {},
        )
        .size_full();
        let _ = window;
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(bar)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    // Around a phone's or a tablet's width.
                    .bg(colors.hover.opacity(0.5))
                    .debug_selector(|| "web-page-room".to_owned())
                    .child(room),
            )
            .child(self.render_page_console(uri, page, colors, cx))
            .into_any_element()
    }

    pub(super) fn web_preview_actions(&self, root: gpui::Div, cx: &mut Context<Self>) -> gpui::Div {
        root.on_action(
            cx.listener(|this, _: &OpenWebPreview, window, cx| this.open_web_preview(window, cx)),
        )
    }
}

/// The pages open in a window, by the uri of their tab.
pub(super) type WebPages = HashMap<String, WebPage>;

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::super::tests::test_settings;
    use super::*;

    #[gpui::test]
    fn a_page_opens_in_a_tab_and_goes_with_it(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            init(cx);
        });
        let (view, cx) = cx
            .add_window_view(|window, cx| Workbench::new(None, test_settings(), None, window, cx));
        // No port open: the usual one of `pnpm dev`.
        view.update_in(cx, |view, window, cx| view.open_web_preview(window, cx));
        let uri = view.read_with(cx, |view, _| {
            let (uri, page) = view.web_pages.iter().next().unwrap();
            assert_eq!(page.state.url, "http://localhost:3000");
            assert!(view.panes.iter().any(|pane| &pane.uri == uri));
            let document = &view.documents[uri];
            assert_eq!(view.display_name(document), "localhost:3000");
            uri.clone()
        });
        cx.update(|window, cx| {
            let _ = window.draw(cx);
        });
        assert!(cx.debug_bounds("web-page-room").is_some());

        // An address typed in the bar is opened; a phone's width is kept.
        view.update(cx, |view, cx| {
            view.open_typed_address(&uri, "127.0.0.1:5173/prenotazioni", cx);
            view.web_pages.get_mut(&uri).unwrap().width = PageWidth::Phone;
            let page = &view.web_pages[&uri];
            assert_eq!(page.state.url, "http://127.0.0.1:5173/prenotazioni");
            assert_eq!(page.width.points(), Some(390.));
        });

        // Closing the tab lets the page go.
        view.update_in(cx, |view, window, cx| {
            view.close_document_tabs(&uri, window, cx);
            assert!(view.web_pages.is_empty());
            assert!(!view.documents.contains_key(&uri));
        });
    }
}

#[cfg(test)]
mod console_tests {
    use gpui::TestAppContext;

    use super::super::tests::test_settings;
    use super::*;

    /// The page's console: its lines kept, the last 500, drawn when open,
    /// and an error goes to Claude's message box with where it came from.
    #[gpui::test]
    fn the_page_console_keeps_its_lines_and_shows_an_error_to_claude(cx: &mut TestAppContext) {
        // The fake agent starts on a thread of its own.
        cx.executor().allow_parking();
        cx.update(|cx| {
            gpui_component::init(cx);
            init(cx);
        });
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut workbench = Workbench::new(None, test_settings(), None, window, cx);
            workbench.agent_panel.fake = true;
            workbench
        });
        view.update_in(cx, |view, window, cx| {
            view.open_web_page("localhost:5199", window, cx)
        });
        let uri = view.read_with(cx, |view, _| view.web_pages.keys().next().unwrap().clone());
        let line = |level: web::Level, text: &str, source: Option<&str>| web::PageEvent::Console {
            level,
            text: text.to_owned(),
            source: source.map(str::to_owned),
        };
        view.update_in(cx, |view, window, cx| {
            view.web_page_event(&uri, line(web::Level::Log, "ready", None), window, cx);
            view.web_page_event(
                &uri,
                line(web::Level::Warning, "slow image", None),
                window,
                cx,
            );
            view.web_page_event(
                &uri,
                line(
                    web::Level::Error,
                    "TypeError: price is undefined\n@http://localhost:5199/app.js:12:5",
                    Some("http://localhost:5199/app.js:12:5"),
                ),
                window,
                cx,
            );
            view.web_pages.get_mut(&uri).unwrap().console_open = true;
            cx.notify();
        });
        cx.update(|window, cx| {
            let _ = window.draw(cx);
        });
        assert!(cx.debug_bounds("web-console").is_some());
        assert!(cx.debug_bounds("web-console-line-2").is_some());

        // The error, in the message box, after what was written there.
        view.update_in(cx, |view, window, cx| {
            view.agent_panel
                .input
                .update(cx, |input, cx| input.set_value("Perché?", window, cx));
            view.show_console_line_to_claude(&uri, 2, window, cx);
        });
        let message = view.read_with(cx, |view, cx| {
            view.agent_panel.input.read(cx).value().to_string()
        });
        assert!(message.starts_with("Perché?\n\n"), "{message}");
        assert!(message.contains("`http://localhost:5199`"), "{message}");
        assert!(
            message.contains("TypeError: price is undefined"),
            "{message}"
        );
        assert!(
            message.ends_with("http://localhost:5199/app.js:12:5"),
            "{message}"
        );

        // Only its last lines are kept.
        view.update_in(cx, |view, window, cx| {
            for index in 0..CONSOLE_LINES + 20 {
                view.web_page_event(
                    &uri,
                    line(web::Level::Log, &format!("line {index}"), None),
                    window,
                    cx,
                );
            }
        });
        view.read_with(cx, |view, _| {
            let console = &view.web_pages[&uri].console;
            assert_eq!(console.len(), CONSOLE_LINES);
            assert_eq!(
                console.last().unwrap().text,
                format!("line {}", CONSOLE_LINES + 19)
            );
        });
    }

    /// Picking: started in the page or with ⌘⇧S on its tab, each element
    /// in the message box with its selector, HTML and CSS, more of them
    /// with Shift.
    #[gpui::test]
    fn picked_elements_go_to_claudes_message(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        cx.update(|cx| {
            gpui_component::init(cx);
            init(cx);
        });
        let (view, cx) = cx.add_window_view(|window, cx| {
            let mut workbench = Workbench::new(None, test_settings(), None, window, cx);
            workbench.agent_panel.fake = true;
            workbench
        });
        view.update_in(cx, |view, window, cx| {
            view.open_web_page("localhost:5199", window, cx)
        });
        let uri = view.read_with(cx, |view, _| view.web_pages.keys().next().unwrap().clone());
        // ⌘⇧S on the page's tab: not Save As, but picking.
        view.update_in(cx, |view, window, cx| view.save_active_as(window, cx));
        assert!(view.read_with(cx, |view, _| view.web_pages[&uri].picking));
        let pick = |selector: &str, more: bool| web::PageEvent::Pick {
            selector: selector.to_owned(),
            html: format!(
                "<button id=\"{}\">Go</button>",
                selector.trim_start_matches('#')
            ),
            css: "color: rgb(255, 0, 0);".to_owned(),
            rect: [10., 20., 80., 32.],
            more,
        };
        view.update_in(cx, |view, window, cx| {
            view.web_page_event(&uri, pick("#go", true), window, cx);
        });
        assert!(view.read_with(cx, |view, _| view.web_pages[&uri].picking));
        view.update_in(cx, |view, window, cx| {
            view.web_page_event(&uri, pick("#stop", false), window, cx);
        });
        let message = view.read_with(cx, |view, cx| {
            assert!(!view.web_pages[&uri].picking);
            view.agent_panel.input.read(cx).value().to_string()
        });
        assert!(
            message.contains("`http://localhost:5199`: `#go`"),
            "{message}"
        );
        assert!(
            message.contains("```html\n<button id=\"go\">Go</button>\n```"),
            "{message}"
        );
        assert!(
            message.contains("```css\ncolor: rgb(255, 0, 0);\n```"),
            "{message}"
        );
        assert!(message.contains("`#stop`"), "{message}");
        // Started in the page itself.
        view.update_in(cx, |view, window, cx| {
            view.web_page_event(&uri, web::PageEvent::PickStart, window, cx);
        });
        assert!(view.read_with(cx, |view, _| view.web_pages[&uri].picking));
        view.update_in(cx, |view, window, cx| {
            view.web_page_event(&uri, web::PageEvent::PickEnd, window, cx);
        });
        assert!(!view.read_with(cx, |view, _| view.web_pages[&uri].picking));
    }
}
