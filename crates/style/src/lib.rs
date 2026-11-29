//! Keel's own style: the user's `style.css`, read with Firefox's CSS
//! parser (cssparser).
//!
//! The file names Keel's pieces, as `.tab` or `.sidebar .git`, and sets
//! their colours, fonts and sizes; `:root` sets the colours of the whole
//! window. The file comes after Keel's own values and the theme, so it
//! always wins. What Keel cannot read is a [`Problem`] with its line, and
//! the rest of the file still counts.

use std::collections::HashMap;
use std::sync::Arc;

use cssparser::{
    AtRuleParser, BasicParseErrorKind, CowRcStr, DeclarationParser, ParseError, ParseErrorKind,
    Parser, ParserState, QualifiedRuleParser, RuleBodyItemParser, RuleBodyParser, SourceLocation,
    StyleSheetParser,
};

mod names;
mod suggest;
mod value;

pub use names::{ALIASES, PaletteColor, Piece, Property, REMOVED, States, nearest};
pub use suggest::{Suggestion, SuggestionKind, Suggestions, suggestions};
pub use value::{Color, Expected, Field, LineHeight, Rgba, Shadow, Side, Transform, Value};

/// Something of the file Keel could not use, and where it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    /// From 1, as editors count.
    pub line: u32,
    pub column: u32,
    pub kind: ProblemKind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ProblemKind {
    /// Not CSS as Keel reads it, around this text.
    Syntax {
        near: String,
    },
    /// `@media` and the other at-rules: Keel's style has none.
    AtRule {
        name: String,
    },
    /// A selector made of something else than Keel's pieces and states,
    /// as `div` or `#id`.
    Selector {
        text: String,
    },
    UnknownPiece {
        name: String,
        near: Option<&'static str>,
    },
    /// A piece that an earlier version had.
    RemovedPiece {
        name: String,
        since: &'static str,
    },
    /// A state on a piece that is not the last one of the selector.
    StateNotLast {
        name: String,
    },
    UnknownProperty {
        name: String,
        near: Option<&'static str>,
    },
    /// A property Keel does not apply to this piece.
    NotUsed {
        property: &'static str,
        piece: &'static str,
    },
    BadValue {
        property: &'static str,
        expected: Expected,
    },
    UnknownVariable {
        name: String,
    },
    /// A variable that leads back to itself.
    VariableLoop {
        name: String,
    },
    /// A variable set outside `:root`, where Keel does not look for it.
    VariableOutsideRoot {
        name: String,
    },
    /// `display: none` on a piece that must stay.
    CannotHide {
        piece: &'static str,
    },
}

/// The file, read: its rules by piece, the palette and the problems.
#[derive(Clone, Debug, Default)]
pub struct Sheet {
    rules: Vec<Rule>,
    /// The rules of each piece, weakest first: by specificity, then by
    /// their place in the file.
    by_piece: HashMap<Piece, Vec<usize>>,
    palette: Vec<(PaletteColor, Color)>,
    pub problems: Vec<Problem>,
}

#[derive(Clone, Debug)]
struct Rule {
    /// The pieces from the outermost; the last is the one it styles.
    path: Vec<Piece>,
    states: States,
    specificity: u32,
    /// Shared by the selectors of a list, as `.tab, .breadcrumbs`.
    declarations: Arc<[Declaration]>,
}

#[derive(Clone, Debug)]
struct Declaration {
    field: Field,
    value: Value,
    important: bool,
}

/// What the file says of a piece in its states.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Declared(Vec<(Field, Value)>);

impl Declared {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn get(&self, field: Field) -> Option<&Value> {
        self.0
            .iter()
            .find(|(known, _)| *known == field)
            .map(|(_, value)| value)
    }

    pub fn color(&self, field: Field) -> Option<Color> {
        match self.get(field)? {
            Value::Color(color) => Some(*color),
            _ => None,
        }
    }

