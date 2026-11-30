//! Claude Code's own chats in a project, read from where Claude Code keeps
//! them: one file per conversation in `~/.claude/projects/<folder>/`, the
//! folder named after the project's path. Only each chat's title and time
//! are read, from the ends of its file, so the list shows at once, before
//! the agent starts; once it runs, its `session/list` says the same.
//!
//! The files are Claude Code's, not a published format: anything not
//! understood is skipped, and a chat without a title it can read is
//! called by its first message.

use std::fs::File;
use std::io::{BufRead as _, Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde_json::Value;

/// One conversation: its id (the agent's session), what it is called, and
/// when it last changed, in seconds since 1970.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chat {
    pub id: String,
    pub title: String,
    pub updated: i64,
    /// A chat of the Claude app's Code tab: Keel lists it, opens it and
    /// goes on with it, but only the app deletes it.
    pub app: bool,
}

/// How much of the end of a file is read for its title, and of the start
/// for its first message: a chat's file can be tens of megabytes.
const TAIL: u64 = 160 * 1024;
const HEAD: u64 = 96 * 1024;
/// The longest title shown.
const TITLE_CHARS: usize = 90;

/// Where Claude Code keeps its data: `CLAUDE_CONFIG_DIR`, or `~/.claude`.
pub fn claude_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("CLAUDE_CONFIG_DIR").filter(|dir| !dir.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".claude"))
}

/// The folder of a project's chats: its path with every character that is
/// not a letter or a digit turned into `-`, as Claude Code names it.
pub fn project_folder(claude: &Path, cwd: &Path) -> PathBuf {
    let name: String = cwd
        .to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    claude.join("projects").join(name)
}

/// The project's chats, the latest first, at most `most`.
pub fn chats(claude: &Path, cwd: &Path, most: usize) -> Vec<Chat> {
    let Ok(entries) = std::fs::read_dir(project_folder(claude, cwd)) else {
        return Vec::new();
    };
    let mut files: Vec<(i64, PathBuf)> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "jsonl") && path.is_file())
        .filter_map(|path| {
            let modified = path.metadata().ok()?.modified().ok()?;
            let seconds = modified.duration_since(UNIX_EPOCH).ok()?.as_secs() as i64;
            Some((seconds, path))
        })
        .collect();
    files.sort_by_key(|(updated, _)| std::cmp::Reverse(*updated));
    files
        .into_iter()
        .filter_map(|(updated, path)| {
            let id = path.file_stem()?.to_string_lossy().into_owned();
            let title = title_of(&path)?;
            Some(Chat {
                id,
                title,
                updated,
                app: false,
            })
        })
        .take(most)
        .collect()
}

/// The file of a chat of the project in `cwd`.
pub fn chat_file(claude: &Path, cwd: &Path, id: &str) -> PathBuf {
    project_folder(claude, cwd).join(format!("{id}.jsonl"))
}

/// The words of a chat, to search it: what you wrote and what Claude
/// answered, a message a line, without the tools, the reasoning and
/// Claude Code's own lines, which make most of a long chat's file.
pub fn chat_text(path: &Path) -> String {
    let Ok(file) = File::open(path) else {
        return String::new();
    };
    let mut text = String::new();
    for line in std::io::BufReader::new(file).lines().map_while(Result::ok) {
        // Only the messages, and not the tools' answers, are worth reading.
        if !(line.contains("\"user\"") || line.contains("\"assistant\""))
            || line.contains("\"tool_result\"") && !line.contains("\"type\":\"text\"")
        {
            continue;
        }
        let Ok(entry) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let kind = entry["type"].as_str().unwrap_or_default();
        if !matches!(kind, "user" | "assistant") || entry["isMeta"] == true {
            continue;
        }
        let content = &entry["message"]["content"];
        let mut said: Vec<&str> = Vec::new();
        match content {
            Value::String(written) if kind == "user" => said.push(written),
            Value::Array(blocks) => said.extend(
                blocks
                    .iter()
                    .filter(|block| block["type"] == "text")
                    .filter_map(|block| block["text"].as_str()),
            ),
            _ => {}
        }
        for piece in said {
            let piece = piece.trim();
            // Claude Code's own messages, as a command's output.
            if piece.is_empty() || piece.starts_with('<') {
                continue;
            }
            text.push_str(&piece.replace('\n', " "));
            text.push('\n');
        }
    }
    text
}

