//! The user's `style.css`, for every window: read before the first window
//! shows, read again when it is saved or changed elsewhere, off with "Use
//! My Style" or for a start with ⌥ held. Its colours and fonts go on top of
//! the theme's, as the last step of applying a theme, so the file always
//! wins; its pieces' looks go on the pieces as they are drawn.

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::SystemTime;

use gpui::{
    AbsoluteLength, App, BoxShadow, CornersRefinement, FontStyle, FontWeight, Global, Hsla,
    SharedString, StyleRefinement, Styled, point, px, relative,
};
use gpui_component::{ActiveTheme as _, Colorize as _, Theme};
use style::{
    Color, Expected, Field, LineHeight, PaletteColor, Piece, Problem, ProblemKind, Sheet, States,
    Transform, Value,
};

use crate::i18n::UiLanguage;

/// "Use My Style", on by default.
pub(crate) const ENABLED_SETTING: &str = "keel.style.enabled";

/// The style of every window.
pub(crate) struct UserStyle {
    path: PathBuf,
    sheet: Arc<Sheet>,
    enabled: bool,
    /// Keel started with ⌥ held: without the style until the file is saved.
    skipped: bool,
    /// When the file last changed, as it was read.
    read_at: Option<SystemTime>,
    /// The interface's and the code's fonts before the file changed them,
    /// to put back when it stops changing them.
    base_fonts: (SharedString, SharedString),
}

impl Global for UserStyle {}

/// Reads the file at the start, before any window shows.
pub(crate) fn init(path: PathBuf, enabled: bool, skipped: bool, cx: &mut App) {
    let theme = Theme::global(cx);
    let base_fonts = (theme.font_family.clone(), theme.mono_font_family.clone());
    let (sheet, read_at) = read(&path);
    cx.set_global(UserStyle {
        path,
        sheet,
        enabled,
        skipped,
        read_at,
        base_fonts,
    });
}

fn read(path: &Path) -> (Arc<Sheet>, Option<SystemTime>) {
    match std::fs::read_to_string(path) {
        Ok(text) => (Arc::new(Sheet::parse(&text)), modified(path)),
        Err(_) => (Arc::new(Sheet::default()), None),
    }
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
}

/// The file's path, once the style is set up.
pub(crate) fn path(cx: &App) -> Option<PathBuf> {
    cx.try_global::<UserStyle>().map(|style| style.path.clone())
}

/// The style in use: none when it is off, or skipped at the start.
pub(crate) fn active(cx: &App) -> Option<Arc<Sheet>> {
    let style = cx.try_global::<UserStyle>()?;
    (style.enabled && !style.skipped && !style.sheet.is_empty()).then(|| style.sheet.clone())
}

/// What the file says of the piece at the end of `path`, in `states`;
/// nothing when the style is not in use.
pub(crate) fn of(path: &[Piece], states: States, cx: &App) -> style::Declared {
    let Some(style) = cx.try_global::<UserStyle>() else {
        return style::Declared::default();
    };
    if !style.enabled || style.skipped {
        return style::Declared::default();
    }
    style.sheet.style(path, states)
}

/// The file's look for the piece at the end of `path`, in `states`, as
/// GPUI takes it, its colours resolved: none when the file says nothing
/// of it. Keel's own properties (`display`, `floating`, `side`,
/// `text-transform`) are asked apart.
pub(crate) fn refinement(path: &[Piece], states: States, cx: &App) -> Option<StyleRefinement> {
    let declared = of(path, states, cx);
    (!declared.is_empty()).then(|| to_refinement(&declared, cx))
}

/// The look of the piece under the pointer, when the file says more of it
/// with `:hover` than without.
pub(crate) fn hover_refinement(
    path: &[Piece],
    states: States,
    cx: &App,
) -> Option<StyleRefinement> {
    let hovered = of(path, states | States::HOVER, cx);
    if hovered.is_empty() || hovered == of(path, states, cx) {
        return None;
    }
    Some(to_refinement(&hovered, cx))
}

/// Whether the file hides the piece (`display: none`). Only a piece that
/// may go: the editor, the Settings and the palette always stay.
pub(crate) fn hidden(path: &[Piece], cx: &App) -> bool {
    path.last().is_some_and(|piece| piece.can_hide())
        && of(path, States::NONE, cx).get(Field::Display) == Some(&Value::Shown(false))
}

/// The first of the piece's fonts that the Mac has, when the file names
/// some.
pub(crate) fn font_family(path: &[Piece], cx: &App) -> Option<SharedString> {
    let declared = of(path, States::NONE, cx);
    let base = cx.try_global::<UserStyle>()?.base_fonts.clone();
    pick_family(declared.families()?, || installed_fonts(cx), &base)
}