    pub fn length(&self, field: Field) -> Option<f32> {
        match self.get(field)? {
            Value::Length(length) => Some(*length),
            _ => None,
        }
    }

    /// The fonts' families, the first one wanted most.
    pub fn families(&self) -> Option<&[Arc<str>]> {
        match self.get(Field::FontFamily)? {
            Value::Families(families) => Some(families),
            _ => None,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &(Field, Value)> {
        self.0.iter()
    }

    fn set(&mut self, field: Field, value: Value) {
        match self.0.iter_mut().find(|(known, _)| *known == field) {
            Some((_, old)) => *old = value,
            None => self.0.push((field, value)),
        }
    }
}

impl Sheet {
    /// Reads a whole file. It never fails: what cannot be read becomes a
    /// problem, and the rest counts.
    pub fn parse(text: &str) -> Sheet {
        let mut problems = Vec::new();
        let raw = read_rules(text, &mut problems);
        // The variables of `:root`, wherever they are in the file.
        let variables: HashMap<String, String> = raw
            .iter()
            .filter(|rule| is_root(&rule.selector))
            .flat_map(|rule| &rule.declarations)
            .filter(|declaration| declaration.name.starts_with("--"))
            .map(|declaration| (declaration.name.clone(), declaration.value.clone()))
            .collect();
        let mut sheet = Sheet::default();
        for rule in &raw {
            let selectors = read_selectors(&rule.selector, rule.at, &mut problems);
            let root = is_root(&rule.selector);
            let mut declarations = Vec::new();
            for declaration in &rule.declarations {
                let at = declaration.at;
                let mut problem = |kind| problems.push(problem_at(at, kind));
                if declaration.name.starts_with("--") {
                    if !root {
                        problem(ProblemKind::VariableOutsideRoot {
                            name: declaration.name.clone(),
                        });
                        continue;
                    }
                    let Some(palette) = PaletteColor::from_name(&declaration.name) else {
                        // The others are for `var()` in the values.
                        continue;
                    };
                    match substitute(&declaration.value, &variables, 0) {
                        Ok(text) => match read_color(&text) {
                            Some(color) => sheet.palette.push((palette, color)),
                            None => problem(ProblemKind::BadValue {
                                property: palette.name(),
                                expected: Expected::Color,
                            }),
                        },
                        Err(error) => problem(error.into_problem()),
                    }
                    continue;
                }
                let Some(property) = Property::from_name(&declaration.name) else {
                    problem(ProblemKind::UnknownProperty {
                        name: declaration.name.clone(),
                        near: nearest(
                            &declaration.name,
                            Property::ALL.iter().map(|property| property.name()),
                        ),
                    });
                    continue;
                };
                let text = match substitute(&declaration.value, &variables, 0) {
                    Ok(text) => text,
                    Err(error) => {
                        problem(error.into_problem());
                        continue;
                    }
                };
                let (text, important) = strip_important(&text);
                let fields = match value::parse(property, &mut Parser::new(text)) {
                    Ok(fields) => fields,
                    Err(expected) => {
                        problem(ProblemKind::BadValue {
                            property: property.name(),
                            expected,
                        });
                        continue;
                    }
                };
                for selector in &selectors {
                    let piece = selector.piece();
                    let display = property == Property::Display;
                    if display
                        && !piece.can_hide()
                        && fields
                            .iter()
                            .any(|(_, value)| *value == Value::Shown(false))
                    {
                        problem(ProblemKind::CannotHide {
                            piece: piece.name(),
                        });
                    } else if !piece.properties().contains(&property) && !(display && piece.hides())
                    {
                        problem(ProblemKind::NotUsed {
                            property: property.name(),
                            piece: piece.name(),
                        });
                    }
                }
                declarations.extend(fields.into_iter().map(|(field, value)| Declaration {
                    field,
                    value,
                    important,
                }));
            }
            if declarations.is_empty() {
                continue;
            }
            let declarations: Arc<[Declaration]> = Arc::from(declarations);
            for selector in selectors {
                sheet.rules.push(Rule {
                    path: selector.path,
                    states: selector.states,
                    specificity: selector.specificity,
                    declarations: declarations.clone(),
                });
            }
        }
        for (index, rule) in sheet.rules.iter().enumerate() {
            if let Some(piece) = rule.path.last() {
                sheet.by_piece.entry(*piece).or_default().push(index);
            }
        }
        for indices in sheet.by_piece.values_mut() {
            indices.sort_by_key(|index| (sheet.rules[*index].specificity, *index));
        }
        problems.sort_by_key(|problem| (problem.line, problem.column));
        sheet.problems = problems;
        sheet
    }

    /// Whether the file has nothing to say.
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty() && self.palette.is_empty()
    }

    /// The colours `:root` sets, in the file's order.
    pub fn palette(&self) -> &[(PaletteColor, Color)] {
        &self.palette
    }

    /// Whether any rule styles the piece: when none does, there is
    /// nothing to ask.
    pub fn touches(&self, piece: Piece) -> bool {
        self.by_piece.contains_key(&piece)
    }

    /// What the file says of the piece at the end of `path`, inside the
    /// pieces before it, in `states`. As in CSS, a rule with more names
    /// wins over one with fewer, a later one over an earlier one, and
    /// `!important` over everything else.
    pub fn style(&self, path: &[Piece], states: States) -> Declared {
        let mut declared = Declared::default();
        let Some(indices) = path.last().and_then(|piece| self.by_piece.get(piece)) else {
            return declared;
        };
        for important in [false, true] {
            for index in indices {
                let rule = &self.rules[*index];
                if !states.contains(rule.states) || !inside(&rule.path, path) {
                    continue;
                }
                for declaration in rule.declarations.iter() {
                    if declaration.important == important {
                        declared.set(declaration.field, declaration.value.clone());
                    }
                }
            }
        }
        declared
    }
}

/// Whether the pieces a rule names above its last one are around the
/// piece, in their order.
fn inside(wanted: &[Piece], path: &[Piece]) -> bool {
    let (Some((_, wanted)), Some((_, around))) = (wanted.split_last(), path.split_last()) else {
        return false;
    };
    let mut around = around.iter();
    wanted
        .iter()
        .all(|piece| around.any(|candidate| candidate == piece))
}

fn is_root(selector: &str) -> bool {
    selector
        .split(',')
        .any(|one| one.trim().eq_ignore_ascii_case(":root"))
}

fn problem_at(at: SourceLocation, kind: ProblemKind) -> Problem {
    Problem {
        line: at.line + 1,
        column: at.column,
        kind,
    }
}

/// The value without `!important`, and whether it had it.
fn strip_important(text: &str) -> (&str, bool) {
    if let Some(at) = text.rfind('!')
        && text[at + 1..].trim().eq_ignore_ascii_case("important")
    {
        return (text[..at].trim_end(), true);
    }
    (text, false)
}

fn read_color(text: &str) -> Option<Color> {
    let mut input = Parser::new(text);
    let color = value::color(&mut input).ok()?;
    input.is_exhausted().then_some(color)
}

// ---------------------------------------------------------------------
// Selectors

struct Selector {
    path: Vec<Piece>,
    states: States,
    specificity: u32,
}

impl Selector {
    fn piece(&self) -> Piece {
        self.path.last().copied().unwrap_or(Piece::Root)
    }
}

/// The selectors of a rule, as `.tab.active, .sidebar .row:hover`. One
/// that cannot be read is a problem, and the others still count.
fn read_selectors(text: &str, at: SourceLocation, problems: &mut Vec<Problem>) -> Vec<Selector> {
    text.split(',')
        .filter_map(|one| {
            read_selector(one.trim())
                .map_err(|kind| problems.push(problem_at(at, kind)))
                .ok()
        })
        .collect()
}

fn read_selector(text: &str) -> Result<Selector, ProblemKind> {
    if text.eq_ignore_ascii_case(":root") {
        return Ok(Selector {
            path: vec![Piece::Root],
            states: States::NONE,
            specificity: 1,
        });
    }
    let compounds: Vec<&str> = text
        .split(|character: char| character.is_whitespace() || character == '>')
        .filter(|compound| !compound.is_empty())
        .collect();
    if compounds.is_empty() {
        return Err(ProblemKind::Selector {
            text: text.to_owned(),
        });
    }
    let mut path = Vec::new();
    let mut states = States::NONE;
    let mut specificity = 0;
    for (index, compound) in compounds.iter().enumerate() {
        let last = index + 1 == compounds.len();
        let (piece, compound_states, count) = read_compound(compound)?;
        if !last && compound_states != States::NONE {
            let name = States::NAMES
                .iter()
                .find(|(_, state)| compound_states.contains(*state))
                .map_or("", |(name, _)| name);
            return Err(ProblemKind::StateNotLast {
                name: name.to_owned(),
            });
        }
        path.push(piece);
        if last {
            states = compound_states;
        }
        specificity += count;
    }
    Ok(Selector {
        path,
        states,
        specificity,
    })
}

/// One piece with its states, as `.tab.active:hover`, and how many names
/// it has.
fn read_compound(compound: &str) -> Result<(Piece, States, u32), ProblemKind> {
    let selector = || ProblemKind::Selector {
        text: compound.to_owned(),
    };
    if !compound.starts_with(['.', ':']) {
        return Err(selector());
    }
    let mut piece = None;
    let mut states = States::NONE;
    let mut count = 0;
    let mut rest = compound;
    while !rest.is_empty() {
        let marker = rest.chars().next().unwrap_or('.');
        // `::before` and the like are not Keel's.
        let after = &rest[1..];
        let end = after.find(['.', ':']).unwrap_or(after.len());
        let name = &after[..end];
        rest = &after[end..];
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(selector());
        }
        count += 1;
        if let Some(state) = States::from_name(name) {
            states = states | state;
            continue;
        }
        if marker == '.'
            && let Some(found) = Piece::from_class(name)
        {
            if piece.is_some() {
                return Err(selector());
            }
            piece = Some(found);
            continue;
        }
        if let Some((_, since)) = REMOVED
            .iter()
            .find(|(gone, _)| gone.eq_ignore_ascii_case(name))
        {
            return Err(ProblemKind::RemovedPiece {
                name: name.to_owned(),
                since,
            });
        }
        let known = Piece::ALL
            .iter()
            .filter(|piece| **piece != Piece::Root)
            .map(|piece| piece.name())
            .chain(States::NAMES.iter().map(|(name, _)| *name));
        return Err(ProblemKind::UnknownPiece {
            name: name.to_owned(),
            near: nearest(name, known),
        });
    }
    match piece {
        Some(piece) => Ok((piece, states, count)),
        // A state alone, as `.active`: it must say of which piece.
        None => Err(selector()),
    }
}

