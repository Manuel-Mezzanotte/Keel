//! What to suggest while the file is written: the names Keel knows for the
//! place of the cursor. A selector gets the pieces and their states, a rule
//! the properties its piece uses (and the palette in `:root`), a value its
//! keywords or the palette's colours.

use crate::names::{PaletteColor, Piece, Property, States};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SuggestionKind {
    Piece,
    State,
    Property,
    /// A colour of the palette, or a variable of the file.
    Variable,
    Keyword,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub label: String,
    pub kind: SuggestionKind,
}

/// The names that fit at the cursor, and where the word they replace
/// starts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Suggestions {
    pub start: usize,
    pub items: Vec<Suggestion>,
}

/// What fits at `offset` of `text`.
pub fn suggestions(text: &str, offset: usize) -> Suggestions {
    let offset = floor_char_boundary(text, offset.min(text.len()));
    let before = blank_comments(&text[..offset]);
    let start = before
        .char_indices()
        .rev()
        .take_while(|(_, character)| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
        })
        .last()
        .map_or(offset, |(at, _)| at);
    let word = before[start..].to_ascii_lowercase();
    // Inside a comment, nothing.
    if inside_comment(&text[..offset]) {
        return Suggestions {
            start,
            items: Vec::new(),
        };
    }
    let mut depth = 0usize;
    let mut block_start = None;
    let mut rule_start = 0;
    for (at, character) in before.char_indices() {
        match character {
            '{' => {
                depth += 1;
                if depth == 1 {
                    block_start = Some(at);
                }
            }
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    block_start = None;
                    rule_start = at + 1;
                }
            }
            _ => {}
        }
    }
    let items = match block_start {
        None => in_selector(&before[..start], &word),
        Some(open) => {
            let selector = before[rule_start..open].trim();
            let statement_from = before[open + 1..start]
                .rfind(';')
                .map_or(open + 1, |at| open + 1 + at + 1);
            let statement = &before[statement_from..start];
            match statement.split_once(':') {
                None => in_rule(selector, &word),
                Some((property, value)) => in_value(text, property.trim(), value, &word),
            }
        }
    };
    Suggestions { start, items }
}

/// After `.` the pieces and the states, after `:` the states and `root`.
fn in_selector(before_word: &str, word: &str) -> Vec<Suggestion> {
    let mark = before_word.chars().next_back();
    let states = || {
        States::NAMES
            .iter()
            .map(|(name, _)| (*name, SuggestionKind::State))
    };
    let names: Vec<(&str, SuggestionKind)> = match mark {
        Some('.') => Piece::ALL
            .iter()
            .filter(|piece| **piece != Piece::Root)
            .map(|piece| (piece.name(), SuggestionKind::Piece))
            .chain(states())
            .collect(),
        Some(':') => std::iter::once(("root", SuggestionKind::Piece))
            .chain(states())
            .collect(),
        _ => Vec::new(),
    };
    matching(names, word)
}

/// The properties of the rule's piece; in `:root`, the palette too.
fn in_rule(selector: &str, word: &str) -> Vec<Suggestion> {
    let piece = target(selector);
    let mut names: Vec<(&str, SuggestionKind)> = match piece {
        Some(piece) => piece.properties(),
        None => &Property::ALL[..],
    }
    .iter()
    .map(|property| (property.name(), SuggestionKind::Property))
    .collect();
    if piece.is_some_and(Piece::hides) {
        names.push((Property::Display.name(), SuggestionKind::Property));
    }
    if piece == Some(Piece::Root) {
        names.extend(
            PaletteColor::ALL
                .iter()
                .map(|color| (color.name(), SuggestionKind::Variable)),
        );
    }
    matching(names, word)
}

/// A value: in `var(`, the palette and the file's variables; otherwise the
/// property's keywords, and for a colour the palette as `var(--…)`.
fn in_value(text: &str, property: &str, value: &str, word: &str) -> Vec<Suggestion> {
    if value.trim_end().to_ascii_lowercase().ends_with("var(") {
        let mut names: Vec<String> = PaletteColor::ALL
            .iter()
            .map(|color| color.name().to_owned())
            .collect();
        for variable in variables(text) {
            if !names.contains(&variable) {
                names.push(variable);
            }
        }
        return names
            .into_iter()
            .filter(|name| name.starts_with(word))
            .map(|label| Suggestion {
                label,
                kind: SuggestionKind::Variable,
            })
            .collect();
    }
    if property.starts_with("--") {
        return Vec::new();
    }
    let Some(property) = Property::from_name(property) else {
        return Vec::new();
    };
    let keywords: &[&str] = match property {
        Property::Display => &["none", "block"],
        Property::Floating => &["on", "off"],
        Property::Side => &["left", "right"],
        Property::TextTransform => &["none", "uppercase", "lowercase"],
        Property::FontStyle => &["normal", "italic"],
        Property::FontWeight => &["normal", "bold", "300", "500", "600"],
        Property::LineHeight => &["normal"],
        Property::BoxShadow => &["none"],
        Property::Background => &["none"],
        Property::Border
        | Property::BorderTop
        | Property::BorderRight
        | Property::BorderBottom
        | Property::BorderLeft => &["solid", "none"],
        _ => &[],
    };
    let mut names: Vec<(String, SuggestionKind)> = keywords
        .iter()
        .map(|keyword| ((*keyword).to_owned(), SuggestionKind::Keyword))
        .collect();
    let takes_colour = matches!(
        property,
        Property::Color
            | Property::Background
            | Property::BorderColor
            | Property::Border
            | Property::BorderTop
            | Property::BorderRight
            | Property::BorderBottom
            | Property::BorderLeft
    );
    if takes_colour {
        names.extend(
            PaletteColor::ALL
                .iter()
                .map(|color| (format!("var({})", color.name()), SuggestionKind::Variable)),
        );
    }
    names
        .into_iter()
        .filter(|(name, _)| name.starts_with(word))
        .map(|(label, kind)| Suggestion { label, kind })
        .collect()
}