/// Whether a panel touches the window's edge in the floating style:
/// `floating: off`.
pub(crate) fn attached(piece: Piece, cx: &App) -> bool {
    of(&[piece], States::NONE, cx).get(Field::Floating) == Some(&Value::Floating(false))
}

/// Whether the sidebar is on the right and Claude on the left: `.sidebar
/// { side: right }`, or `.claude { side: left }`.
pub(crate) fn sides_swapped(cx: &App) -> bool {
    let side = |piece| match of(&[piece], States::NONE, cx).get(Field::Side) {
        Some(Value::Side(side)) => Some(*side),
        _ => None,
    };
    side(Piece::Sidebar) == Some(style::Side::Right)
        || side(Piece::Claude) == Some(style::Side::Left)
}

/// How the piece writes its text: as the file says, else as Keel does.
pub(crate) fn transform(path: &[Piece], cx: &App) -> Option<Transform> {
    match of(path, States::NONE, cx).get(Field::TextTransform)? {
        Value::Transform(transform) => Some(*transform),
        _ => None,
    }
}

fn to_refinement(declared: &style::Declared, cx: &App) -> StyleRefinement {
    let theme = cx.theme();
    let base = cx
        .try_global::<UserStyle>()
        .map(|style| style.base_fonts.clone())
        .unwrap_or_default();
    let mut style = StyleRefinement::default();
    let length = |points: f32| -> AbsoluteLength { px(points).into() };
    for (field, value) in declared.iter() {
        match (field, value) {
            (Field::Color, Value::Color(color)) => style.text.color = Some(hsla(*color, theme)),
            (Field::Background, Value::Color(color)) => {
                style.background = Some(hsla(*color, theme).into())
            }
            (Field::BorderColor, Value::Color(color)) => {
                style.border_color = Some(hsla(*color, theme))
            }
            (Field::BorderTop, Value::Length(width)) => {
                style.border_widths.top = Some(length(*width))
            }
            (Field::BorderRight, Value::Length(width)) => {
                style.border_widths.right = Some(length(*width))
            }
            (Field::BorderBottom, Value::Length(width)) => {
                style.border_widths.bottom = Some(length(*width))
            }
            (Field::BorderLeft, Value::Length(width)) => {
                style.border_widths.left = Some(length(*width))
            }
            (Field::BorderRadius, Value::Length(radius)) => {
                let radius = Some(length(*radius));
                style.corner_radii = CornersRefinement {
                    top_left: radius,
                    top_right: radius,
                    bottom_right: radius,
                    bottom_left: radius,
                };
            }
            (Field::Shadow, Value::Shadows(shadows)) => {
                style.box_shadow = Some(
                    shadows
                        .iter()
                        .map(|shadow| BoxShadow {
                            color: hsla(shadow.color, theme),
                            offset: point(px(shadow.x), px(shadow.y)),
                            blur_radius: px(shadow.blur),
                            spread_radius: px(shadow.spread),
                            inset: false,
                        })
                        .collect(),
                )
            }
            (Field::Opacity, Value::Opacity(opacity)) => style.opacity = Some(*opacity),
            (Field::Height, Value::Length(height)) => style.size.height = Some(px(*height).into()),
            (Field::MinHeight, Value::Length(height)) => {
                style.min_size.height = Some(px(*height).into())
            }
            (Field::MaxHeight, Value::Length(height)) => {
                style.max_size.height = Some(px(*height).into())
            }
            (Field::Width, Value::Length(width)) => style.size.width = Some(px(*width).into()),
            (Field::MinWidth, Value::Length(width)) => {
                style.min_size.width = Some(px(*width).into())
            }
            (Field::MaxWidth, Value::Length(width)) => {
                style.max_size.width = Some(px(*width).into())
            }
            (Field::PaddingTop, Value::Length(padding)) => {
                style.padding.top = Some(px(*padding).into())
            }
            (Field::PaddingRight, Value::Length(padding)) => {
                style.padding.right = Some(px(*padding).into())
            }
            (Field::PaddingBottom, Value::Length(padding)) => {
                style.padding.bottom = Some(px(*padding).into())
            }
            (Field::PaddingLeft, Value::Length(padding)) => {
                style.padding.left = Some(px(*padding).into())
            }
            (Field::Gap, Value::Length(gap)) => {
                style.gap.width = Some(px(*gap).into());
                style.gap.height = Some(px(*gap).into());
            }
            (Field::FontFamily, Value::Families(families)) => {
                if let Some(family) = pick_family(families, || installed_fonts(cx), &base) {
                    style.text.font_family = Some(family);
                }
            }
            (Field::FontSize, Value::Length(size)) => style.text.font_size = Some(length(*size)),
            (Field::FontWeight, Value::Weight(weight)) => {
                style.text.font_weight = Some(FontWeight(f32::from(*weight)))
            }
            (Field::FontStyle, Value::Italic(italic)) => {
                style.text.font_style = Some(if *italic {
                    FontStyle::Italic
                } else {
                    FontStyle::Normal
                })
            }
            (Field::LineHeight, Value::LineHeight(height)) => {
                style.text.line_height = Some(match height {
                    LineHeight::Times(times) => relative(*times),
                    LineHeight::Points(points) => px(*points).into(),
                })
            }
            _ => {}
        }
    }
    style
}