// ---------------------------------------------------------------------
// Variables

enum VariableError {
    Missing(String),
    Loop(String),
}

impl VariableError {
    fn into_problem(self) -> ProblemKind {
        match self {
            VariableError::Missing(name) => ProblemKind::UnknownVariable { name },
            VariableError::Loop(name) => ProblemKind::VariableLoop { name },
        }
    }
}

/// The value with each `var(--name)` of the file's own variables put in
/// its place. A colour of the palette stays `var(--accent)`: it is the
/// theme's, or the file's, at the moment it is drawn.
fn substitute(
    text: &str,
    variables: &HashMap<String, String>,
    depth: u8,
) -> Result<String, VariableError> {
    let lower = text.to_ascii_lowercase();
    if !lower.contains("var(") {
        return Ok(text.to_owned());
    }
    let mut out = String::new();
    let mut from = 0;
    while let Some(found) = lower[from..].find("var(") {
        let start = from + found;
        let inner = start + 4;
        let close = matching_parenthesis(text, inner)
            .ok_or_else(|| VariableError::Missing(text[inner..].trim().to_owned()))?;
        out.push_str(&text[from..start]);
        let (name, fallback) = match text[inner..close].split_once(',') {
            Some((name, fallback)) => (name.trim(), Some(fallback.trim())),
            None => (text[inner..close].trim(), None),
        };
        if PaletteColor::from_name(name).is_some() {
            out.push_str(&text[start..=close]);
        } else if let Some(value) = variables.get(name).map(String::as_str).or(fallback) {
            if depth >= 8 {
                return Err(VariableError::Loop(name.to_owned()));
            }
            // A loop names the variable the declaration wrote.
            let value = substitute(value, variables, depth + 1).map_err(|error| match error {
                VariableError::Loop(_) if depth == 0 => VariableError::Loop(name.to_owned()),
                other => other,
            })?;
            out.push_str(&value);
        } else {
            return Err(VariableError::Missing(name.to_owned()));
        }
        from = close + 1;
    }
    out.push_str(&text[from..]);
    Ok(out)
}