/// The piece a selector styles: its last part's piece, or `:root`.
fn target(selector: &str) -> Option<Piece> {
    let last = selector
        .split(',')
        .next_back()?
        .split(|character: char| character.is_whitespace() || character == '>')
        .rfind(|part| !part.is_empty())?;
    if last.eq_ignore_ascii_case(":root") {
        return Some(Piece::Root);
    }
    last.split(['.', ':'])
        .filter(|name| !name.is_empty())
        .find_map(Piece::from_class)
}

/// The file's own variables, as `--warm`, wherever they are set.
fn variables(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find("--") {
        let tail = &rest[at..];
        let end = tail
            .char_indices()
            .skip(2)
            .find(|(_, character)| {
                !(character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
            })
            .map_or(tail.len(), |(end, _)| end);
        let name = &tail[..end];
        if tail[end..].trim_start().starts_with(':') && name.len() > 2 {
            let name = name.to_owned();
            if !found.contains(&name) {
                found.push(name);
            }
        }
        rest = &tail[end.max(2)..];
    }
    found
}

fn matching(names: Vec<(&str, SuggestionKind)>, word: &str) -> Vec<Suggestion> {
    names
        .into_iter()
        .filter(|(name, _)| name.starts_with(word))
        .map(|(name, kind)| Suggestion {
            label: name.to_owned(),
            kind,
        })
        .collect()
}

/// The text with its comments turned to spaces, at the same places.
fn blank_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find("/*") {
        out.push_str(&rest[..open]);
        let after = &rest[open..];
        let close = after[2..]
            .find("*/")
            .map(|end| end + 4)
            .unwrap_or(after.len());
        out.extend(after[..close].chars().map(
            |character| {
                if character == '\n' { '\n' } else { ' ' }
            },
        ));
        // Spaces for the bytes of wide characters, so the places stay.
        let written: usize = after[..close].chars().count();
        out.extend(std::iter::repeat_n(' ', after[..close].len() - written));
        rest = &after[close..];
    }
    out.push_str(rest);
    out
}

/// Whether the text ends inside a comment.
fn inside_comment(text: &str) -> bool {
    text.rfind("/*")
        .is_some_and(|open| !text[open + 2..].contains("*/"))
}

fn floor_char_boundary(text: &str, mut offset: usize) -> usize {
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The labels at the `|` of `text`, and the word they replace.
    fn at(text: &str) -> (Vec<String>, String) {
        let offset = text.find('|').unwrap();
        let text = text.replace('|', "");
        let found = suggestions(&text, offset);
        (
            found.items.into_iter().map(|item| item.label).collect(),
            text[found.start..offset].to_owned(),
        )
    }

    #[test]
    fn a_selector_gets_pieces_and_states() {
        let (labels, word) = at(".ta|");
        assert_eq!(labels, ["tabs", "tab"]);
        assert_eq!(word, "ta");
        let (labels, _) = at(".sidebar .row:ho|");
        assert_eq!(labels, ["hover"]);
        let (labels, _) = at(":r|");
        assert_eq!(labels, ["root"]);
        let (labels, _) = at(".tab { height: 28px; }\n.status|");
        assert_eq!(labels, ["statusbar"]);
        let (labels, _) = at("ta|");
        assert!(labels.is_empty());
    }

    #[test]
    fn a_rule_gets_what_its_piece_uses() {
        let (labels, word) = at(".tab { border-b|");
        assert_eq!(labels, ["border-bottom"]);
        assert_eq!(word, "border-b");
        let (labels, _) = at(".tab { height: 28px; fl|");
        assert!(labels.is_empty(), "a tab does not float: {labels:?}");
        let (labels, _) = at(".sidebar { fl|");
        assert_eq!(labels, ["floating"]);
        let (labels, _) = at(".statusbar { dis|");
        assert_eq!(labels, ["display"]);
        let (labels, _) = at(":root { --acc|");
        assert_eq!(labels, ["--accent"]);
        let (labels, _) = at(".editor { font-f|");
        assert_eq!(labels, ["font-family"]);
    }

    #[test]
    fn a_value_gets_its_keywords_and_the_palette() {
        let (labels, _) = at(".sidebar { side: |");
        assert_eq!(labels, ["left", "right"]);
        let (labels, _) = at(".statusbar { display: n|");
        assert_eq!(labels, ["none"]);
        let (labels, word) = at(":root { --warm: #fb3; }\n.tab { color: var(--w|");
        assert_eq!(labels, ["--window-background", "--warning", "--warm"]);
        assert_eq!(word, "--w");
        let (labels, _) = at(".tab { color: var(--acc|");
        assert_eq!(labels, ["--accent"]);
        let (labels, _) = at(".tab { border-bottom: 2px so|");
        assert_eq!(labels, ["solid"]);
        let (labels, _) = at(".tab { background: var(--e|");
        assert_eq!(labels, ["--editor-background"]);
        // In a comment, nothing.
        let (labels, _) = at("/* .ta|");
        assert!(labels.is_empty());
        let (labels, _) = at("/* a note */ .ta|");
        assert_eq!(labels, ["tabs", "tab"]);
    }
}