/// The words of a chat, kept in `cache` (a folder) until its file changes:
/// read again only for a chat that went on.
pub fn cached_chat_text(path: &Path, cache: Option<&Path>) -> String {
    let stamp = path
        .metadata()
        .ok()
        .and_then(|meta| {
            let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
            Some(format!("{} {}", modified.as_nanos(), meta.len()))
        })
        .unwrap_or_default();
    let kept = cache
        .and_then(|cache| Some(cache.join(format!("{}.txt", path.file_stem()?.to_string_lossy()))));
    if let Some(kept) = &kept
        && let Ok(saved) = std::fs::read_to_string(kept)
        && let Some((first, text)) = saved.split_once('\n')
        && first == stamp
    {
        return text.to_owned();
    }
    let text = chat_text(path);
    if let Some(kept) = kept {
        if let Some(folder) = kept.parent() {
            let _ = std::fs::create_dir_all(folder);
        }
        let _ = std::fs::write(&kept, format!("{stamp}\n{text}"));
    }
    text
}

/// A piece of `text` around the first place it holds `query` (in small
/// letters), on one line, cut with … where it goes on.
pub fn found_in(text: &str, query: &str) -> Option<String> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return None;
    }
    let lower = text.to_lowercase();
    let at = lower.find(&query)?;
    // Small letters can be longer than their capitals: places are read on
    // the small text, with its own characters.
    let start = lower[..at]
        .char_indices()
        .rev()
        .nth(40)
        .map_or(0, |(index, _)| index);
    let end = lower[at..]
        .char_indices()
        .nth(query.chars().count() + 70)
        .map_or(lower.len(), |(index, _)| at + index);
    let line_start = lower[..at].rfind('\n').map_or(0, |index| index + 1);
    let line_end = lower[at..]
        .find('\n')
        .map_or(lower.len(), |index| at + index);
    let (start, end) = (start.max(line_start), end.min(line_end));
    let mut piece = lower[start..end].trim().to_owned();
    // The words as written, when the small letters kept the same places.
    if lower.len() == text.len() && text.is_char_boundary(start) && text.is_char_boundary(end) {
        piece = text[start..end].trim().to_owned();
    }
    let before = if start > line_start { "…" } else { "" };
    let after = if end < line_end { "…" } else { "" };
    Some(format!("{before}{piece}{after}"))
}

/// Where the Claude app keeps the chats of its Code tab: one small file per
/// chat (`local_<id>.json`), two folders down, with its title, its folder
/// and the Claude Code session it runs on. They are the app's files: Keel
/// only reads them.
pub fn app_sessions_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("KEEL_CLAUDE_APP_DIR").filter(|dir| !dir.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    std::env::var_os("HOME").map(|home| {
        PathBuf::from(home).join("Library/Application Support/Claude/claude-code-sessions")
    })
}

/// A chat of the Claude app in a project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppChat {
    /// The Claude Code session the chat goes on in now.
    pub session: String,
    /// The sessions it went on in before, when its context was summarized.
    pub earlier: Vec<String>,
    pub title: String,
    /// When it last changed, in seconds since 1970.
    pub updated: i64,
    /// The project folder it works in.
    pub cwd: PathBuf,
}

/// The account the Claude app is signed in with: its chats are in a folder
/// of the store named after it. Only that one value of the app's
/// `config.json` is looked for, in its text.
fn app_account(store: &Path) -> Option<String> {
    let config = std::fs::read_to_string(store.parent()?.join("config.json")).ok()?;
    let key = "\"lastKnownAccountUuid\"";
    let rest = &config[config.find(key)? + key.len()..];
    let rest = rest
        .trim_start()
        .strip_prefix(':')?
        .trim_start()
        .strip_prefix('"')?;
    let account = &rest[..rest.find('"')?];
    (!account.is_empty() && account.chars().all(|c| c.is_ascii_hexdigit() || c == '-'))
        .then(|| account.to_owned())
}