/// Where the parenthesis open before `from` closes.
fn matching_parenthesis(text: &str, from: usize) -> Option<usize> {
    let mut depth = 0;
    for (at, character) in text[from..].char_indices() {
        match character {
            '(' => depth += 1,
            ')' if depth == 0 => return Some(from + at),
            ')' => depth -= 1,
            _ => {}
        }
    }
    None
}

// ---------------------------------------------------------------------
// The file's rules as written, before Keel reads their names and values

struct RawRule {
    selector: String,
    at: SourceLocation,
    declarations: Vec<RawDeclaration>,
}

struct RawDeclaration {
    name: String,
    value: String,
    at: SourceLocation,
}

fn read_rules(text: &str, problems: &mut Vec<Problem>) -> Vec<RawRule> {
    let mut input = Parser::new(text);
    let mut top = TopLevel {
        problems: Vec::new(),
    };
    let mut rules = Vec::new();
    let mut errors = Vec::new();
    for item in StyleSheetParser::new(&mut input, &mut top) {
        match item {
            Ok(rule) => rules.push(rule),
            Err((error, near, at)) => errors.push(syntax_problem(&error, near, at)),
        }
    }
    problems.extend(top.problems);
    problems.extend(errors);
    rules
}

fn syntax_problem(error: &ParseError<()>, near: &str, at: SourceLocation) -> Problem {
    let near = near.trim();
    let kind = match &error.kind {
        ParseErrorKind::Basic(BasicParseErrorKind::AtRuleInvalid) => ProblemKind::AtRule {
            name: near
                .trim_start_matches('@')
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                .next()
                .unwrap_or_default()
                .to_owned(),
        },
        _ => ProblemKind::Syntax {
            near: near.chars().take(40).collect(),
        },
    };
    problem_at(at, kind)
}

