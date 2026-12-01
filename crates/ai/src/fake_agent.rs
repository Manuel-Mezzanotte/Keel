//! A small ACP agent for the tests, run in a thread, that behaves like
//! `claude-agent-acp` without a model:
//!
//! - a prompt with `edit <path> <old> <new>` reads the file through the
//!   client, shows a plan and a tool call with the difference, asks
//!   permission, writes the file on disk itself (as Claude Code does) and
//!   says "Done.";
//! - any other prompt is answered with "You said: <text>";
//! - a request of review (it speaks of a `keel-review` block) is answered
//!   with two problems in `prices.ts`, in that block;
//! - `agent <title>`, for a client that takes subagents in sessions of
//!   their own (`subagents`), runs a subagent: announced on the session
//!   with `subagent_update`, a step in its own session, then idle; one
//!   titled `wait…` works until its session is cancelled;
//! - `bg` starts a command in the background: its terminal stays open
//!   after the call ends, until `end bg` exits it;
//! - a prompt with `wait` waits until `session/cancel`;
//! - `pwd` answers with the folder the session works in;
//! - `plan` asks "Ready to code?" with a plan, as Claude Code leaving Plan
//!   mode does;
//! - `session/list` and `session/load` know the sessions it made, and
//!   `session/set_title` names them;
//! - its answers carry a `messageId` (`<session>-<n>`), and `session/fork`
//!   copies a session up to one of them, or whole.

use std::io::{self, BufRead as _, BufReader, Write as _};
use std::sync::mpsc;

use serde_json::{Value, json};

/// Runs the fake agent; returns what it writes and where to write to it.
pub fn spawn() -> io::Result<(io::PipeReader, io::PipeWriter)> {
    let (client_reads, agent_writes) = io::pipe()?;
    let (agent_reads, client_writes) = io::pipe()?;
    std::thread::Builder::new()
        .name("fake agent".to_owned())
        .spawn(move || run(agent_reads, agent_writes))?;
    Ok((client_reads, client_writes))
}

/// A session: its id, folder, and what was said (prompt, answer).
type Session = (String, String, Vec<(String, String)>);

struct Fake {
    out: io::PipeWriter,
    incoming: mpsc::Receiver<Value>,
    next_id: u64,
    /// Sessions: id, cwd and what was said, for `session/load`.
    sessions: Vec<Session>,
    /// Answers read by a later question while an earlier one waited for
    /// its own.
    answers: Vec<Value>,
    /// Titles given with `session/set_title`, by session.
    titles: Vec<(String, String)>,
    /// The client takes the next message suggested (`session.promptSuggestions`).
    suggests: bool,
    /// Turns of "wait" running until their session is cancelled, by
    /// session: other sessions go on meanwhile.
    waiting: Vec<(String, Value)>,
    /// The client takes subagents in sessions of their own.
    subagents: bool,
    /// Subagents at work until their session is cancelled: the subagent's
    /// session, its parent's, and the parent's turn.
    working_agents: Vec<(String, String, Value)>,
}

impl Fake {
    fn send(&mut self, message: Value) {
        let _ = writeln!(self.out, "{message}");
        let _ = self.out.flush();
    }

    fn update(&mut self, session: &str, update: Value) {
        self.send(json!({ "jsonrpc": "2.0", "method": "session/update", "params": { "sessionId": session, "update": update } }));
    }

    fn text(&mut self, session: &str, kind: &str, text: &str) {
        self.update(
            session,
            json!({ "sessionUpdate": kind, "content": { "type": "text", "text": text } }),
        );
    }

    /// Asks the client and waits for its answer; a `session/cancel` of the
    /// same session meanwhile makes it `None`. The other sessions go on
    /// while it waits, as with the real adapter: a new chat opens, another
    /// one answers.
    fn ask(&mut self, method: &str, params: Value) -> Option<Value> {
        self.next_id += 1;
        let id = format!("agent-{}", self.next_id);
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        loop {
            // Read already by a question asked after this one.
            if let Some(at) = self
                .answers
                .iter()
                .position(|answer| answer["id"] == json!(id))
            {
                return self.answers.remove(at).get("result").cloned();
            }
            let Ok(message) = self.incoming.recv() else {
                return None;
            };
            if message.get("method").is_none() {
                if message["id"] == json!(id) {
                    return message.get("result").cloned();
                }
                // The answer to a question asked before this one.
                self.answers.push(message);
                continue;
            }
            if message["method"] == "session/cancel"
                && message["params"]["sessionId"] == params["sessionId"]
            {
                return None;
            }
            self.handle(message);
        }
    }