/// Only what the file says of the text, for the text inside a piece whose
/// box takes the rest.
pub(crate) fn text_part(refinement: Option<&StyleRefinement>) -> Option<StyleRefinement> {
    refinement.map(|refinement| StyleRefinement {
        text: refinement.text.clone(),
        ..StyleRefinement::default()
    })
}

/// Keel's own look of a piece with the file's on top: the file wins where
/// it says something, Keel stays everywhere else.
pub(crate) trait Restyle: Styled + Sized {
    fn restyle(mut self, refinement: Option<&StyleRefinement>) -> Self {
        if let Some(refinement) = refinement {
            gpui::Refineable::refine(self.style(), refinement);
        }
        self
    }
}

impl<E: Styled> Restyle for E {}

/// The problems of the file as read, whether it is in use or not.
pub(crate) fn problems(cx: &App) -> Vec<Problem> {
    cx.try_global::<UserStyle>()
        .map(|style| style.sheet.problems.clone())
        .unwrap_or_default()
}

/// Whether Keel started without the style, ⌥ held.
pub(crate) fn skipped(cx: &App) -> bool {
    cx.try_global::<UserStyle>()
        .is_some_and(|style| style.skipped)
}

/// Reads the file again after it was saved: it applies even after a start
/// with ⌥, as saving it says it is mended.
pub(crate) fn reload(cx: &mut App) {
    if !cx.has_global::<UserStyle>() {
        return;
    }
    let style = cx.global_mut::<UserStyle>();
    let (sheet, read_at) = read(&style.path);
    style.sheet = sheet;
    style.read_at = read_at;
    style.skipped = false;
}

/// Reads the file again if it changed since it was read, as after a save
/// in another app. Whether it did.
pub(crate) fn reload_if_changed(cx: &mut App) -> bool {
    let Some(style) = cx.try_global::<UserStyle>() else {
        return false;
    };
    if modified(&style.path) == style.read_at {
        return false;
    }
    reload(cx);
    true
}

/// "Use My Style" switched. Whether it changed.
pub(crate) fn set_enabled(enabled: bool, cx: &mut App) -> bool {
    if !cx.has_global::<UserStyle>() {
        return false;
    }
    let style = cx.global_mut::<UserStyle>();
    let changed = style.enabled != enabled;
    style.enabled = enabled;
    changed
}

/// The file's colours and fonts on top of the theme's: the last step of
/// applying a theme.
pub(crate) fn apply_to_theme(cx: &mut App) {
    let Some(style) = cx.try_global::<UserStyle>() else {
        return;
    };
    let base_fonts = style.base_fonts.clone();
    let sheet = active(cx);
    let family = |piece| {
        let families = sheet.as_ref()?.style(&[piece], States::NONE);
        pick_family(families.families()?, || installed_fonts(cx), &base_fonts)
    };
    let fonts = (
        family(Piece::Root).unwrap_or(base_fonts.0.clone()),
        family(Piece::Editor).unwrap_or(base_fonts.1.clone()),
    );
    // The line numbers: their colour, the current line's, the margin's.
    let gutter = |states| {
        sheet
            .as_ref()
            .map(|sheet| sheet.style(&[Piece::Editor, Piece::Gutter], states))
            .unwrap_or_default()
    };
    let (numbers, current) = (gutter(States::NONE), gutter(States::ACTIVE));
    let gutter_colors = (
        numbers.color(Field::Color),
        current.color(Field::Color),
        numbers.color(Field::Background),
    );
    let theme = Theme::global(cx);
    let palette = sheet.as_ref().map_or(&[][..], |sheet| sheet.palette());
    if palette.is_empty()
        && gutter_colors == (None, None, None)
        && (&theme.font_family, &theme.mono_font_family) == (&fonts.0, &fonts.1)
    {
        return;
    }
    let palette = palette.to_vec();
    Theme::update(cx, |theme| {
        theme.font_family = fonts.0;
        theme.mono_font_family = fonts.1;
        for (name, color) in palette {
            let value = hsla(color, theme);
            set_palette(theme, name, value);
        }
        if gutter_colors != (None, None, None) {
            let mut code = (*theme.highlight_theme).clone();
            let (number, active, background) = gutter_colors;
            if let Some(color) = number {
                code.style.editor_line_number = Some(hsla(color, theme));
            }
            if let Some(color) = active {
                code.style.editor_active_line_number = Some(hsla(color, theme));
            }
            if let Some(color) = background {
                code.style.editor_gutter_background = Some(hsla(color, theme));
            }
            theme.highlight_theme = Arc::new(code);
        }
    });
}