/// The Claude app's chats in `cwd` that are not archived, the latest first.
pub fn app_chats(store: &Path, cwd: &Path) -> Vec<AppChat> {
    let cwd = cwd.to_string_lossy();
    let cwd = cwd.trim_end_matches('/');
    app_chats_everywhere(store)
        .into_iter()
        .filter(|chat| chat.cwd.to_string_lossy().trim_end_matches('/') == cwd)
        .collect()
}

/// The Claude app's chats of every project of the account it is signed in
/// with, as its sidebar shows them: not archived, not in the app's own
/// scratch folders, the latest first.
pub fn app_chats_everywhere(store: &Path) -> Vec<AppChat> {
    let account = app_account(store);
    let mut found: Vec<AppChat> = Vec::new();
    let folders = |path: &Path| -> Vec<PathBuf> {
        std::fs::read_dir(path)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .collect()
    };
    let accounts = folders(store).into_iter().filter(|folder| {
        account
            .as_deref()
            .is_none_or(|account| folder.file_name().is_some_and(|name| name == account))
    });
    for account in accounts {
        for place in folders(&account) {
            let Ok(entries) = std::fs::read_dir(&place) else {
                continue;
            };
            for path in entries.flatten().map(|entry| entry.path()) {
                let named = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("local_") && name.ends_with(".json"));
                // A chat's file is a few kilobytes; anything big is not one.
                let small = path.metadata().is_ok_and(|meta| meta.len() < 1024 * 1024);
                if !named || !small {
                    continue;
                }
                let Some(chat) = std::fs::read(&path)
                    .ok()
                    .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
                else {
                    continue;
                };
                let Some(cwd) = chat["cwd"].as_str().filter(|cwd| !cwd.is_empty()) else {
                    continue;
                };
                // The app's own folders for chats without a project.
                if cwd.contains("/Claude/scratch-workspaces/")
                    || chat["isArchived"].as_bool() == Some(true)
                {
                    continue;
                }
                let Some(session) = chat["cliSessionId"].as_str().filter(|id| !id.is_empty())
                else {
                    continue;
                };
                let title = chat["title"]
                    .as_str()
                    .map(str::trim)
                    .filter(|title| !title.is_empty())
                    .unwrap_or(session);
                let updated = chat["lastActivityAt"]
                    .as_i64()
                    .or(chat["createdAt"].as_i64())
                    .unwrap_or(0)
                    / 1000;
                let earlier = chat["priorCliSessionIds"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|id| id.as_str().map(str::to_owned))
                    .collect();
                let chat = AppChat {
                    session: session.to_owned(),
                    earlier,
                    title: title.chars().take(TITLE_CHARS).collect(),
                    updated,
                    cwd: PathBuf::from(cwd.trim_end_matches('/')),
                };
                match found.iter_mut().find(|known| known.session == chat.session) {
                    Some(known) if known.updated >= chat.updated => {}
                    Some(known) => *known = chat,
                    None => found.push(chat),
                }
            }
        }
    }
    found.sort_by_key(|chat| std::cmp::Reverse(chat.updated));
    found
}

/// The Claude app's chats of other projects than `cwd`, by project, the
/// project used last first.
pub fn app_chats_elsewhere(all: &[AppChat], cwd: &Path) -> Vec<(PathBuf, Vec<AppChat>)> {
    let cwd = cwd.to_string_lossy();
    let cwd = cwd.trim_end_matches('/');
    let mut projects: Vec<(PathBuf, Vec<AppChat>)> = Vec::new();
    for chat in all {
        if chat.cwd.to_string_lossy() == cwd {
            continue;
        }
        match projects.iter_mut().find(|(folder, _)| *folder == chat.cwd) {
            Some((_, chats)) => chats.push(chat.clone()),
            None => projects.push((chat.cwd.clone(), vec![chat.clone()])),
        }
    }
    // `all` is the latest first, so is each project and their order.
    projects
}