    fn prompt(&mut self, id: Value, params: &Value) {
        let session = params["sessionId"].as_str().unwrap_or_default().to_owned();
        let text: String = params["prompt"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|block| match block["type"].as_str() {
                Some("text") => block["text"].as_str().unwrap_or_default().to_owned(),
                Some("resource_link") => {
                    format!(" [{}]", block["uri"].as_str().unwrap_or_default())
                }
                Some("resource") => format!(
                    " [{}]",
                    block["resource"]["uri"].as_str().unwrap_or_default()
                ),
                _ => String::new(),
            })
            .collect();
        let words: Vec<&str> = text.split_whitespace().collect();
        if words.first() == Some(&"agent") && self.subagents {
            let title = words[1..].join(" ");
            let child = format!("{session}-agent-{}", self.next_id);
            self.next_id += 1;
            self.update(
                &session,
                json!({ "sessionUpdate": "tool_call", "toolCallId": "agent-1",
                "kind": "think", "title": format!("Agent: {title}"), "status": "in_progress" }),
            );
            self.update(
                &session,
                json!({ "sessionUpdate": "subagent_update", "sessionId": child,
                "title": title, "description": "Looks at the prices",
                "capabilities": { "cancel": {} }, "state": { "state": "running" } }),
            );
            self.update(
                &child,
                json!({ "sessionUpdate": "tool_call", "toolCallId": "child-read",
                "kind": "read", "title": "Read prices.ts", "status": "completed" }),
            );
            if title.starts_with("wait") {
                self.working_agents.push((child, session, id));
                return;
            }
            self.update(
                &session,
                json!({ "sessionUpdate": "subagent_update", "sessionId": child,
                "state": { "state": "idle", "stopReason": "end_turn" } }),
            );
            self.update(
                &session,
                json!({ "sessionUpdate": "tool_call_update", "toolCallId": "agent-1",
                "status": "completed" }),
            );
            self.text(&session, "agent_message_chunk", "The subagent is done.");
            self.send(
                json!({ "jsonrpc": "2.0", "id": id, "result": { "stopReason": "end_turn" } }),
            );
            return;
        }
        if text.trim() == "bg" {
            self.update(
                &session,
                json!({ "sessionUpdate": "tool_call", "toolCallId": "bg-1",
                "kind": "execute", "title": "npm run dev", "status": "in_progress",
                "content": [{ "type": "terminal", "terminalId": "bg-1" }],
                "_meta": { "terminal_info": { "terminal_id": "bg-1" } } }),
            );
            // Detached: the call ends, its terminal stays open.
            self.update(&session, json!({ "sessionUpdate": "tool_call_update", "toolCallId": "bg-1",
                "status": "completed",
                "_meta": { "terminal_output_delta": { "terminal_id": "bg-1", "data": "ready on :3000\n" } } }));
            self.text(
                &session,
                "agent_message_chunk",
                "It runs in the background.",
            );
            self.send(
                json!({ "jsonrpc": "2.0", "id": id, "result": { "stopReason": "end_turn" } }),
            );
            return;
        }
        if text.trim() == "end bg" {
            self.update(&session, json!({ "sessionUpdate": "tool_call_update", "toolCallId": "bg-1",
                "_meta": { "terminal_exit": { "terminal_id": "bg-1", "exit_code": null, "signal": null } } }));
            self.text(&session, "agent_message_chunk", "Stopped.");
            self.send(
                json!({ "jsonrpc": "2.0", "id": id, "result": { "stopReason": "end_turn" } }),
            );
            return;
        }
        let reply = if words.first() == Some(&"wait") {
            // Until the client cancels this session; the others go on.
            self.waiting.push((session, id));
            return;
        } else if words.first() == Some(&"edit") && words.len() >= 4 {
            let (path, old, new) = (words[1], words[2], words[3]);
            self.text(&session, "agent_thought_chunk", "Reading the file.");
            let read = self.ask(
                "fs/read_text_file",
                json!({ "sessionId": session, "path": path }),
            );
            let current = read
                .and_then(|read| read["content"].as_str().map(str::to_owned))
                .unwrap_or_default();
            self.update(
                &session,
                json!({ "sessionUpdate": "plan", "entries": [
                { "content": "Read the file", "priority": "high", "status": "completed" },
                { "content": "Change it", "priority": "high", "status": "in_progress" } ] }),
            );
            let diff = json!([{ "type": "diff", "path": path, "oldText": old, "newText": new }]);
            self.update(&session, json!({ "sessionUpdate": "tool_call", "toolCallId": "edit-1", "title": format!("Edit {path}"),
                "kind": "edit", "status": "pending", "content": diff, "locations": [{ "path": path }] }));
            let answer = self.ask("session/request_permission", json!({
                "sessionId": session,
                "toolCall": { "toolCallId": "edit-1", "title": format!("Edit {path}"), "kind": "edit", "content": diff },
                "options": [
                    { "optionId": "allow", "name": "Allow", "kind": "allow_once" },
                    { "optionId": "always", "name": "Always allow", "kind": "allow_always" },
                    { "optionId": "reject", "name": "Reject", "kind": "reject_once" } ] }));
            let allowed = answer.is_some_and(|answer| {
                answer["outcome"]["outcome"] == "selected"
                    && answer["outcome"]["optionId"] != "reject"
            });
            if allowed {
                let _ = std::fs::write(path, current.replacen(old, new, 1));
                self.update(&session, json!({ "sessionUpdate": "tool_call_update", "toolCallId": "edit-1", "status": "completed" }));
                "Done.".to_owned()
            } else {
                self.update(&session, json!({ "sessionUpdate": "tool_call_update", "toolCallId": "edit-1", "status": "failed" }));
                "Not changed.".to_owned()
            }
        } else if words.first() == Some(&"run") {
            // Reasoning, a command of several lines with its output, and
            // an empty message between them, as replayed chats have.
            self.text(&session, "agent_thought_chunk", "Guardo come è fatto il pannello. Prima leggo il file, poi provo il comando, poi controllo che i test passino ancora.\n\nIl comando cambia una riga sola.");
            self.text(&session, "agent_message_chunk", "\n\n");
            self.update(&session, json!({ "sessionUpdate": "tool_call", "toolCallId": "run-1", "kind": "execute",
                "title": "python3 - <<'EOF'\np='crates/keel/src/workbench_window/agent_view.rs'\nprint(open(p).read()[:10])\nEOF",
                "status": "completed", "content": [{ "type": "content", "content": { "type": "text", "text": "//! How Cla" } }] }));
            self.update(
                &session,
                json!({ "sessionUpdate": "tool_call", "toolCallId": "run-2", "kind": "search",
                "title": "grep -n \"fn render\" crates/keel/src", "status": "completed" }),
            );
            // A command whose output comes while it runs, as the adapter
            // sends it to a client that asked for `terminal_output_delta`.
            self.update(
                &session,
                json!({ "sessionUpdate": "tool_call", "toolCallId": "run-3", "kind": "execute",
                "title": "cargo test -p editor", "status": "in_progress",
                "content": [{ "type": "terminal", "terminalId": "run-3" }],
                "_meta": { "terminal_info": { "terminal_id": "run-3" } } }),
            );
            for line in [
                "running 3 tests\n",
                "test encoding::utf8 ... ok\n",
                "test encoding::utf16 ... ok\n",
                "test lines::join ... ok\n",
                "\ntest result: ok. 3 passed; 0 failed\n",
            ] {
                self.update(&session, json!({ "sessionUpdate": "tool_call_update", "toolCallId": "run-3",
                    "_meta": { "terminal_output_delta": { "terminal_id": "run-3", "data": line } } }));
            }
            self.update(&session, json!({ "sessionUpdate": "tool_call_update", "toolCallId": "run-3", "status": "completed",
                "_meta": { "terminal_exit": { "terminal_id": "run-3", "exit_code": 0, "signal": null } } }));
            "Fatto: il comando ha letto il file.".to_owned()
        } else if text.trim() == "plan" {
            let plan = "# Piano\n\n1. Leggi il file\n2. Cambia il prezzo";
            let answer = self.ask("session/request_permission", json!({
                "sessionId": session,
                "toolCall": { "toolCallId": "plan-1", "title": "Ready to code?", "kind": "switch_mode",
                    "rawInput": { "plan": plan },
                    "content": [{ "type": "content", "content": { "type": "text", "text": plan } }] },
                "options": [
                    { "optionId": "exit-plan-default", "name": "Yes, manually approve edits", "kind": "allow_once" },
                    { "optionId": "reject", "name": "No, keep planning", "kind": "reject_once" } ] }));
            let approved = answer.is_some_and(|answer| {
                answer["outcome"]["outcome"] == "selected"
                    && answer["outcome"]["optionId"] != "reject"
            });
            if approved {
                "Planned.".to_owned()
            } else {
                "Keep planning.".to_owned()
            }
        } else if text.trim() == "pwd" {
            // The folder the session works in, as it was last opened.
            let cwd = self
                .sessions
                .iter()
                .find(|(known, _, _)| *known == session)
                .map(|(_, cwd, _)| cwd.clone())
                .unwrap_or_default();
            format!("cwd: {cwd}")
        } else if text.trim() == "/mcp" {
            // The adapter's own list of the MCP servers.
            "**MCP servers:** 2 (1 connected, 1 failed)\n\n**Failed**\n- `github`: Connection refused\n\n**Connected**\n- `files`: 3 tools".to_owned()
        } else if let Some(action) = text.trim().strip_prefix("/mcp ") {
            format!("Done: {action}.")
        } else if text.trim() == "/usage" {
            // Claude Code's own `/usage`, as the adapter writes it.
            "## Usage\n\n> Claude pro subscription usage\n\n### Limits\n\n**5-hour limit** — **74%** · Resets Nov 25, 2:10 PM GMT+1\n\n`███████████████░░░░░`\n\n**Weekly · all models** — **86%** · Resets Nov 29, 2:00 AM GMT+1\n\n---\n\n### This session\n\n| Cost | API time | Active |\n|:--|:--|:--|\n| $0.00 | 0s | 3s |\n".to_owned()
        } else if text.contains("```keel-review") {
            "I read the changes again.\n\n```keel-review\nprices.ts:1 | important | The low price leaves the tax out\nprices.ts:4 | nit | `high` says little\n```".to_owned()
        } else {
            format!("You said: {}", text.trim())
        };
        let message = format!(
            "{session}-{}",
            self.sessions
                .iter()
                .find(|(known, _, _)| *known == session)
                .map_or(0, |(_, _, said)| said.len())
        );
        for chunk in reply.split_inclusive(' ') {
            self.update(
                &session,
                json!({ "sessionUpdate": "agent_message_chunk", "messageId": message,
                    "content": { "type": "text", "text": chunk } }),
            );
        }
        if let Some((_, _, said)) = self
            .sessions
            .iter_mut()
            .find(|(known, _, _)| *known == session)
        {
            said.push((text.trim().to_owned(), reply));
        }
        self.update(
            &session,
            json!({ "sessionUpdate": "usage_update", "used": 313_000, "size": 1_000_000,
            "cost": { "amount": 0.42, "currency": "USD" } }),
        );
        self.send(json!({ "jsonrpc": "2.0", "id": id, "result": { "stopReason": "end_turn" } }));
        // As the adapter does: the next message suggested once the turn ended.
        if self.suggests && words.first() == Some(&"run") {
            self.update(
                &session,
                json!({ "sessionUpdate": "prompt_suggestions_update", "suggestions": [
                { "prompt": [{ "type": "text", "text": "Fai girare anche i test di keel" }] } ] }),
            );
        }
    }

