//! What "Customize Claude" reads and writes of Claude Code's own setup:
//! the MCP servers as the adapter's `/mcp` lists them, the rules of the
//! permissions and the hooks of Claude Code's three settings files (yours,
//! the project's shared one, the project's local one), and the CLAUDE.md
//! files. The files are Claude Code's: what Keel does not know in them
//! stays as it is.

use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};
use serde_json::{Map, Value, json};

/// An MCP server, as `/mcp` lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpServer {
    pub name: String,
    /// `connected`, `failed`, `needs-auth`, `pending`, `disabled`, or one
    /// the adapter did not know.
    pub status: String,
    /// Its tools, or what went wrong.
    pub detail: String,
}

/// The servers of the adapter's answer to `/mcp`: a group of `- \`name\`:
/// detail` lines under each status, the disabled ones on one line.
pub fn parse_mcp_status(text: &str) -> Vec<McpServer> {
    let mut servers = Vec::new();
    let mut status: Option<String> = None;
    for line in text.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("**Disabled:**") {
            for name in rest.split(',') {
                let name = name.trim().trim_matches('`');
                if !name.is_empty() {
                    servers.push(McpServer {
                        name: name
                            .split(" (")
                            .next()
                            .unwrap_or(name)
                            .trim_matches('`')
                            .to_owned(),
                        status: "disabled".to_owned(),
                        detail: String::new(),
                    });
                }
            }
            status = None;
            continue;
        }
        if line.starts_with("**MCP servers:**") {
            continue;
        }
        if let Some(title) = line
            .strip_prefix("**")
            .and_then(|line| line.strip_suffix("**"))
        {
            status = Some(
                match title {
                    "Failed" => "failed",
                    "Needs authentication" => "needs-auth",
                    "Connecting" => "pending",
                    "Connected" => "connected",
                    other => other,
                }
                .to_lowercase(),
            );
            continue;
        }
        let (Some(status), Some(item)) = (&status, line.strip_prefix("- ")) else {
            continue;
        };
        let item = item.trim();
        let Some(rest) = item.strip_prefix('`') else {
            continue;
        };
        let Some((name, after)) = rest.split_once('`') else {
            continue;
        };
        // `name` (scope): detail, the scope only for a name used twice.
        let after = after.trim_start();
        let after = match after.strip_prefix('(') {
            Some(scoped) => scoped.split_once(')').map_or("", |(_, rest)| rest),
            None => after,
        };
        servers.push(McpServer {
            name: name.to_owned(),
            status: status.clone(),
            detail: after
                .trim_start()
                .strip_prefix(':')
                .unwrap_or_default()
                .trim()
                .replace('\\', ""),
        });
    }
    servers
}

/// Where a settings file of Claude Code is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scope {
    /// `~/.claude/settings.json`: every project.
    User,
    /// `.claude/settings.json`: the project's, shared in git.
    Project,
    /// `.claude/settings.local.json`: the project's, on this Mac only.
    Local,
}

impl Scope {
    pub const ALL: [Scope; 3] = [Scope::Local, Scope::Project, Scope::User];

    /// Its file, for the project in `root`, Claude Code's own folder being
    /// `claude`.
    pub fn file(self, claude: &Path, root: &Path) -> PathBuf {
        match self {
            Scope::User => claude.join("settings.json"),
            Scope::Project => root.join(".claude").join("settings.json"),
            Scope::Local => root.join(".claude").join("settings.local.json"),
        }
    }
}

/// What a rule does with a tool it matches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RuleKind {
    Allow,
    Ask,
    Deny,
}

impl RuleKind {
    pub const ALL: [RuleKind; 3] = [RuleKind::Allow, RuleKind::Ask, RuleKind::Deny];

    fn key(self) -> &'static str {
        match self {
            RuleKind::Allow => "allow",
            RuleKind::Ask => "ask",
            RuleKind::Deny => "deny",
        }
    }
}