/// Claude Code's chats with the Claude app's: an app chat takes the place
/// of the sessions it runs on, with the app's title, as the app lists it.
pub fn with_app_chats(chats: Vec<Chat>, app: &[AppChat], most: usize) -> Vec<Chat> {
    let mut merged: Vec<Chat> = chats
        .into_iter()
        .filter(|chat| {
            !app.iter()
                .any(|known| known.session == chat.id || known.earlier.contains(&chat.id))
        })
        .collect();
    merged.extend(app.iter().map(|chat| Chat {
        id: chat.session.clone(),
        title: chat.title.clone(),
        updated: chat.updated,
        app: true,
    }));
    merged.sort_by_key(|chat| std::cmp::Reverse(chat.updated));
    merged.truncate(most);
    merged
}

/// The lines of a piece of a file, the first one dropped when it may have
/// been cut.
fn lines(file: &Path, from_end: bool, size: u64) -> Vec<Value> {
    let Ok(mut file) = File::open(file) else {
        return Vec::new();
    };
    let length = file.metadata().map(|meta| meta.len()).unwrap_or(0);
    let start = if from_end {
        length.saturating_sub(size)
    } else {
        0
    };
    if file.seek(SeekFrom::Start(start)).is_err() {
        return Vec::new();
    }
    let mut bytes = Vec::new();
    if file.take(size).read_to_end(&mut bytes).is_err() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&bytes);
    let mut lines: Vec<&str> = text.lines().collect();
    // A piece from the middle starts inside a line, and one read from the
    // start may end inside one: both are left out.
    if start > 0 && !lines.is_empty() {
        lines.remove(0);
    }
    if !from_end && length > size {
        lines.pop();
    }
    lines
        .into_iter()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

/// A chat's title: the one given to it, Claude Code's summary, or its
/// first message. None for a file with no conversation in it.
fn title_of(file: &Path) -> Option<String> {
    let tail = lines(file, true, TAIL);
    let given = tail
        .iter()
        .rev()
        .find_map(|line| match line["type"].as_str() {
            Some("custom-title") => text_of(&line["customTitle"]),
            Some("summary") => text_of(&line["summary"]),
            _ => None,
        });
    if let Some(title) = given {
        return Some(title);
    }
    let first = lines(file, false, HEAD)
        .iter()
        .find_map(|line| (line["type"] == "user").then(|| user_text(line)).flatten());
    first.or_else(|| {
        tail.iter().rev().find_map(|line| {
            (line["type"] == "last-prompt")
                .then(|| text_of(&line["lastPrompt"]))
                .flatten()
        })
    })
}

/// What a person wrote in a `user` line, leaving out tool results, notes
/// Claude Code adds itself and commands in angle brackets.
fn user_text(line: &Value) -> Option<String> {
    if line["isMeta"] == true || line["isSidechain"] == true {
        return None;
    }
    let content = &line["message"]["content"];
    let text = match content {
        Value::String(text) => Some(text.clone()),
        Value::Array(blocks) => blocks
            .iter()
            .find(|block| block["type"] == "text")
            .and_then(|block| block["text"].as_str().map(str::to_owned)),
        _ => None,
    }?;
    if text.trim_start().starts_with('<') {
        return None;
    }
    text_of(&Value::String(text))
}

/// A title from a text: its first line that says something, cut short.
fn text_of(value: &Value) -> Option<String> {
    let line = value
        .as_str()?
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())?;
    let mut title: String = line.chars().take(TITLE_CHARS).collect();
    if line.chars().count() > TITLE_CHARS {
        title.push('…');
    }
    Some(title)
}