struct TopLevel {
    problems: Vec<Problem>,
}

impl<'i> QualifiedRuleParser<'i> for TopLevel {
    type Prelude = (String, SourceLocation);
    type QualifiedRule = RawRule;
    type Error = ();

    fn parse_prelude(&mut self, input: &mut Parser<'i>) -> Result<Self::Prelude, ParseError<()>> {
        let at = input.current_source_location();
        let start = input.position();
        while input.next_including_whitespace_and_comments().is_ok() {}
        Ok((strip_comments(input.slice_from(start)), at))
    }

    fn parse_block(
        &mut self,
        (selector, at): Self::Prelude,
        _: &ParserState,
        input: &mut Parser<'i>,
    ) -> Result<RawRule, ParseError<()>> {
        let mut body = Body;
        let mut declarations = Vec::new();
        for item in RuleBodyParser::new(input, &mut body) {
            match item {
                Ok(declaration) => declarations.push(declaration),
                Err((error, near, at)) => self.problems.push(syntax_problem(&error, near, at)),
            }
        }
        Ok(RawRule {
            selector,
            at,
            declarations,
        })
    }
}

impl<'i> AtRuleParser<'i> for TopLevel {
    type Prelude = ();
    type AtRule = RawRule;
    type Error = ();
}

/// The text without its comments, which a selector may hold.
fn strip_comments(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = rest[start + 2..]
            .find("*/")
            .map_or("", |end| &rest[start + 2 + end + 2..]);
    }
    out.push_str(rest);
    out.trim().to_owned()
}