/// A rule of the permissions, as `Bash(npm run test:*)` or `Read(./.env)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    pub kind: RuleKind,
    pub scope: Scope,
    pub text: String,
}

/// A hook: on `event`, for the tools `matcher` matches, Claude Code runs
/// `command`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hook {
    pub scope: Scope,
    pub event: String,
    pub matcher: String,
    pub command: String,
}

/// A settings file as an object; a file missing, or not an object, is
/// empty.
fn read_settings(path: &Path) -> Map<String, Value> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|value| match value {
            Value::Object(map) => Some(map),
            _ => None,
        })
        .unwrap_or_default()
}

/// The rules of the three files, yours last.
pub fn rules(claude: &Path, root: &Path) -> Vec<Rule> {
    let mut found = Vec::new();
    for scope in Scope::ALL {
        let settings = read_settings(&scope.file(claude, root));
        for kind in RuleKind::ALL {
            let listed = settings
                .get("permissions")
                .and_then(|permissions| permissions.get(kind.key()))
                .and_then(Value::as_array);
            for text in listed.into_iter().flatten().filter_map(Value::as_str) {
                found.push(Rule {
                    kind,
                    scope,
                    text: text.to_owned(),
                });
            }
        }
    }
    found
}

/// Writes a settings file back, as Claude Code writes it.
fn write_settings(path: &Path, settings: &Map<String, Value>) -> Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).with_context(|| format!("{}", folder.display()))?;
    }
    let text = serde_json::to_string_pretty(settings)? + "\n";
    std::fs::write(path, text).with_context(|| format!("{}", path.display()))
}

/// Adds a rule to its file, once.
pub fn add_rule(claude: &Path, root: &Path, rule: &Rule) -> Result<()> {
    let path = rule.scope.file(claude, root);
    let mut settings = read_settings(&path);
    let permissions = settings.entry("permissions").or_insert_with(|| json!({}));
    if !permissions.is_object() {
        *permissions = json!({});
    }
    let list = permissions
        .as_object_mut()
        .expect("an object")
        .entry(rule.kind.key())
        .or_insert_with(|| json!([]));
    if !list.is_array() {
        *list = json!([]);
    }
    let list = list.as_array_mut().expect("a list");
    if !list
        .iter()
        .any(|known| known.as_str() == Some(rule.text.as_str()))
    {
        list.push(Value::String(rule.text.clone()));
    }
    write_settings(&path, &settings)
}

/// Takes a rule out of its file.
pub fn remove_rule(claude: &Path, root: &Path, rule: &Rule) -> Result<()> {
    let path = rule.scope.file(claude, root);
    let mut settings = read_settings(&path);
    if let Some(list) = settings
        .get_mut("permissions")
        .and_then(|permissions| permissions.get_mut(rule.kind.key()))
        .and_then(Value::as_array_mut)
    {
        list.retain(|known| known.as_str() != Some(rule.text.as_str()));
    }
    write_settings(&path, &settings)
}

/// The hooks of the three files.
pub fn hooks(claude: &Path, root: &Path) -> Vec<Hook> {
    let mut found = Vec::new();
    for scope in Scope::ALL {
        let settings = read_settings(&scope.file(claude, root));
        let Some(events) = settings.get("hooks").and_then(Value::as_object) else {
            continue;
        };
        for (event, groups) in events {
            for group in groups.as_array().into_iter().flatten() {
                let matcher = group["matcher"].as_str().unwrap_or_default().to_owned();
                for hook in group["hooks"].as_array().into_iter().flatten() {
                    let command = hook["command"]
                        .as_str()
                        .or_else(|| hook["prompt"].as_str())
                        .unwrap_or_default();
                    found.push(Hook {
                        scope,
                        event: event.clone(),
                        matcher: matcher.clone(),
                        command: command.to_owned(),
                    });
                }
            }
        }
    }
    found
}

