//! "Ask Claude to review": Claude reads its changes again, or everything
//! the branch changes, as its own /code-review does, and lists what it
//! finds in a block Keel reads, ```` ```keel-review ````, a line for each
//! problem: `path:line | weight | what`. Each problem shows as a note under
//! its line in the tab of Claude's change, as the comments do, with its
//! weight (important, it was there before, a detail), and in a card over
//! the message box, with "Fix this" and "Fix all". If Claude writes no
//! such block, the review is only its answer in the chat.

use gpui::{AnyElement, StatefulInteractiveElement as _};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{ActiveTheme as _, Icon, Sizable as _};
use gpui_kit_assets::IconName;

use super::shell::Colors;
use super::*;

actions!(keel, [AskClaudeReview, AskClaudeReviewBranch]);

/// The fence of the block with the problems.
const FENCE: &str = "```keel-review";

/// How much a problem weighs, as Claude Code's reviews say it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Weight {
    /// A bug the change brings or makes worse.
    Important,
    /// A bug that was there before the change.
    PreExisting,
    /// A detail.
    Nit,
}

impl Weight {
    fn read(word: &str) -> Self {
        let word = word.trim().trim_matches('`').to_lowercase();
        match word.as_str() {
            "nit" | "detail" | "dettaglio" | "minor" => Weight::Nit,
            "pre-existing" | "pre_existing" | "preexisting" | "existing" | "già c'era"
            | "gia c'era" | "esistente" => Weight::PreExisting,
            _ => Weight::Important,
        }
    }
}

/// A problem Claude found, at a line of a file (from 1).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Finding {
    pub(super) path: PathBuf,
    pub(super) line: usize,
    pub(super) weight: Weight,
    pub(super) text: String,
}