    fn handle(&mut self, message: Value) {
        let method = message["method"].as_str().unwrap_or_default().to_owned();
        // A cancel ends the turns of its session that wait.
        if method == "session/cancel" {
            let session = message["params"]["sessionId"].clone();
            // A subagent stopped: idle on its parent, whose turn ends.
            let (stopped, going): (Vec<_>, Vec<_>) = std::mem::take(&mut self.working_agents)
                .into_iter()
                .partition(|(child, _, _)| json!(child) == session);
            self.working_agents = going;
            for (child, parent, id) in stopped {
                self.update(
                    &parent,
                    json!({ "sessionUpdate": "subagent_update", "sessionId": child,
                    "state": { "state": "idle", "stopReason": "cancelled" } }),
                );
                self.update(
                    &parent,
                    json!({ "sessionUpdate": "tool_call_update",
                    "toolCallId": "agent-1", "status": "failed" }),
                );
                self.send(
                    json!({ "jsonrpc": "2.0", "id": id, "result": { "stopReason": "end_turn" } }),
                );
            }
            let (cancelled, going): (Vec<_>, Vec<_>) = std::mem::take(&mut self.waiting)
                .into_iter()
                .partition(|(waiting, _)| json!(waiting) == session);
            self.waiting = going;
            for (_, id) in cancelled {
                self.send(
                    json!({ "jsonrpc": "2.0", "id": id, "result": { "stopReason": "cancelled" } }),
                );
            }
            return;
        }
        let Some(id) = message.get("id").cloned() else {
            return;
        };
        let params = message["params"].clone();
        let result = match method.as_str() {
            "initialize" => {
                self.suggests =
                    !params["clientCapabilities"]["session"]["promptSuggestions"].is_null();
                self.subagents = params["clientCapabilities"]["subagents"].is_object();
                self.send(json!({ "jsonrpc": "2.0", "method": "auth/status_update", "params": {
                    "state": "authenticated", "accounts": [{ "label": "Claude Pro", "active": true,
                    "email": "fake@example.com", "_meta": { "claudeCode": { "kind": "account" } } }] } }));
                json!({
                "protocolVersion": 1,
                "agentCapabilities": { "loadSession": true, "promptCapabilities": { "embeddedContext": true },
                    "sessionCapabilities": { "list": {}, "close": {} }, "auth": { "logout": {}, "status": {} } },
                "agentInfo": { "name": "fake-agent", "title": "Fake Agent", "version": "1.0.0" },
                "authMethods": [
                    { "id": "claude-ai-login", "name": "Claude Subscription", "description": "Use Claude subscription",
                      "type": "terminal", "_meta": { "terminal-auth": { "command": "/usr/bin/true", "args": ["login"] } } },
                    { "id": "console-login", "name": "Anthropic Console", "description": "Use Anthropic Console (API usage billing)",
                      "type": "terminal", "_meta": { "terminal-auth": { "command": "/usr/bin/true", "args": ["console"] } } } ],
                })
            }
            "auth/status" => {
                json!({ "state": "authenticated", "accounts": [{ "label": "Claude Pro", "active": true,
                "email": "fake@example.com", "_meta": { "claudeCode": { "kind": "account" } } }] })
            }
            "logout" => {
                self.send(
                    json!({ "jsonrpc": "2.0", "method": "auth/status_update", "params": {
                    "state": "unauthenticated", "accounts": [] } }),
                );
                json!({})
            }
            "authenticate" | "session/close" => json!({}),
            "session/set_title" => {
                let session = params["sessionId"].as_str().unwrap_or_default().to_owned();
                let title = params["title"]
                    .as_str()
                    .unwrap_or_default()
                    .trim()
                    .to_owned();
                self.titles.retain(|(known, _)| *known != session);
                self.titles.push((session, title.clone()));
                json!({ "title": title })
            }
            "session/fork" => {
                let source = params["sessionId"].as_str().unwrap_or_default();
                let cwd = params["cwd"].as_str().unwrap_or_default().to_owned();
                let said = self
                    .sessions
                    .iter()
                    .find(|(known, _, _)| known == source)
                    .map(|(_, _, said)| said.clone())
                    .unwrap_or_default();
                // Up to the answer named, or the whole chat.
                let upto = params["_meta"]["jetbrains"]["air"]["fork"]["messageId"]
                    .as_str()
                    .and_then(|id| id.rsplit('-').next()?.parse::<usize>().ok())
                    .map_or(said.len(), |index| (index + 1).min(said.len()));
                let session = format!("session-{}", self.sessions.len() + 1);
                self.sessions
                    .push((session.clone(), cwd, said[..upto].to_vec()));
                json!({ "sessionId": session })
            }
            "session/delete" => {
                let session = params["sessionId"].as_str().unwrap_or_default();
                self.sessions.retain(|(known, _, _)| known != session);
                json!({})
            }
            "session/new" => {
                let session = format!("session-{}", self.sessions.len() + 1);
                let cwd = params["cwd"].as_str().unwrap_or_default().to_owned();
                self.sessions.push((session.clone(), cwd, Vec::new()));
                self.update(&session, json!({ "sessionUpdate": "available_commands_update",
                    "availableCommands": [{ "name": "review", "description": "Review the changes" },
                        { "name": "frontend-design", "description": "Design pages that look designed" },
                        { "name": "compact", "description": "Make the conversation shorter", "input": { "hint": "[instructions]" } }] }));
                json!({ "sessionId": session, "configOptions": [
                    { "id": "mode", "name": "Mode", "category": "mode", "type": "select", "currentValue": "default",
                      "options": [{ "value": "default", "name": "Default" }, { "value": "plan", "name": "Plan" }] },
                    { "id": "model", "name": "Model", "category": "model", "type": "select", "currentValue": "opus",
                      "options": [{ "value": "opus", "name": "Opus 5.5" }, { "value": "sonnet", "name": "Sonnet 5.5" }] },
                    { "id": "effort", "name": "Effort", "category": "thought_level", "type": "select", "currentValue": "high",
                      "options": [{ "value": "default", "name": "Default" }, { "value": "low", "name": "Low" },
                        { "value": "medium", "name": "Medium" }, { "value": "high", "name": "High" },
                        { "value": "xhigh", "name": "Xhigh" }, { "value": "max", "name": "Max" }] } ] })
            }
            "session/list" => {
                let cwd = params["cwd"].as_str().unwrap_or_default();
                let sessions: Vec<Value> = self
                    .sessions
                    .iter()
                    .filter(|(_, known, said)| known == cwd && !said.is_empty())
                    .map(|(session, cwd, said)| {
                        let title = self
                            .titles
                            .iter()
                            .find(|(known, _)| known == session)
                            .map_or(said[0].0.as_str(), |(_, title)| title.as_str());
                        json!({ "sessionId": session, "cwd": cwd, "title": title })
                    })
                    .collect();
                json!({ "sessions": sessions })
            }
            "session/load" => {
                let session = params["sessionId"].as_str().unwrap_or_default().to_owned();
                // The session works in the folder it is opened in.
                let cwd = params["cwd"].as_str().unwrap_or_default().to_owned();
                let said = self
                    .sessions
                    .iter_mut()
                    .find(|(known, _, _)| *known == session)
                    .map(|(_, known_cwd, said)| {
                        *known_cwd = cwd;
                        said.clone()
                    })
                    .unwrap_or_default();
                for (index, (user, agent)) in said.into_iter().enumerate() {
                    self.text(&session, "user_message_chunk", &user);
                    self.update(
                        &session,
                        json!({ "sessionUpdate": "agent_message_chunk", "messageId": format!("{session}-{index}"),
                            "content": { "type": "text", "text": agent } }),
                    );
                }
                json!({})
            }
            "session/set_mode" => {
                let session = params["sessionId"].as_str().unwrap_or_default().to_owned();
                let mode = params["modeId"].clone();
                self.update(
                    &session,
                    json!({ "sessionUpdate": "current_mode_update", "currentModeId": mode }),
                );
                json!({})
            }
            "session/set_config_option" => {
                let session = params["sessionId"].as_str().unwrap_or_default().to_owned();
                let option = params["configId"].as_str().unwrap_or_default().to_owned();
                let value = params["value"].clone();
                // As Claude Code answers for a model the plan does not cover.
                if value == "fable" {
                    self.send(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32603, "message": "Internal error",
                        "data": { "details": "API error: 429 Usage credits are required for this model · model not changed" } } }));
                    return;
                }
                if option == "mode" {
                    self.update(
                        &session,
                        json!({ "sessionUpdate": "current_mode_update", "currentModeId": value }),
                    );
                }
                json!({ "configOptions": [{ "id": option, "name": option, "currentValue": value,
                    "options": [{ "value": value, "name": value }] }] })
            }
            "session/prompt" => {
                self.prompt(id, &params);
                return;
            }
            _ => {
                self.send(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": format!("unknown {method}") } }));
                return;
            }
        };
        self.send(json!({ "jsonrpc": "2.0", "id": id, "result": result }));
    }
}

fn run(input: io::PipeReader, out: io::PipeWriter) {
    let (sender, incoming) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(input).lines().map_while(Result::ok) {
            if let Ok(message) = serde_json::from_str::<Value>(&line)
                && sender.send(message).is_err()
            {
                break;
            }
        }
    });
    let mut fake = Fake {
        out,
        incoming,
        next_id: 0,
        sessions: Vec::new(),
        answers: Vec::new(),
        titles: Vec::new(),
        suggests: false,
        waiting: Vec::new(),
        subagents: false,
        working_agents: Vec::new(),
    };
    while let Ok(message) = fake.incoming.recv() {
        fake.handle(message);
    }
}