/// The fonts the Mac has, read once: listing them takes a tenth of a
/// second, and only a file that names fonts asks.
fn installed_fonts(cx: &App) -> &'static [String] {
    static FONTS: OnceLock<Vec<String>> = OnceLock::new();
    FONTS.get_or_init(|| cx.text_system().all_font_names())
}

/// The first of the file's fonts that the Mac has. GPUI cannot draw with a
/// font that is missing, so a name that is not there is passed over, and
/// none at all keeps the font of before. `system-ui` is the interface's
/// font of before, the Mac's own; `monospace` the code's font of before.
fn pick_family<'a>(
    families: &[Arc<str>],
    installed: impl Fn() -> &'a [String],
    base: &(SharedString, SharedString),
) -> Option<SharedString> {
    families
        .iter()
        .find_map(|family| match family.to_ascii_lowercase().as_str() {
            // The interface's font of before is the Mac's own; naming it
            // spares GPUI listing every font, a tenth of a second.
            "system-ui" | "sans-serif" | "-apple-system" | "ui-sans-serif" => Some(base.0.clone()),
            "monospace" | "ui-monospace" => Some(base.1.clone()),
            // Only a font named is looked for among the Mac's, once.
            _ => installed()
                .iter()
                .find(|name| name.eq_ignore_ascii_case(family))
                .map(|name| SharedString::from(name.clone())),
        })
}

/// What the file asks of fonts that the Mac does not have, for the Output.
pub(crate) fn font_problems(language: UiLanguage, cx: &App) -> Vec<String> {
    let Some(sheet) = active(cx) else {
        return Vec::new();
    };
    let base = cx
        .try_global::<UserStyle>()
        .map(|style| style.base_fonts.clone())
        .unwrap_or_default();
    [(Piece::Root, ":root"), (Piece::Editor, ".editor")]
        .into_iter()
        .filter_map(|(piece, name)| {
            let declared = sheet.style(&[piece], States::NONE);
            let families = declared.families()?;
            if pick_family(families, || installed_fonts(cx), &base).is_some() {
                return None;
            }
            let list = families
                .iter()
                .map(|family| format!("«{family}»"))
                .collect::<Vec<_>>()
                .join(", ");
            Some(match language {
                UiLanguage::Italian => format!(
                    "style.css: nessun carattere di {name} è su questo Mac ({list}); resta quello di prima"
                ),
                UiLanguage::English => format!(
                    "style.css: no font of {name} is on this Mac ({list}); the one of before stays"
                ),
            })
        })
        .collect()
}

/// A colour of the file as GPUI draws it; a colour of the palette is the
/// theme's at this moment, with the file's palette on it.
pub(crate) fn hsla(color: Color, theme: &Theme) -> Hsla {
    match color {
        Color::Rgba(rgba) => gpui::Rgba {
            r: rgba.red,
            g: rgba.green,
            b: rgba.blue,
            a: rgba.alpha,
        }
        .into(),
        Color::Palette(name) => palette_value(theme, name),
    }
}

fn palette_value(theme: &Theme, name: PaletteColor) -> Hsla {
    match name {
        PaletteColor::WindowBackground => theme.title_bar,
        PaletteColor::PanelBackground => theme.sidebar,
        PaletteColor::EditorBackground => theme.background,
        PaletteColor::Text => theme.foreground,
        PaletteColor::MutedText => theme.muted_foreground,
        PaletteColor::Border => theme.border,
        PaletteColor::Accent => theme.primary,
        PaletteColor::Selected => theme.list_active,
        PaletteColor::Hover => theme.secondary_hover,
        PaletteColor::TextSelection => theme.selection,
        PaletteColor::Caret => theme.caret,
        PaletteColor::Danger => theme.danger,
        PaletteColor::Warning => theme.warning,
        PaletteColor::Success => theme.success,
        PaletteColor::Info => theme.info,
    }
}

