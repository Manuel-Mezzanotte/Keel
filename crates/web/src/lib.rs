//! Pages of the web inside Keel's window, as Sail shows them: the WebKit of
//! macOS (`WKWebView`), laid over the window where Keel leaves room for it.
//! GPUI cannot draw a web page itself, so the page is a view of AppKit on
//! top of GPUI's: Keel tells it where to stand, when to hide, and asks it
//! for a picture of itself.

#[cfg(target_os = "macos")]
mod mac;

#[cfg(target_os = "macos")]
pub use mac::{Listener, WebView};

/// Keel's script in the page, before the page's own: the console and the
/// errors, and "Pick an element".
pub const PAGE_SCRIPT: &str = include_str!("page.js");

/// The name the script posts to.
pub const HANDLER: &str = "keel";

/// How loud a line of the console is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Log,
    Info,
    Warning,
    Error,
    Debug,
}

/// What the page tells Keel.
#[derive(Clone, Debug, PartialEq)]
pub enum PageEvent {
    /// A line of its console, or an error it did not catch, with where
    /// it came from.
    Console {
        level: Level,
        text: String,
        source: Option<String>,
    },
    /// An element picked: the selector that finds it, its HTML, the CSS it
    /// really has, where it stands in the page (`x, y, width, height`, in
    /// points), and whether Shift was down, for more of them.
    Pick {
        selector: String,
        html: String,
        css: String,
        rect: [f64; 4],
        more: bool,
    },
    /// Picking started in the page itself, with ⌘⇧S.
    PickStart,
    /// Picking ended, by Esc or a pick without Shift.
    PickEnd,
}

impl PageEvent {
    /// The event of a message the script posted; none for one it does not
    /// know.
    pub fn parse(message: &str) -> Option<Self> {
        let value: serde_json::Value = serde_json::from_str(message).ok()?;
        let text = |key: &str| value[key].as_str().unwrap_or_default().to_owned();
        match value["kind"].as_str()? {
            "console" => Some(PageEvent::Console {
                level: match value["level"].as_str()? {
                    "error" => Level::Error,
                    "warn" => Level::Warning,
                    "info" => Level::Info,
                    "debug" => Level::Debug,
                    _ => Level::Log,
                },
                text: text("text"),
                source: value["source"]
                    .as_str()
                    .filter(|source| !source.is_empty())
                    .map(str::to_owned),
            }),
            "pick" => {
                let rect = value["rect"].as_array()?;
                let number = |index: usize| rect.get(index).and_then(serde_json::Value::as_f64);
                Some(PageEvent::Pick {
                    selector: text("selector"),
                    html: text("html"),
                    css: text("css"),
                    rect: [number(0)?, number(1)?, number(2)?, number(3)?],
                    more: value["more"].as_bool().unwrap_or(false),
                })
            }
            "pick-start" => Some(PageEvent::PickStart),
            "pick-end" => Some(PageEvent::PickEnd),
            _ => None,
        }
    }
}

/// An address as typed, made one WebKit opens: `localhost:3000` and
/// `127.0.0.1:5173/x` are local pages, served over `http`; other names
/// without a scheme go over `https`.
pub fn address(typed: &str) -> String {
    let typed = typed.trim();
    if typed.contains("://") || typed.starts_with("about:") || typed.starts_with("file:") {
        return typed.to_owned();
    }
    let host = typed.split(['/', ':']).next().unwrap_or_default();
    let local = host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".test")
        || host.chars().all(|c| c.is_ascii_digit() || c == '.');
    if local {
        format!("http://{typed}")
    } else {
        format!("https://{typed}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_addresses_become_pages() {
        assert_eq!(address("localhost:3000"), "http://localhost:3000");
        assert_eq!(
            address(" 127.0.0.1:5173/prenotazioni "),
            "http://127.0.0.1:5173/prenotazioni"
        );
        assert_eq!(address("app.localhost:8080"), "http://app.localhost:8080");
        assert_eq!(address("keel.mezzalab.eu"), "https://keel.mezzalab.eu");
        assert_eq!(
            address("http://localhost:3000/a"),
            "http://localhost:3000/a"
        );
        assert_eq!(address("about:blank"), "about:blank");
    }

    #[test]
    fn the_page_messages_are_read() {
        assert_eq!(
            PageEvent::parse(r#"{"kind":"console","level":"warn","text":"low stock"}"#),
            Some(PageEvent::Console {
                level: Level::Warning,
                text: "low stock".into(),
                source: None,
            })
        );
        assert_eq!(
            PageEvent::parse(
                r#"{"kind":"console","level":"error","text":"x is undefined","source":"http://localhost:3000/app.js:12:5"}"#
            ),
            Some(PageEvent::Console {
                level: Level::Error,
                text: "x is undefined".into(),
                source: Some("http://localhost:3000/app.js:12:5".into()),
            })
        );
        assert_eq!(
            PageEvent::parse(
                r##"{"kind":"pick","selector":"#go","html":"<button id=\"go\">Go</button>","css":"color: red;","rect":[10,20,80.5,32],"more":true}"##
            ),
            Some(PageEvent::Pick {
                selector: "#go".into(),
                html: r#"<button id="go">Go</button>"#.into(),
                css: "color: red;".into(),
                rect: [10., 20., 80.5, 32.],
                more: true,
            })
        );
        assert_eq!(
            PageEvent::parse(r#"{"kind":"pick-end"}"#),
            Some(PageEvent::PickEnd)
        );
        assert_eq!(
            PageEvent::parse(r#"{"kind":"pick-start"}"#),
            Some(PageEvent::PickStart)
        );
        assert_eq!(PageEvent::parse(r#"{"kind":"other"}"#), None);
        assert_eq!(PageEvent::parse("not json"), None);
        // The script is there, posting to the handler of that name.
        assert!(PAGE_SCRIPT.contains("messageHandlers.keel"));
    }
}
