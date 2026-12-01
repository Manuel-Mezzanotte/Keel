//! Searching the chats in their text, not only their titles, as Cursor's
//! ⌘K does: what you wrote and what Claude answered, without the tools.
//! A chat's file is large (a long one is hundreds of megabytes, mostly the
//! tools' output) and its words are not: they are taken out once, kept in
//! Keel's data folder until the chat goes on, and searched there, away
//! from the interface, a moment after the typing stops.

use std::collections::HashMap;
use std::time::Duration;

use super::*;

/// How long the search waits for the typing to stop.
const PAUSE: Duration = Duration::from_millis(200);
/// Shorter words would find everything.
const SHORTEST: usize = 2;

/// What the text of the chats gave for the words in the field.
#[derive(Default)]
pub(super) struct ChatSearch {
    /// The words searched, in small letters.
    pub(super) query: String,
    /// By chat, a piece of its text around the words.
    pub(super) found: HashMap<String, String>,
    /// The text is being searched: nothing found yet is not nothing.
    pub(super) searching: bool,
    task: Option<Task<()>>,
}

/// The chats to search: by project's folder, the ids of its chats.
type Listed = Vec<(PathBuf, Vec<String>)>;

/// Searches the words of the chats of `listed` for `query`, their words
/// kept in `cache`.
pub(super) fn search(
    claude: &Path,
    listed: &Listed,
    query: &str,
    cache: Option<&Path>,
) -> HashMap<String, String> {
    let mut found = HashMap::new();
    for (folder, ids) in listed {
        for id in ids {
            let file = ai::history::chat_file(claude, folder, id);
            let text = ai::history::cached_chat_text(&file, cache);
            if let Some(piece) = ai::history::found_in(&text, query) {
                found.insert(id.clone(), piece);
            }
        }
    }
    found
}

impl Workbench {
    /// The words in the field of the chats changed: their text is searched
    /// again, a moment after the typing stops.
    pub(super) fn chat_filter_changed(&mut self, cx: &mut Context<Self>) {
        let query = self
            .agent_panel
            .chat_filter
            .read(cx)
            .value()
            .trim()
            .to_lowercase();
        let state = &mut self.agent_panel.chat_search;
        if query == state.query {
            return;
        }
        state.query = query.clone();
        state.found.clear();
        state.task = None;
        state.searching = false;
        if query.chars().count() < SHORTEST || self.agent_panel.fake {
            return;
        }
        let Some(claude) = ai::history::claude_dir() else {
            return;
        };
        let mut listed: Listed = vec![(
            self.agent_folder(),
            self.agent_panel
                .chats
                .iter()
                .map(|chat| chat.id.clone())
                .collect(),
        )];
        listed.extend(self.agent_panel.other_chats.iter().map(|(folder, chats)| {
            (
                folder.clone(),
                chats.iter().map(|chat| chat.id.clone()).collect(),
            )
        }));
        let cache = self.data_dir.as_ref().map(|data| data.join("chat-text"));
        self.agent_panel.chat_search.searching = true;
        self.agent_panel.chat_search.task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            let words = query.clone();
            let found = cx
                .background_spawn(async move { search(&claude, &listed, &words, cache.as_deref()) })
                .await;
            this.update(cx, |this, cx| {
                let state = &mut this.agent_panel.chat_search;
                if state.query == query {
                    state.found = found;
                    state.searching = false;
                    cx.notify();
                }
            })
            .ok();
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chats_are_searched_in_their_words() {
        let claude = tempfile::tempdir().unwrap();
        let project = Path::new("/Users/me/Desktop/booking");
        let folder = ai::history::project_folder(claude.path(), project);
        std::fs::create_dir_all(&folder).unwrap();
        let chat = |id: &str, said: &str| {
            std::fs::write(
                folder.join(format!("{id}.jsonl")),
                format!(
                    "{{\"type\":\"user\",\"message\":{{\"role\":\"user\",\"content\":\"{said}\"}}}}\n"
                ),
            )
            .unwrap();
        };
        chat("one", "Correggi il prezzo di alta stagione");
        chat("two", "Scrivi i test del login");
        let listed: Listed = vec![(project.to_path_buf(), vec!["one".into(), "two".into()])];
        let cache = claude.path().join("cache");
        let found = search(claude.path(), &listed, "alta stagione", Some(&cache));
        assert_eq!(found.len(), 1);
        assert_eq!(found["one"], "Correggi il prezzo di alta stagione");
        // The words of both are kept for the next search.
        assert!(cache.join("one.txt").is_file() && cache.join("two.txt").is_file());
        assert_eq!(
            search(claude.path(), &listed, "login", Some(&cache))
                .keys()
                .collect::<Vec<_>>(),
            ["two"]
        );
    }
}