/// A colour of the palette, wherever Keel and its controls use it.
fn set_palette(theme: &mut Theme, name: PaletteColor, value: Hsla) {
    let dark = theme.is_dark();
    // Under the pointer and pressed: a step brighter on dark, darker on light.
    let step = |amount: f32| {
        if dark {
            value.lighten(amount)
        } else {
            value.darken(amount)
        }
    };
    match name {
        PaletteColor::WindowBackground => theme.title_bar = value,
        PaletteColor::PanelBackground => theme.sidebar = value,
        // The code's editor draws its own background, from the theme of the
        // code's colours.
        PaletteColor::EditorBackground => {
            theme.background = value;
            let mut code = (*theme.highlight_theme).clone();
            code.style.editor_background = Some(value);
            if code.style.editor_gutter_background.is_some() {
                code.style.editor_gutter_background = Some(value);
            }
            theme.highlight_theme = Arc::new(code);
        }
        PaletteColor::Text => {
            theme.foreground = value;
            theme.sidebar_foreground = value;
            theme.popover_foreground = value;
            let mut code = (*theme.highlight_theme).clone();
            code.style.editor_foreground = Some(value);
            theme.highlight_theme = Arc::new(code);
        }
        PaletteColor::MutedText => theme.muted_foreground = value,
        PaletteColor::Border => {
            theme.border = value;
            theme.sidebar_border = value;
            theme.title_bar_border = value;
            theme.status_bar_border = value;
            theme.input = value;
        }
        PaletteColor::Accent => {
            theme.primary = value;
            theme.primary_hover = step(0.08);
            theme.primary_active = step(0.16);
            theme.button_primary = value;
            theme.button_primary_hover = step(0.08);
            theme.button_primary_active = step(0.16);
            theme.ring = value;
            theme.link = value;
            theme.link_hover = step(0.08);
            theme.link_active = step(0.16);
            theme.sidebar_primary = value;
            theme.progress_bar = value;
            theme.list_active_border = value;
        }
        PaletteColor::Selected => theme.list_active = value,
        PaletteColor::Hover => {
            theme.secondary_hover = value;
            theme.list_hover = value;
            theme.accent = value;
        }
        PaletteColor::TextSelection => theme.selection = value,
        PaletteColor::Caret => theme.caret = value,
        PaletteColor::Danger => theme.danger = value,
        PaletteColor::Warning => theme.warning = value,
        PaletteColor::Success => theme.success = value,
        PaletteColor::Info => theme.info = value,
    }
}

/// The file written for "Open My Style" when there is none: what it does
/// and examples to take, all in comments, so it changes nothing yet.
pub(crate) fn template(language: UiLanguage) -> &'static str {
    match language {
        UiLanguage::Italian => TEMPLATE_IT,
        UiLanguage::English => TEMPLATE_EN,
    }
}

const TEMPLATE_IT: &str = "/* Il tuo stile di Keel.
 *
 * Questo file cambia l'aspetto di Keel e vince sempre: viene dopo i valori
 * di Keel e del tema, e gli aggiornamenti non lo toccano.
 * - Si applica appena lo salvi.
 * - Un errore indica la sua riga nell'Output (pannello in basso, «Keel»),
 *   e il resto del file vale lo stesso.
 * - «Usa il mio stile», in Impostazioni › Interfaccia, lo spegne.
 * - Avviando Keel con ⌥ premuto, Keel parte senza.
 *
 * Tutti i nomi, con quello che fanno:
 * https://github.com/Manuel-Mezzanotte/Keel/blob/develop/docs/STILE.md
 *
 * Togli i commenti alle parti che vuoi usare. */

/* I colori di tutta la finestra, e il carattere dell'interfaccia.
:root {
  --accent: #5b8cff;
  --window-background: #0b1020;
  --panel-background: #111a2e;
  --editor-background: #0c1220;
  --text: #e6e9ef;
  --muted-text: #9aa3b5;
  --border: #23304a;
  --selected: #1d2a45;
  --hover: #18233a;
  --text-selection: #2a4a8a;
  --caret: #5b8cff;
  --danger: #f05d5d;
  --warning: #e8a33d;
  --success: #3fb97e;
  --info: #5b8cff;
  font-family: \"SF Pro Text\";
}
*/

/* Il carattere del codice: nell'editor, nelle differenze e dove Keel
   mostra del codice.
.editor {
  font-family: \"JetBrains Mono\", Menlo;
  font-size: 14px;
}
*/
";