/// The CLAUDE.md files Claude Code reads for a project: the project's and
/// yours.
pub fn memory_files(claude: &Path, root: &Path) -> [(Scope, PathBuf); 2] {
    [
        (Scope::Project, root.join("CLAUDE.md")),
        (Scope::User, claude.join("CLAUDE.md")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_servers_are_read_from_what_mcp_says() {
        let text = "**MCP servers:** 4 (1 connected, 1 failed, 1 needs authentication, 1 disabled)\n\n\
                    **Failed**\n- `github`: Connection refused\n\n\
                    **Needs authentication**\n- `linear` (user)\n\n\
                    **Connected**\n- `files`: 3 tools\n\n\
                    **Disabled:** `old`\n\n\
                    Run `/mcp reconnect <server>` to reconnect one server.";
        let servers = parse_mcp_status(text);
        let shown: Vec<(&str, &str, &str)> = servers
            .iter()
            .map(|server| {
                (
                    server.name.as_str(),
                    server.status.as_str(),
                    server.detail.as_str(),
                )
            })
            .collect();
        assert_eq!(
            shown,
            [
                ("github", "failed", "Connection refused"),
                ("linear", "needs-auth", ""),
                ("files", "connected", "3 tools"),
                ("old", "disabled", ""),
            ]
        );
        assert!(parse_mcp_status("No MCP servers are configured.").is_empty());
    }

    #[test]
    fn rules_are_read_added_and_removed_in_their_file() {
        let claude = tempfile::tempdir().unwrap();
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join(".claude")).unwrap();
        std::fs::write(
            Scope::Project.file(claude.path(), root.path()),
            r#"{ "model": "opus", "permissions": { "allow": ["Bash(npm run test:*)"], "deny": ["Read(./.env)"] } }"#,
        )
        .unwrap();
        let found = rules(claude.path(), root.path());
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].kind, RuleKind::Allow);
        assert_eq!(found[1].text, "Read(./.env)");

        // A new one, in a file that was not there; once.
        let rule = Rule {
            kind: RuleKind::Ask,
            scope: Scope::Local,
            text: "Bash(git push:*)".to_owned(),
        };
        add_rule(claude.path(), root.path(), &rule).unwrap();
        add_rule(claude.path(), root.path(), &rule).unwrap();
        let local = std::fs::read_to_string(Scope::Local.file(claude.path(), root.path())).unwrap();
        assert_eq!(local.matches("git push").count(), 1, "{local}");
        assert_eq!(rules(claude.path(), root.path()).len(), 3);

        // Taken out, the rest of the file stays.
        let deny = found[1].clone();
        remove_rule(claude.path(), root.path(), &deny).unwrap();
        let project =
            std::fs::read_to_string(Scope::Project.file(claude.path(), root.path())).unwrap();
        assert!(
            !project.contains(".env") && project.contains("\"model\": \"opus\""),
            "{project}"
        );
        assert_eq!(rules(claude.path(), root.path()).len(), 2);
    }

    #[test]
    fn hooks_are_read_by_event() {
        let claude = tempfile::tempdir().unwrap();
        let root = tempfile::tempdir().unwrap();
        std::fs::write(
            Scope::User.file(claude.path(), root.path()),
            r#"{ "hooks": { "PostToolUse": [ { "matcher": "Edit|Write", "hooks": [ { "type": "command", "command": "cargo fmt" } ] } ],
                 "Stop": [ { "hooks": [ { "type": "command", "command": "say done" } ] } ] } }"#,
        )
        .unwrap();
        let found = hooks(claude.path(), root.path());
        assert_eq!(found.len(), 2);
        assert_eq!(
            found[0],
            Hook {
                scope: Scope::User,
                event: "PostToolUse".to_owned(),
                matcher: "Edit|Write".to_owned(),
                command: "cargo fmt".to_owned(),
            }
        );
        assert_eq!(found[1].event, "Stop");
        assert_eq!(found[1].matcher, "");
    }
}