struct Body;

impl<'i> DeclarationParser<'i> for Body {
    type Declaration = RawDeclaration;
    type Error = ();

    fn parse_value(
        &mut self,
        name: CowRcStr<'i>,
        input: &mut Parser<'i>,
        start: &ParserState,
    ) -> Result<RawDeclaration, ParseError<()>> {
        let from = input.position();
        while input.next_including_whitespace_and_comments().is_ok() {}
        Ok(RawDeclaration {
            name: name.to_string(),
            value: strip_comments(input.slice_from(from)),
            at: start.source_location(),
        })
    }
}

impl<'i> AtRuleParser<'i> for Body {
    type Prelude = ();
    type AtRule = RawDeclaration;
    type Error = ();
}

impl<'i> QualifiedRuleParser<'i> for Body {
    type Prelude = ();
    type QualifiedRule = RawDeclaration;
    type Error = ();
}

impl<'i> RuleBodyItemParser<'i, RawDeclaration, ()> for Body {
    fn parse_declarations(&self) -> bool {
        true
    }

    fn parse_qualified(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(sheet: &Sheet) -> Vec<(u32, ProblemKind)> {
        sheet
            .problems
            .iter()
            .map(|problem| (problem.line, problem.kind.clone()))
            .collect()
    }

    fn opaque(red: u8, green: u8, blue: u8) -> Color {
        Color::Rgba(Rgba {
            red: f32::from(red) / 255.,
            green: f32::from(green) / 255.,
            blue: f32::from(blue) / 255.,
            alpha: 1.,
        })
    }

    #[test]
    fn a_good_file_has_no_problems() {
        let sheet = Sheet::parse(
            "/* Il mio stile */\n\
             :root {\n  --accent: #5b8cff;\n  --window-background: rgb(11, 16, 32);\n  font-family: \"Inter\", sans-serif;\n}\n\
             .editor { font-family: \"JetBrains Mono\"; font-size: 15px; }\n",
        );
        assert_eq!(kinds(&sheet), []);
        assert_eq!(
            sheet.palette(),
            [
                (PaletteColor::Accent, opaque(0x5b, 0x8c, 0xff)),
                (PaletteColor::WindowBackground, opaque(11, 16, 32)),
            ]
        );
        let root = sheet.style(&[Piece::Root], States::NONE);
        assert_eq!(
            root.families().map(|families| families.to_vec()),
            Some(vec![Arc::from("Inter"), Arc::from("sans-serif")])
        );
        let editor = sheet.style(&[Piece::Window, Piece::Editor], States::NONE);
        assert_eq!(editor.length(Field::FontSize), Some(15.));
        assert!(sheet.touches(Piece::Editor));
        assert!(!sheet.touches(Piece::Tab));
    }

    #[test]
    fn every_problem_says_its_line_and_the_rest_counts() {
        let sheet = Sheet::parse(
            ".editor { font-size: 15px; }\n\
             .tabz { height: 28px; }\n\
             .editor { font-sise: 15px; }\n\
             .editor { font-size: big; }\n\
             .editor { font-size 15px; }\n\
             @media (prefers-color-scheme: dark) { .editor { font-size: 9px; } }\n\
             .tab.active .row { height: 10px; }\n\
             .editor { --mine: 4px; }\n\
             .editor { font-size: var(--nothing); }\n\
             .editor { display: none; }\n\
             div { color: red; }\n\
             .active { color: red; }\n\
             .editor { font-family: Menlo; }\n",
        );
        assert_eq!(
            kinds(&sheet),
            [
                (
                    2,
                    ProblemKind::UnknownPiece {
                        name: "tabz".into(),
                        near: Some("tabs")
                    }
                ),
                (
                    3,
                    ProblemKind::UnknownProperty {
                        name: "font-sise".into(),
                        near: Some("font-size")
                    }
                ),
                (
                    4,
                    ProblemKind::BadValue {
                        property: "font-size",
                        expected: Expected::Length
                    }
                ),
                (
                    5,
                    ProblemKind::Syntax {
                        near: "font-size 15px;".into()
                    }
                ),
                (
                    6,
                    ProblemKind::AtRule {
                        name: "media".into()
                    }
                ),
                (
                    7,
                    ProblemKind::StateNotLast {
                        name: "active".into()
                    }
                ),
                (
                    8,
                    ProblemKind::VariableOutsideRoot {
                        name: "--mine".into()
                    }
                ),
                (
                    9,
                    ProblemKind::UnknownVariable {
                        name: "--nothing".into()
                    }
                ),
                (10, ProblemKind::CannotHide { piece: "editor" }),
                (11, ProblemKind::Selector { text: "div".into() }),
                (
                    12,
                    ProblemKind::Selector {
                        text: ".active".into()
                    }
                ),
            ]
        );
        // The good lines count, the latest last.
        let editor = sheet.style(&[Piece::Editor], States::NONE);
        assert_eq!(editor.length(Field::FontSize), Some(15.));
        assert!(editor.families().is_some());
    }

    #[test]
    fn the_stronger_rule_wins_as_in_css() {
        let sheet = Sheet::parse(
            ".tab.active { height: 30px; }\n\
             .tab { height: 28px; color: #ffffff; }\n\
             .tabs .tab { color: #000000; }\n\
             .tab:hover { color: #ff0000 !important; }\n\
             .tab { color: #00ff00; }\n",
        );
        let tab = |path: &[Piece], states| sheet.style(path, states);
        // Plain: the later of two equal rules.
        assert_eq!(
            tab(&[Piece::Tab], States::NONE).color(Field::Color),
            Some(opaque(0, 255, 0))
        );
        assert_eq!(
            tab(&[Piece::Tab], States::NONE).length(Field::Height),
            Some(28.)
        );
        // More names win, wherever they are in the file.
        assert_eq!(
            tab(&[Piece::Tabs, Piece::Tab], States::NONE).color(Field::Color),
            Some(opaque(0, 0, 0))
        );
        assert_eq!(
            tab(&[Piece::Tab], States::ACTIVE).length(Field::Height),
            Some(30.)
        );
        // `!important` above all.
        assert_eq!(
            tab(&[Piece::Tabs, Piece::Tab], States::HOVER | States::ACTIVE).color(Field::Color),
            Some(opaque(255, 0, 0))
        );
        // A rule for a piece inside another needs that one around.
        let nested = Sheet::parse(".sidebar .git .row { height: 20px; }");
        assert_eq!(
            nested
                .style(&[Piece::Sidebar, Piece::Git, Piece::Row], States::NONE)
                .length(Field::Height),
            Some(20.)
        );
        assert!(
            nested
                .style(&[Piece::Sidebar, Piece::Explorer, Piece::Row], States::NONE)
                .is_empty()
        );
        assert!(
            nested
                .style(&[Piece::Git, Piece::Sidebar, Piece::Row], States::NONE)
                .is_empty()
        );
    }

    #[test]
    fn variables_and_the_palette() {
        let sheet = Sheet::parse(
            ":root {\n  --line: var(--accent);\n  --tall: 30px;\n  --hover: var(--accent);\n}\n\
             .tab.active { border-bottom: 2px solid var(--line); height: var(--tall); }\n\
             .tab { height: var(--short, 26px); }\n\
             :root { --a: var(--b); --b: var(--a); }\n\
             .tab { height: var(--a); }\n",
        );
        // Tabs take these from the second phase on.
        let problems: Vec<_> = kinds(&sheet)
            .into_iter()
            .filter(|(_, kind)| !matches!(kind, ProblemKind::NotUsed { .. }))
            .collect();
        assert_eq!(
            problems,
            [(9, ProblemKind::VariableLoop { name: "--a".into() })]
        );
        assert_eq!(
            sheet.palette(),
            [(PaletteColor::Hover, Color::Palette(PaletteColor::Accent))]
        );
        let active = sheet.style(&[Piece::Tab], States::ACTIVE);
        assert_eq!(active.length(Field::BorderBottom), Some(2.));
        assert_eq!(
            active.color(Field::BorderColor),
            Some(Color::Palette(PaletteColor::Accent))
        );
        assert_eq!(active.length(Field::Height), Some(30.));
        assert_eq!(
            sheet
                .style(&[Piece::Tab], States::NONE)
                .length(Field::Height),
            Some(26.)
        );
    }

    /// docs/STILE.md names every piece, state, property and colour.
    #[test]
    fn the_page_of_the_names_has_them_all() {
        let page = include_str!("../../../docs/STILE.md");
        let mut missing = Vec::new();
        for piece in Piece::ALL {
            let name = match piece {
                Piece::Root => ":root".to_owned(),
                _ => format!(".{}", piece.name()),
            };
            if !page.contains(&format!("`{name}`")) {
                missing.push(name);
            }
        }
        for (state, _) in States::NAMES {
            if !page.contains(&format!("`.{state}`")) && !page.contains(&format!("`:{state}`")) {
                missing.push(state.to_owned());
            }
        }
        for property in Property::ALL {
            if !page.contains(&format!("`{}", property.name())) {
                missing.push(property.name().to_owned());
            }
        }
        for color in PaletteColor::ALL {
            if !page.contains(&format!("`{}`", color.name())) {
                missing.push(color.name().to_owned());
            }
        }
        assert!(missing.is_empty(), "{missing:?}");
    }

    /// The style the snapshots draw with: every piece of the second phase
    /// takes what it says, so nothing in it is a problem.
    #[test]
    fn the_test_style_has_no_problems() {
        let sheet = Sheet::parse(include_str!("../../../fixtures/style/far-from-keel.css"));
        assert_eq!(kinds(&sheet), []);
        assert!(sheet.touches(Piece::Tab) && sheet.touches(Piece::Row));
    }

    #[test]
    fn odd_files_never_stop_the_reading() {
        for text in [
            "",
            "}}}",
            ".tab {",
            ".tab { height: 28px",
            "/* only a comment",
            ":root { --accent: ; }",
            ".tab { height: 28px; } garbage",
            ".tab::before { color: red; }",
            ".tab, , .editor { font-size: 3px; }",
            "@import url(\"other.css\");",
        ] {
            let _ = Sheet::parse(text);
        }
        let sheet = Sheet::parse(".tab { height: 28px");
        assert_eq!(
            sheet
                .style(&[Piece::Tab], States::NONE)
                .length(Field::Height),
            Some(28.)
        );
        let comment = Sheet::parse(".editor /* code */ { font-size: 13px /* small */; }");
        assert_eq!(kinds(&comment), []);
        assert_eq!(
            comment
                .style(&[Piece::Editor], States::NONE)
                .length(Field::FontSize),
            Some(13.)
        );
    }
}