const TEMPLATE_EN: &str = "/* Your Keel style.
 *
 * This file changes how Keel looks, and it always wins: it comes after
 * Keel's values and the theme's, and updates never touch it.
 * - It applies as soon as you save it.
 * - A mistake names its line in the Output (bottom panel, \"Keel\"), and
 *   the rest of the file still counts.
 * - \"Use My Style\", in Settings › Interface, turns it off.
 * - Starting Keel with ⌥ held, Keel starts without it.
 *
 * Every name and what it does (in Italian):
 * https://github.com/Manuel-Mezzanotte/Keel/blob/develop/docs/STILE.md
 *
 * Take the comments away from the parts you want. */

/* The colours of the whole window, and the interface's font.
:root {
  --accent: #5b8cff;
  --window-background: #0b1020;
  --panel-background: #111a2e;
  --editor-background: #0c1220;
  --text: #e6e9ef;
  --muted-text: #9aa3b5;
  --border: #23304a;
  --selected: #1d2a45;
  --hover: #18233a;
  --text-selection: #2a4a8a;
  --caret: #5b8cff;
  --danger: #f05d5d;
  --warning: #e8a33d;
  --success: #3fb97e;
  --info: #5b8cff;
  font-family: \"SF Pro Text\";
}
*/

/* The code's font: in the editor, in the differences and wherever Keel
   shows code.
.editor {
  font-family: \"JetBrains Mono\", Menlo;
  font-size: 14px;
}
*/
";

/// A problem of the file as the Output writes it: `style.css, line 3: …`.
pub(crate) fn problem_text(problem: &Problem, language: UiLanguage) -> String {
    let italian = language == UiLanguage::Italian;
    let pick = |it: String, en: String| if italian { it } else { en };
    let near = |name: Option<&str>, dot: &str| {
        name.map(|name| {
            if italian {
                format!(" (forse {dot}{name}?)")
            } else {
                format!(" (did you mean {dot}{name}?)")
            }
        })
        .unwrap_or_default()
    };
    let what = match &problem.kind {
        ProblemKind::Syntax { near } => pick(
            format!("non riesco a leggere «{near}»"),
            format!("cannot read \"{near}\""),
        ),
        ProblemKind::AtRule { name } => pick(
            format!("@{name} non vale nello stile di Keel"),
            format!("@{name} does not apply in Keel's style"),
        ),
        ProblemKind::Selector { text } => pick(
            format!(
                "«{text}» non è un pezzo di Keel: i pezzi si scrivono come .tab o .sidebar .row"
            ),
            format!(
                "\"{text}\" is not a piece of Keel: pieces are written as .tab or .sidebar .row"
            ),
        ),
        ProblemKind::UnknownPiece { name, near: guess } => pick(
            format!(
                "non c'è un pezzo che si chiama .{name}{}",
                near(*guess, ".")
            ),
            format!("there is no piece called .{name}{}", near(*guess, ".")),
        ),
        ProblemKind::RemovedPiece { name, since } => pick(
            format!(".{name} non c'è più da Keel {since}: questa regola non vale"),
            format!(".{name} is gone since Keel {since}: this rule does nothing"),
        ),
        ProblemKind::StateNotLast { name } => pick(
            format!("lo stato .{name} va sull'ultimo pezzo del selettore"),
            format!("the state .{name} goes on the selector's last piece"),
        ),
        ProblemKind::UnknownProperty { name, near: guess } => pick(
            format!("Keel non conosce la proprietà {name}{}", near(*guess, "")),
            format!("Keel does not know the property {name}{}", near(*guess, "")),
        ),
        ProblemKind::NotUsed { property, piece } => pick(
            format!(".{piece} non usa {property}"),
            format!(".{piece} does not use {property}"),
        ),
        ProblemKind::BadValue { property, expected } => pick(
            format!("{property} vuole {}", expected_text(*expected, true)),
            format!("{property} takes {}", expected_text(*expected, false)),
        ),
        ProblemKind::UnknownVariable { name } => pick(
            format!("non c'è la variabile {name}: le variabili si scrivono in :root"),
            format!("there is no variable {name}: variables are written in :root"),
        ),
        ProblemKind::VariableLoop { name } => pick(
            format!("la variabile {name} torna su se stessa"),
            format!("the variable {name} leads back to itself"),
        ),
        ProblemKind::VariableOutsideRoot { name } => pick(
            format!("la variabile {name} va scritta in :root"),
            format!("the variable {name} goes in :root"),
        ),
        ProblemKind::CannotHide { piece } => pick(
            format!(".{piece} non si può nascondere"),
            format!(".{piece} cannot be hidden"),
        ),
    };
    pick(
        format!("style.css, riga {}: {what}", problem.line),
        format!("style.css, line {}: {what}", problem.line),
    )
}

fn expected_text(expected: Expected, italian: bool) -> &'static str {
    let (it, en) = match expected {
        Expected::Color => (
            "un colore, come #5b8cff, rgb(…) o var(--accent)",
            "a colour, as #5b8cff, rgb(…) or var(--accent)",
        ),
        Expected::Length => ("una misura in px, come 28px", "a length in px, as 28px"),
        Expected::Lengths => ("da una a quattro misure in px", "one to four lengths in px"),
        Expected::Border => (
            "una larghezza, solid o none e un colore, come 2px solid #5b8cff",
            "a width, solid or none and a colour, as 2px solid #5b8cff",
        ),
        Expected::Shadow => (
            "none, o spostamenti, sfocatura e colore, come 0 4px 12px rgba(0, 0, 0, 0.3)",
            "none, or offsets, blur and a colour, as 0 4px 12px rgba(0, 0, 0, 0.3)",
        ),
        Expected::Opacity => (
            "un numero da 0 a 1, o una percentuale",
            "a number from 0 to 1, or a percentage",
        ),
        Expected::Family => (
            "dei nomi di caratteri, come \"JetBrains Mono\", Menlo",
            "font names, as \"JetBrains Mono\", Menlo",
        ),
        Expected::Weight => (
            "normal, bold o un numero da 100 a 900",
            "normal, bold or a number from 100 to 900",
        ),
        Expected::FontStyle => ("normal o italic", "normal or italic"),
        Expected::LineHeight => (
            "un numero, come 1.5, o una misura in px",
            "a number, as 1.5, or a length in px",
        ),
        Expected::Transform => (
            "none, uppercase o lowercase",
            "none, uppercase or lowercase",
        ),
        Expected::Display => ("none, per nascondere il pezzo", "none, to hide the piece"),
        Expected::Switch => ("on o off", "on or off"),
        Expected::Side => ("left o right", "left or right"),
    };
    if italian { it } else { en }
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, rgb};

    use super::*;
    use crate::theme::{self, ThemeChoice};

    fn choice(name: &str) -> ThemeChoice {
        ThemeChoice {
            theme: name.to_owned(),
            follow_system: false,
            dark: "Mezzanotte".to_owned(),
            light: "Chiaro".to_owned(),
        }
    }

    #[gpui::test]
    fn the_file_wins_over_the_theme_and_comes_off_cleanly(cx: &mut TestAppContext) {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("style.css");
        std::fs::write(
            &file,
            ":root { --accent: #ff0000; --hover: var(--accent); font-family: \"Avenir\"; }\n\
             .editor { font-family: Menlo; }\n",
        )
        .unwrap();
        cx.update(|cx| {
            gpui_component::init(cx);
            theme::init(cx);
            init(file.clone(), true, false, cx);
            let base = cx.theme().mono_font_family.clone();

            theme::apply(&choice("Mezzanotte"), None, cx);
            let red: Hsla = rgb(0xff0000).into();
            assert_eq!(cx.theme().primary, red);
            assert_eq!(cx.theme().secondary_hover, red);
            // The test's Mac has no fonts: the ones of before stay, and the
            // Output hears why.
            assert_eq!(cx.theme().mono_font_family, base);
            assert_eq!(font_problems(UiLanguage::English, cx).len(), 2);
            // Another theme: the file still wins.
            theme::apply(&choice("Chiaro"), None, cx);
            assert_eq!(cx.theme().primary, red);

            // Off: the theme's colours and the fonts of before.
            assert!(set_enabled(false, cx));
            theme::apply(&choice("Chiaro"), None, cx);
            assert_ne!(cx.theme().primary, red);
            assert_eq!(cx.theme().mono_font_family, base);
            assert!(active(cx).is_none());
            assert!(of(&[Piece::Editor], States::NONE, cx).is_empty());
        });
        // A start with ⌥ leaves it out until the file is saved again.
        cx.update(|cx| {
            init(file.clone(), true, true, cx);
            theme::apply(&choice("Mezzanotte"), None, cx);
            assert!(skipped(cx));
            assert!(active(cx).is_none());
            std::fs::write(&file, ":root { --accent: #00ff00; }").unwrap();
            reload(cx);
            theme::apply(&choice("Mezzanotte"), None, cx);
            assert!(!skipped(cx));
            assert_eq!(cx.theme().primary, Hsla::from(rgb(0x00ff00)));
            assert!(!reload_if_changed(cx));
        });
    }

    #[gpui::test]
    fn a_piece_takes_the_file_s_look_over_keel_s(cx: &mut TestAppContext) {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("style.css");
        std::fs::write(
            &file,
            ".tab.active { height: 30px; background: var(--accent); }\n\
             .tab:hover { color: #ffffff; }\n\
             .breadcrumbs { display: none; }\n\
             .view-header { text-transform: none; }\n\
             .gutter { color: #123456; }\n\
             .gutter.active { color: #abcdef; }\n",
        )
        .unwrap();
        cx.update(|cx| {
            gpui_component::init(cx);
            theme::init(cx);
            init(file.clone(), true, false, cx);
            theme::apply(&choice("Mezzanotte"), None, cx);
            let tab = [Piece::Tabs, Piece::Tab];
            let active = refinement(&tab, States::ACTIVE, cx).unwrap();
            assert_eq!(active.size.height, Some(px(30.).into()));
            assert_eq!(active.background, Some(cx.theme().primary.into()));
            // Not active: nothing to lay over Keel's look.
            assert!(refinement(&tab, States::NONE, cx).is_none());
            // Under the pointer, the colour the file adds.
            let hovered = hover_refinement(&tab, States::ACTIVE, cx).unwrap();
            assert_eq!(hovered.text.color, Some(rgb(0xffffff).into()));
            assert!(hover_refinement(&[Piece::Statusbar], States::NONE, cx).is_none());
            assert!(hidden(&[Piece::Breadcrumbs], cx));
            // The line numbers come from the theme of the code's colours.
            let code = &cx.theme().highlight_theme.style;
            assert_eq!(code.editor_line_number, Some(rgb(0x123456).into()));
            assert_eq!(code.editor_active_line_number, Some(rgb(0xabcdef).into()));
            assert_eq!(
                transform(&[Piece::Sidebar, Piece::ViewHeader], cx),
                Some(Transform::None)
            );
            // Off, Keel's own look everywhere.
            set_enabled(false, cx);
            assert!(refinement(&tab, States::ACTIVE, cx).is_none());
            assert!(!hidden(&[Piece::Breadcrumbs], cx));
        });
    }

    #[test]
    fn only_a_font_the_mac_has_is_used() {
        let installed = ["Menlo".to_owned(), "JetBrains Mono".to_owned()];
        let base = (SharedString::from("SF Pro"), SharedString::from("SF Mono"));
        let asked = std::cell::Cell::new(0);
        let pick = |families: &[&str]| {
            let families: Vec<Arc<str>> =
                families.iter().map(|family| Arc::from(*family)).collect();
            pick_family(
                &families,
                || {
                    asked.set(asked.get() + 1);
                    &installed[..]
                },
                &base,
            )
        };
        // The Mac's own fonts need no list of fonts.
        assert_eq!(pick(&["system-ui"]), Some(base.0.clone()));
        assert_eq!(pick(&["monospace"]), Some(base.1.clone()));
        assert_eq!(asked.get(), 0);
        assert_eq!(
            pick(&["Fira Code", "jetbrains mono", "Menlo"]),
            Some("JetBrains Mono".into())
        );
        assert_eq!(pick(&["Fira Code", "monospace"]), Some(base.1.clone()));
        assert_eq!(pick(&["Fira Code", "Comic Sans"]), None);
    }

    #[test]
    fn problems_read_in_both_languages() {
        let sheet = Sheet::parse(".tabz { height: 28px; }\n.editor { font-size: big; }\n");
        let lines: Vec<String> = sheet
            .problems
            .iter()
            .map(|problem| problem_text(problem, UiLanguage::Italian))
            .collect();
        assert_eq!(
            lines,
            [
                "style.css, riga 1: non c'è un pezzo che si chiama .tabz (forse .tabs?)",
                "style.css, riga 2: font-size vuole una misura in px, come 28px",
            ]
        );
        assert_eq!(
            problem_text(&sheet.problems[0], UiLanguage::English),
            "style.css, line 1: there is no piece called .tabz (did you mean .tabs?)"
        );
    }

    #[test]
    fn the_template_changes_nothing_until_its_comments_go() {
        for language in [UiLanguage::Italian, UiLanguage::English] {
            let sheet = Sheet::parse(template(language));
            assert!(sheet.is_empty(), "{language:?}");
            assert!(sheet.problems.is_empty(), "{:?}", sheet.problems);
            // Without the comments, every example is good.
            let open = template(language)
                .lines()
                .filter(|line| {
                    !line.trim_start().starts_with("/*") && !line.trim_start().starts_with("*/")
                })
                .filter(|line| !line.trim_start().starts_with('*') && !line.starts_with("   "))
                .collect::<Vec<_>>()
                .join("\n");
            let sheet = Sheet::parse(&open);
            assert!(sheet.problems.is_empty(), "{:?}\n{open}", sheet.problems);
            assert_eq!(sheet.palette().len(), PaletteColor::ALL.len());
        }
    }
}