/// Seconds since 1970 of an ISO 8601 time such as `2026-11-18T20:41:58.123Z`,
/// as the agent's `updatedAt` gives it. Only UTC times are read.
pub fn iso_seconds(text: &str) -> Option<i64> {
    let (date, time) = text.split_once('T')?;
    let mut date = date.split('-').map(|part| part.parse::<i64>().ok());
    let (year, month, day) = (date.next()??, date.next()??, date.next()??);
    let time = time.trim_end_matches('Z');
    let time = time.split(['+', '.']).next()?;
    let mut time = time.split(':').map(|part| part.parse::<i64>().ok());
    let (hour, minute) = (time.next()??, time.next()??);
    let second = time.next().flatten().unwrap_or(0);
    // Days from 1970-01-01 to the date (Howard Hinnant's days_from_civil).
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let month_index = (month + 9) % 12;
    let of_year = (153 * month_index + 2) / 5 + day - 1;
    let of_era_day = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    let days = era * 146_097 + of_era_day - 719_468;
    Some(days * 86_400 + hour * 3600 + minute * 60 + second)
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime};

    use super::*;

    fn write(folder: &Path, id: &str, lines: &[&str], age: u64) {
        let path = folder.join(format!("{id}.jsonl"));
        std::fs::write(&path, lines.join("\n") + "\n").unwrap();
        let time = SystemTime::now() - Duration::from_secs(age);
        File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(time)
            .unwrap();
    }

    /// A chat's words: what was written and answered, not the tools, the
    /// reasoning or Claude Code's own lines; kept until the chat changes.
    #[test]
    fn a_chats_words_are_read_and_kept() {
        let folder = tempfile::tempdir().unwrap();
        let lines = [
            r#"{"type":"user","message":{"role":"user","content":"Correggi il prezzo\ndi alta stagione"}}"#,
            r#"{"type":"user","isMeta":true,"message":{"role":"user","content":"Caveat: meta"}}"#,
            r#"{"type":"user","message":{"role":"user","content":"<command-name>/usage</command-name>"}}"#,
            r#"{"type":"assistant","message":{"role":"assistant","content":[{"type":"thinking","thinking":"secret thoughts"},{"type":"text","text":"Ho cambiato 90 in 95."},{"type":"tool_use","name":"Edit","input":{"x":"tool words"}}]}}"#,
            r#"{"type":"user","message":{"role":"user","content":[{"type":"tool_result","content":"tool output words"}]}}"#,
            r#"{"type":"mode","mode":"plan"}"#,
            "not json",
        ];
        write(folder.path(), "chat-1", &lines, 0);
        let path = folder.path().join("chat-1.jsonl");
        let text = chat_text(&path);
        assert_eq!(
            text,
            "Correggi il prezzo di alta stagione\nHo cambiato 90 in 95.\n"
        );
        // Kept, and read again only when the chat changes.
        let cache = folder.path().join("cache");
        assert_eq!(cached_chat_text(&path, Some(&cache)), text);
        assert!(cache.join("chat-1.txt").is_file());
        // The kept words are read, not the chat (the stamp may hold a 95).
        let kept = std::fs::read_to_string(cache.join("chat-1.txt")).unwrap();
        let (stamp, words) = kept.split_once('\n').unwrap();
        std::fs::write(
            cache.join("chat-1.txt"),
            format!("{stamp}\n{}", words.replace("95", "99")),
        )
        .unwrap();
        assert!(cached_chat_text(&path, Some(&cache)).contains("99"));
        write(folder.path(), "chat-1", &lines[..1], 0);
        assert_eq!(
            cached_chat_text(&path, Some(&cache)),
            "Correggi il prezzo di alta stagione\n"
        );
    }

    /// How long the words of every chat of a folder take to read:
    /// `KEEL_CHATS=<folder> cargo test --release -p ai chat_text_speed -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn chat_text_speed() {
        let Some(folder) = std::env::var_os("KEEL_CHATS") else {
            return;
        };
        let started = std::time::Instant::now();
        let (mut files, mut bytes, mut words) = (0, 0u64, 0usize);
        for entry in std::fs::read_dir(folder).unwrap().flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "jsonl") {
                files += 1;
                bytes += path.metadata().unwrap().len();
                words += chat_text(&path).len();
            }
        }
        println!(
            "{files} chats, {} MB read, {} KB of words, in {:?}",
            bytes / 1_000_000,
            words / 1000,
            started.elapsed()
        );
    }

    #[test]
    fn a_piece_of_text_shows_where_it_was_found() {
        let text = "Prima riga\nCorreggi il PREZZO di alta stagione, quello di agosto\nUltima";
        assert_eq!(
            found_in(text, "prezzo").as_deref(),
            Some("Correggi il PREZZO di alta stagione, quello di agosto")
        );
        assert_eq!(found_in(text, "settembre"), None);
        assert_eq!(found_in(text, "  "), None);
        let long = format!("{} needle {}", "a".repeat(100), "b".repeat(200));
        let piece = found_in(&long, "NEEDLE").unwrap();
        assert!(piece.starts_with('…') && piece.ends_with('…'), "{piece}");
        assert!(piece.contains("needle"));
        // Letters of other alphabets keep their places.
        assert_eq!(
            found_in("Già fatto: ÀÉ", "fatto").as_deref(),
            Some("Già fatto: ÀÉ")
        );
    }

    #[test]
    fn the_folder_is_named_as_claude_code_names_it() {
        assert_eq!(
            project_folder(
                Path::new("/Users/me/.claude"),
                Path::new("/Users/me/Desktop/MiniPCProgram/Keel")
            ),
            Path::new("/Users/me/.claude/projects/-Users-me-Desktop-MiniPCProgram-Keel")
        );
        assert_eq!(
            project_folder(Path::new("/c"), Path::new("/Users/me/.config/my app")),
            Path::new("/c/projects/-Users-me--config-my-app")
        );
    }

    #[test]
    fn chats_have_their_titles_the_latest_first() {
        let claude = tempfile::tempdir().unwrap();
        let cwd = Path::new("/Users/me/Progetto");
        let folder = project_folder(claude.path(), cwd);
        std::fs::create_dir_all(folder.join("abc/subagents")).unwrap();
        // Named by Claude Code, even with earlier messages.
        write(
            &folder,
            "named",
            &[
                r#"{"type":"user","message":{"role":"user","content":"Sistema il menu"}}"#,
                r#"{"type":"custom-title","customTitle":"Menu di Keel","sessionId":"named"}"#,
            ],
            300,
        );
        // Called by its first real message: not Claude Code's own notes,
        // not a command, not a tool result.
        write(
            &folder,
            "first",
            &[
                r#"{"type":"user","isMeta":true,"message":{"content":"Caveat: ..."}}"#,
                r#"{"type":"user","message":{"content":"<command-name>/clear</command-name>"}}"#,
                r#"{"type":"user","message":{"content":[{"type":"tool_result","content":"ok"}]}}"#,
                r#"{"type":"user","message":{"content":[{"type":"text","text":"\n  Aggiungi i test\nper il grafico"}]}}"#,
                "not json",
            ],
            100,
        );
        // Nothing said: not a chat.
        write(&folder, "empty", &[r#"{"type":"queue-operation"}"#], 10);
        std::fs::write(folder.join("notes.txt"), "x").unwrap();

        let found = chats(claude.path(), cwd, 10);
        let titles: Vec<(&str, &str)> = found
            .iter()
            .map(|chat| (chat.id.as_str(), chat.title.as_str()))
            .collect();
        assert_eq!(
            titles,
            [("first", "Aggiungi i test"), ("named", "Menu di Keel")]
        );
        assert!(found[0].updated > found[1].updated);
        assert_eq!(chats(claude.path(), cwd, 1).len(), 1);
        // Another project has its own chats.
        assert!(chats(claude.path(), Path::new("/Users/me/Altro"), 10).is_empty());
    }

    #[test]
    fn a_long_file_is_read_only_at_its_ends() {
        let claude = tempfile::tempdir().unwrap();
        let cwd = Path::new("/p");
        let folder = project_folder(claude.path(), cwd);
        std::fs::create_dir_all(&folder).unwrap();
        let filler = format!(
            r#"{{"type":"assistant","message":{{"content":"{}"}}}}"#,
            "x".repeat(1000)
        );
        let mut lines = vec![r#"{"type":"user","message":{"content":"All'inizio"}}"#.to_owned()];
        lines.extend(std::iter::repeat_n(filler, 2000));
        lines.push(r#"{"type":"custom-title","customTitle":"Alla fine"}"#.to_owned());
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        write(&folder, "long", &lines, 0);
        assert_eq!(chats(claude.path(), cwd, 5)[0].title, "Alla fine");
    }

    #[test]
    fn iso_times_become_seconds() {
        assert_eq!(iso_seconds("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(iso_seconds("2026-11-18T20:41:58.123Z"), Some(1_795_034_518));
        assert_eq!(iso_seconds("2000-03-01T00:00:00Z"), Some(951_868_800));
        assert_eq!(iso_seconds("ieri"), None);
    }

    #[test]
    fn the_claude_apps_chats_take_the_place_of_their_sessions() {
        let base = tempfile::tempdir().unwrap();
        let store = base.path().join("claude-code-sessions");
        let place = store.join("abc-123").join("org");
        std::fs::create_dir_all(&place).unwrap();
        let chat = |name: &str, body: Value| {
            std::fs::write(place.join(name), body.to_string()).unwrap();
        };
        // Another account's chats are not the app's now.
        let other = store.join("def-456").join("org");
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(
            other.join("local_x.json"),
            serde_json::json!({ "cwd": "/work/keel",
            "cliSessionId": "s4", "title": "Other account", "lastActivityAt": 9_500_000 })
            .to_string(),
        )
        .unwrap();
        std::fs::write(
            base.path().join("config.json"),
            r#"{"oauth:tokenCache":"secret","lastKnownAccountUuid": "abc-123"}"#,
        )
        .unwrap();
        // The app's scratch folders are left out.
        chat(
            "local_s.json",
            serde_json::json!({ "cwd": "/u/Library/Application Support/Claude/scratch-workspaces/a/b/c",
            "cliSessionId": "s6", "title": "Scratch", "lastActivityAt": 9_900_000 }),
        );
        chat(
            "local_a.json",
            serde_json::json!({ "cwd": "/work/keel", "cliSessionId": "s3",
            "priorCliSessionIds": ["s1", "s2"], "title": "Handoff", "lastActivityAt": 9_000_000, "isArchived": false }),
        );
        chat(
            "local_b.json",
            serde_json::json!({ "cwd": "/work/keel/", "cliSessionId": "s9",
            "title": "Old", "lastActivityAt": 1_000_000, "isArchived": true }),
        );
        chat(
            "local_c.json",
            serde_json::json!({ "cwd": "/work/other", "cliSessionId": "s7",
            "title": "Elsewhere", "lastActivityAt": 5_000_000 }),
        );
        chat(
            "deleted_d",
            serde_json::json!({ "cwd": "/work/keel", "cliSessionId": "s8" }),
        );
        let app = app_chats(&store, Path::new("/work/keel"));
        assert_eq!(app.len(), 1);
        let everywhere = app_chats_everywhere(&store);
        let elsewhere = app_chats_elsewhere(&everywhere, Path::new("/work/keel"));
        assert_eq!(elsewhere.len(), 1);
        assert_eq!(elsewhere[0].0, PathBuf::from("/work/other"));
        assert_eq!(elsewhere[0].1[0].title, "Elsewhere");
        assert_eq!((app[0].title.as_str(), app[0].updated), ("Handoff", 9_000));
        let cli = |id: &str, updated: i64| Chat {
            id: id.to_owned(),
            title: format!("cli {id}"),
            updated,
            app: false,
        };
        let merged = with_app_chats(
            vec![cli("s3", 8_000), cli("s2", 7_000), cli("s5", 10_000)],
            &app,
            10,
        );
        let ids: Vec<(&str, bool)> = merged
            .iter()
            .map(|chat| (chat.id.as_str(), chat.app))
            .collect();
        assert_eq!(ids, [("s5", false), ("s3", true)]);
        assert_eq!(merged[1].title, "Handoff");
    }
}