/// The problems of the block ```` ```keel-review ```` in Claude's answer,
/// with the paths from `root`. None when the answer has no such block; an
/// empty list when Claude found nothing.
pub(super) fn parse_findings(answer: &str, root: &Path) -> Option<Vec<Finding>> {
    let start = answer.rfind(FENCE)?;
    let after = &answer[start + FENCE.len()..];
    // The rest of the fence's line is not a problem.
    let body = after.split_once('\n').map_or("", |(_, rest)| rest);
    let body = &body[..body.find("```").unwrap_or(body.len())];
    let mut found = Vec::new();
    for line in body.lines() {
        let line = line.trim().trim_start_matches(['-', '*', '•']).trim();
        let mut parts = line.splitn(3, '|').map(str::trim);
        let (Some(place), Some(weight), Some(text)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let place = place.trim_matches('`');
        let Some((file, number)) = place.rsplit_once(':') else {
            continue;
        };
        // `file:12-14`: its first line.
        let Ok(number) = number
            .split(['-', '–'])
            .next()
            .unwrap_or_default()
            .trim()
            .parse::<usize>()
        else {
            continue;
        };
        let file = file.trim();
        if file.is_empty() || text.is_empty() {
            continue;
        }
        let path = Path::new(file);
        found.push(Finding {
            path: if path.is_absolute() {
                path.to_path_buf()
            } else {
                root.join(path)
            },
            line: number.max(1),
            weight: Weight::read(weight),
            text: text.to_owned(),
        });
    }
    Some(found)
}

impl Workbench {
    /// What a problem's weight is called.
    fn weight_label(&self, weight: Weight) -> &'static str {
        match weight {
            Weight::Important => self.words("importante", "important"),
            Weight::PreExisting => self.words("c'era già", "was there before"),
            Weight::Nit => self.words("dettaglio", "detail"),
        }
    }

    /// The note under a problem's line, in the tab of Claude's change.
    pub(super) fn finding_note(&self, finding: &Finding) -> String {
        let mark = match finding.weight {
            Weight::Important => "⚠",
            Weight::PreExisting => "◇",
            Weight::Nit => "·",
        };
        format!(
            "{mark} {}: {}",
            self.weight_label(finding.weight),
            finding.text.trim()
        )
    }

    /// A path as the project names it.
    fn chat_relative_path(&self, path: &Path) -> String {
        let root = self.agent_chat_folder();
        path.strip_prefix(&root)
            .ok()
            .or_else(|| {
                self.project
                    .root
                    .as_ref()
                    .and_then(|project| path.strip_prefix(project).ok())
            })
            .unwrap_or(path)
            .display()
            .to_string()
    }

    /// What Claude is asked to do at the end of a review: list, not fix.
    fn review_rules(&self) -> &'static str {
        self.words(
            "Cerca solo problemi veri: errori, casi dimenticati, cose che si rompono. Non correggere niente. Alla fine elenca i problemi in un blocco ```keel-review, uno per riga: `percorso:riga | important | cosa non va`, con important, pre-existing (c'era già prima) o nit (un dettaglio), e il percorso dalla cartella del progetto. Se non trovi niente, lascia il blocco vuoto.",
            "Look only for real problems: bugs, forgotten cases, things that break. Do not fix anything. At the end list the problems in a ```keel-review block, one per line: `path:line | important | what is wrong`, with important, pre-existing (it was there before) or nit (a detail), and the path from the project's folder. If you find nothing, leave the block empty.",
        )
    }

    /// "Ask Claude to review" its changes: the files still to review.
    pub(super) fn ask_claude_review(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let files: Vec<String> = self
            .agent_panel
            .changes
            .iter()
            .map(|change| format!("`{}`", self.chat_relative_path(&change.path)))
            .collect();
        if files.is_empty() {
            self.status_message = Some(
                self.words(
                    "Claude non ha modifiche da rivedere in questa chat",
                    "Claude has no changes to review in this chat",
                )
                .to_owned(),
            );
            cx.notify();
            return;
        }
        let message = format!(
            "{} {}\n\n{}",
            self.words(
                "Rivedi le modifiche che hai fatto a questi file:",
                "Review the changes you made to these files:",
            ),
            files.join(", "),
            self.review_rules()
        );
        self.send_review_request(message, window, cx);
    }

    /// "Ask Claude to review the branch": everything it changes against
    /// the base branch, the changes not committed too.
    pub(super) fn ask_claude_review_branch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let base = self.scm.repo.as_ref().and_then(|repo| repo.base_branch());
        let Some(base) = base else {
            self.report(self.strings().git_no_base.to_owned());
            cx.notify();
            return;
        };
        let message = format!(
            "{}\n\n{}",
            self.words(
                "Rivedi tutto quello che questo ramo cambia rispetto a {base}: `git diff {base}...HEAD`, più le modifiche non ancora in un commit.",
                "Review everything this branch changes against {base}: `git diff {base}...HEAD`, and the changes not committed yet.",
            )
            .replace("{base}", &base),
            self.review_rules()
        );
        self.send_review_request(message, window, cx);
    }

    /// Sends a request of review in the chat in view; what was written in
    /// the box stays there.
    fn send_review_request(
        &mut self,
        message: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.layout.agent = true;
        self.agent_panel.view = super::agent_panel::AgentView::Agent;
        self.ensure_agent(window, cx);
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
        self.agent_panel.scroll.scroll_to_bottom();
        cx.notify();
    }

    /// At a turn's end: the problems of a review in its answer, if Claude
    /// listed them; they take the place of those of the review before.
    pub(super) fn read_review_findings(&mut self) {
        let Some(turn) = self.agent_panel.turn else {
            return;
        };
        let answer: String = self
            .agent_panel
            .thread
            .entries
            .iter()
            .skip(turn + 1)
            .take_while(|entry| !matches!(entry, ai::thread::Entry::User(_)))
            .filter_map(|entry| match entry {
                ai::thread::Entry::Agent(text) => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n");
        let root = self.agent_chat_folder();
        let Some(findings) = parse_findings(&answer, &root) else {
            return;
        };
        let touched: std::collections::BTreeSet<PathBuf> = self
            .agent_panel
            .findings
            .iter()
            .chain(&findings)
            .map(|finding| finding.path.clone())
            .collect();
        self.agent_panel.findings = findings;
        for path in touched {
            self.refresh_agent_change_notes(&path);
        }
    }

    /// Sends these problems to Claude to fix, and takes them off the list.
    pub(super) fn fix_findings(
        &mut self,
        which: Vec<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let chosen: Vec<Finding> = which
            .iter()
            .filter_map(|index| self.agent_panel.findings.get(*index).cloned())
            .collect();
        if chosen.is_empty() {
            return;
        }
        let mut message = if chosen.len() == 1 {
            self.words(
                "Correggi questo problema che hai trovato:",
                "Fix this problem you found:",
            )
        } else {
            self.words(
                "Correggi questi problemi che hai trovato:",
                "Fix these problems you found:",
            )
        }
        .to_owned();
        message.push('\n');
        for finding in &chosen {
            message.push_str(&format!(
                "\n- `{}:{}` ({}): {}",
                self.chat_relative_path(&finding.path),
                finding.line,
                self.weight_label(finding.weight),
                finding.text.trim()
            ));
        }
        self.agent_panel
            .findings
            .retain(|finding| !chosen.contains(finding));
        let touched: std::collections::BTreeSet<PathBuf> =
            chosen.iter().map(|finding| finding.path.clone()).collect();
        for path in touched {
            self.refresh_agent_change_notes(&path);
        }
        self.send_review_request(message, window, cx);
    }

    /// Takes the problems away, unsent.
    pub(super) fn clear_findings(&mut self, cx: &mut Context<Self>) {
        let touched: std::collections::BTreeSet<PathBuf> = self
            .agent_panel
            .findings
            .drain(..)
            .map(|finding| finding.path)
            .collect();
        for path in touched {
            self.refresh_agent_change_notes(&path);
        }
        cx.notify();
    }

    /// The card over the message box: each problem with its weight, file
    /// and line, a click away from its line, with "Fix" and "Fix all".
    pub(super) fn render_agent_findings(
        &self,
        colors: Colors,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let findings = &self.agent_panel.findings;
        if findings.is_empty() {
            return None;
        }
        let theme = cx.theme();
        let color = |weight: Weight| match weight {
            Weight::Important => theme.danger,
            Weight::PreExisting => theme.warning,
            Weight::Nit => colors.faint,
        };
        let count = findings.len();
        let title = if count == 1 {
            self.words("Claude ha trovato un problema", "Claude found a problem")
                .to_owned()
        } else {
            self.words(
                "Claude ha trovato {count} problemi",
                "Claude found {count} problems",
            )
            .replace("{count}", &count.to_string())
        };
        let header = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_1()
            .text_xs()
            .child(
                Icon::new(IconName::ListChecks)
                    .xsmall()
                    .text_color(colors.accent),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(110.))
                    .truncate()
                    .text_color(colors.muted)
                    .child(title),
            )
            .child(
                Button::new("agent-findings-clear")
                    .ghost()
                    .xsmall()
                    .icon(Icon::new(IconName::X))
                    .tooltip(self.words("Togli i problemi", "Clear the problems"))
                    .on_click(cx.listener(|this, _, _, cx| this.clear_findings(cx))),
            )
            .child(
                Button::new("agent-findings-fix-all")
                    .outline()
                    .small()
                    .label(self.words("Correggi tutto", "Fix All"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.fix_findings((0..count).collect(), window, cx)
                    })),
            );
        let rows = findings.iter().enumerate().map(|(index, finding)| {
            let place = format!(
                "{}:{}",
                finding
                    .path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                finding.line
            );
            let (path, line) = (finding.path.clone(), finding.line);
            let whole = format!(
                "{} · {}\n{}",
                self.chat_relative_path(&finding.path),
                self.weight_label(finding.weight),
                finding.text
            );
            div()
                .id(("agent-finding", index))
                .debug_selector(move || format!("agent-finding-{index}"))
                .flex()
                .items_center()
                .gap(px(6.))
                .px_1()
                .min_h(px(24.))
                .rounded(px(4.))
                .text_xs()
                .cursor_pointer()
                .hover(|row| row.bg(colors.hover))
                .tooltip(move |window, cx| {
                    gpui_component::tooltip::Tooltip::new(whole.clone()).build(window, cx)
                })
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_repo_file(&path.display().to_string(), line - 1, window, cx)
                }))
                .child(
                    div()
                        .flex_none()
                        .size(px(7.))
                        .rounded_full()
                        .bg(color(finding.weight)),
                )
                .child(div().flex_none().text_color(colors.text).child(place))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_color(colors.muted)
                        .child(finding.text.clone()),
                )
                .child(
                    Button::new(("agent-finding-fix", index))
                        .ghost()
                        .xsmall()
                        .label(self.words("Correggi", "Fix"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.fix_findings(vec![index], window, cx)
                        })),
                )
        });
        Some(
            div()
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
                .child(header)
                .children(rows)
                .into_any_element(),
        )
    }

    pub(super) fn agent_findings_actions(
        &self,
        root: gpui::Div,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        root.on_action(
            cx.listener(|this, _: &AskClaudeReview, window, cx| this.ask_claude_review(window, cx)),
        )
        .on_action(cx.listener(|this, _: &AskClaudeReviewBranch, window, cx| {
            this.ask_claude_review_branch(window, cx)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_problems_are_read_from_their_block() {
        let root = Path::new("/p/keel");
        let answer = "I looked at it all.\n\n```keel-review\n\
                      src/prices.ts:12 | important | The tax is left out\n\
                      - `booking.ts:3-5` | nit | `n` says little\n\
                      /abs/lib.rs:7 | pre-existing | Was already wrong\n\
                      no bar here\n\
                      x.ts:zero | nit | bad line\n\
                      ```\nThat is all.";
        let found = parse_findings(answer, root).unwrap();
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].path, Path::new("/p/keel/src/prices.ts"));
        assert_eq!((found[0].line, found[0].weight), (12, Weight::Important));
        assert_eq!(found[0].text, "The tax is left out");
        assert_eq!(found[1].path, Path::new("/p/keel/booking.ts"));
        assert_eq!((found[1].line, found[1].weight), (3, Weight::Nit));
        assert_eq!(found[2].path, Path::new("/abs/lib.rs"));
        assert_eq!(found[2].weight, Weight::PreExisting);
        // An empty block: nothing found. No block: not a review.
        assert_eq!(
            parse_findings("Nothing.\n```keel-review\n```", root),
            Some(Vec::new())
        );
        assert_eq!(parse_findings("Just an answer.", root), None);
        // The weights in Italian too.
        let italian = "```keel-review\na.ts:1 | dettaglio | x\na.ts:2 | già c'era | y\n```";
        let found = parse_findings(italian, root).unwrap();
        assert_eq!(found[0].weight, Weight::Nit);
        assert_eq!(found[1].weight, Weight::PreExisting);
    }
}
