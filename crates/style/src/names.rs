//! The names `style.css` can use: Keel's pieces, the states they can be in,
//! the properties Keel applies to them and the colours of the palette.
//!
//! The names are a promise. A piece that is renamed keeps its old name in
//! [`ALIASES`]; a piece that goes moves to [`REMOVED`], so a file that still
//! names it hears why its rule does nothing instead of failing in silence.

/// A piece of Keel's window that the file can name, as `.tab`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Piece {
    /// `:root`: the colours of the whole window and the interface's font.
    Root,
    /// The window's background, around the panels.
    Window,
    /// The bar on top, with the project's name and the file search.
    Titlebar,
    /// The "Search files" box in the title bar.
    FileSearch,
    /// The panel on the side, with its views.
    Sidebar,
    /// The row of the views' icons at the top of the sidebar.
    ActivityBar,
    /// The title row on top of a view.
    ViewHeader,
    /// A section's small title, as "OPEN EDITORS".
    Heading,
    /// A row of a list or of a tree.
    Row,
    Explorer,
    Search,
    Git,
    Debug,
    Extensions,
    /// The bar of an editor group's tabs.
    Tabs,
    Tab,
    Breadcrumbs,
    Editor,
    /// The line numbers beside the code.
    Gutter,
    Minimap,
    /// The panel at the bottom: terminal, output, problems.
    BottomPanel,
    Terminal,
    Output,
    Problems,
    Statusbar,
    /// Claude's panel.
    Claude,
    /// A message of yours to Claude.
    Message,
    /// An answer of Claude.
    Answer,
    /// Claude's reasoning.
    Thinking,
    /// A tool Claude uses, as a command or an edit.
    Tool,
    /// The box you write to Claude in.
    Composer,
    /// The command palette and the file search (⌘⇧P, ⌘P).
    Palette,
    Menu,
    Notification,
    Tooltip,
    /// The Settings page.
    Settings,
}

impl Piece {
    pub const ALL: [Piece; 36] = [
        Piece::Root,
        Piece::Window,
        Piece::Titlebar,
        Piece::FileSearch,
        Piece::Sidebar,
        Piece::ActivityBar,
        Piece::ViewHeader,
        Piece::Heading,
        Piece::Row,
        Piece::Explorer,
        Piece::Search,
        Piece::Git,
        Piece::Debug,
        Piece::Extensions,
        Piece::Tabs,
        Piece::Tab,
        Piece::Breadcrumbs,
        Piece::Editor,
        Piece::Gutter,
        Piece::Minimap,
        Piece::BottomPanel,
        Piece::Terminal,
        Piece::Output,
        Piece::Problems,
        Piece::Statusbar,
        Piece::Claude,
        Piece::Message,
        Piece::Answer,
        Piece::Thinking,
        Piece::Tool,
        Piece::Composer,
        Piece::Palette,
        Piece::Menu,
        Piece::Notification,
        Piece::Tooltip,
        Piece::Settings,
    ];

    /// The name in the file: `.tab` is `tab`; `:root` is `root`.
    pub fn name(self) -> &'static str {
        match self {
            Piece::Root => "root",
            Piece::Window => "window",
            Piece::Titlebar => "titlebar",
            Piece::FileSearch => "file-search",
            Piece::Sidebar => "sidebar",
            Piece::ActivityBar => "activity-bar",
            Piece::ViewHeader => "view-header",
            Piece::Heading => "heading",
            Piece::Row => "row",
            Piece::Explorer => "explorer",
            Piece::Search => "search",
            Piece::Git => "git",
            Piece::Debug => "debug",
            Piece::Extensions => "extensions",
            Piece::Tabs => "tabs",
            Piece::Tab => "tab",
            Piece::Breadcrumbs => "breadcrumbs",
            Piece::Editor => "editor",
            Piece::Gutter => "gutter",
            Piece::Minimap => "minimap",
            Piece::BottomPanel => "bottom-panel",
            Piece::Terminal => "terminal",
            Piece::Output => "output",
            Piece::Problems => "problems",
            Piece::Statusbar => "statusbar",
            Piece::Claude => "claude",
            Piece::Message => "message",
            Piece::Answer => "answer",
            Piece::Thinking => "thinking",
            Piece::Tool => "tool",
            Piece::Composer => "composer",
            Piece::Palette => "palette",
            Piece::Menu => "menu",
            Piece::Notification => "notification",
            Piece::Tooltip => "tooltip",
            Piece::Settings => "settings",
        }
    }

    /// The piece a class of the file names, by its name or an old one.
    pub fn from_class(name: &str) -> Option<Piece> {
        let name = name.to_ascii_lowercase();
        Piece::ALL
            .into_iter()
            .filter(|piece| *piece != Piece::Root)
            .find(|piece| piece.name() == name)
            .or_else(|| {
                ALIASES
                    .iter()
                    .find(|(old, _)| *old == name)
                    .map(|(_, piece)| *piece)
            })
    }

    /// The properties Keel applies to the piece. A rule may name others,
    /// and the file hears that they do nothing here.
    pub fn properties(self) -> &'static [Property] {
        use Property::*;
        match self {
            Piece::Root => &[FontFamily],
            Piece::Window => &[Background, Color],
            // Its height and its left space are the traffic lights'.
            Piece::Titlebar => &[
                Color,
                Background,
                BorderColor,
                BorderBottom,
                FontFamily,
                FontSize,
                FontWeight,
            ],
            // Panels: their width and height are the ones you drag. The two
            // on the sides change side together, and float or touch the
            // window's edge.
            Piece::Sidebar | Piece::Claude => SIDE_PANEL,
            Piece::BottomPanel => PANEL,
            Piece::ActivityBar | Piece::Tabs => BAR,
            Piece::ViewHeader => HEADER,
            Piece::Heading => &[
                Color,
                Background,
                Padding,
                PaddingTop,
                PaddingRight,
                PaddingBottom,
                PaddingLeft,
                FontFamily,
                FontSize,
                FontWeight,
                FontStyle,
                LineHeight,
                Opacity,
                TextTransform,
            ],
            Piece::Explorer | Piece::Search | Piece::Git | Piece::Debug | Piece::Extensions => {
                PANEL
            }
            Piece::Row
            | Piece::Tab
            | Piece::Statusbar
            | Piece::Message
            | Piece::Answer
            | Piece::Thinking
            | Piece::Tool
            | Piece::Composer => TEXT_BOX,
            Piece::Breadcrumbs => BREADCRUMBS,
            Piece::Editor | Piece::Terminal => &[FontFamily, FontSize],
            _ => &[],
        }
    }

    /// Whether Keel hides it for `display: none`: pieces you can do
    /// without, as the status bar or the minimap.
    pub fn hides(self) -> bool {
        matches!(
            self,
            Piece::Statusbar
                | Piece::ActivityBar
                | Piece::Tabs
                | Piece::Breadcrumbs
                | Piece::Minimap
        )
    }

    /// Whether `display: none` may hide it. The editor, the Settings and
    /// the palette stay, so that a file can always be mended from Keel.
    pub fn can_hide(self) -> bool {
        !matches!(
            self,
            Piece::Root | Piece::Window | Piece::Editor | Piece::Settings | Piece::Palette
        )
    }
}

/// A box with text in it: what Keel lays over its own look of most pieces.
const TEXT_BOX: &[Property] = &[
    Property::Color,
    Property::Background,
    Property::BorderColor,
    Property::Border,
    Property::BorderTop,
    Property::BorderRight,
    Property::BorderBottom,
    Property::BorderLeft,
    Property::BorderWidth,
    Property::BorderRadius,
    Property::BoxShadow,
    Property::Opacity,
    Property::Height,
    Property::MinHeight,
    Property::MaxHeight,
    Property::Width,
    Property::MinWidth,
    Property::MaxWidth,
    Property::Padding,
    Property::PaddingTop,
    Property::PaddingRight,
    Property::PaddingBottom,
    Property::PaddingLeft,
    Property::Gap,
    Property::FontFamily,
    Property::FontSize,
    Property::FontWeight,
    Property::FontStyle,
    Property::LineHeight,
];

/// A panel: its box and its text, not its size, which you drag.
const PANEL: &[Property] = &[
    Property::Color,
    Property::Background,
    Property::BorderColor,
    Property::Border,
    Property::BorderTop,
    Property::BorderRight,
    Property::BorderBottom,
    Property::BorderLeft,
    Property::BorderWidth,
    Property::BorderRadius,
    Property::BoxShadow,
    Property::Opacity,
    Property::Padding,
    Property::PaddingTop,
    Property::PaddingRight,
    Property::PaddingBottom,
    Property::PaddingLeft,
    Property::Gap,
    Property::FontFamily,
    Property::FontSize,
    Property::FontWeight,
    Property::LineHeight,
];

/// A panel on a side of the window: a panel, its side and whether it
/// floats.
const SIDE_PANEL: &[Property] = &[
    Property::Color,
    Property::Background,
    Property::BorderColor,
    Property::Border,
    Property::BorderTop,
    Property::BorderRight,
    Property::BorderBottom,
    Property::BorderLeft,
    Property::BorderWidth,
    Property::BorderRadius,
    Property::BoxShadow,
    Property::Opacity,
    Property::Padding,
    Property::PaddingTop,
    Property::PaddingRight,
    Property::PaddingBottom,
    Property::PaddingLeft,
    Property::Gap,
    Property::FontFamily,
    Property::FontSize,
    Property::FontWeight,
    Property::LineHeight,
    Property::Floating,
    Property::Side,
];

/// A bar of tabs or of views: its box and its height.
const BAR: &[Property] = &[
    Property::Color,
    Property::Background,
    Property::BorderColor,
    Property::Border,
    Property::BorderTop,
    Property::BorderRight,
    Property::BorderBottom,
    Property::BorderLeft,
    Property::BorderWidth,
    Property::BorderRadius,
    Property::BoxShadow,
    Property::Opacity,
    Property::Height,
    Property::Padding,
    Property::PaddingTop,
    Property::PaddingRight,
    Property::PaddingBottom,
    Property::PaddingLeft,
];

/// A view's title row: a box with text, and how the title is written.
const HEADER: &[Property] = &[
    Property::Color,
    Property::Background,
    Property::BorderColor,
    Property::Border,
    Property::BorderTop,
    Property::BorderRight,
    Property::BorderBottom,
    Property::BorderLeft,
    Property::BorderWidth,
    Property::BorderRadius,
    Property::Opacity,
    Property::Height,
    Property::Padding,
    Property::PaddingTop,
    Property::PaddingRight,
    Property::PaddingBottom,
    Property::PaddingLeft,
    Property::FontFamily,
    Property::FontSize,
    Property::FontWeight,
    Property::FontStyle,
    Property::TextTransform,
];

/// The file's path under its tabs: a box with text, which can go.
const BREADCRUMBS: &[Property] = &[
    Property::Color,
    Property::Background,
    Property::BorderColor,
    Property::Border,
    Property::BorderTop,
    Property::BorderRight,
    Property::BorderBottom,
    Property::BorderLeft,
    Property::BorderWidth,
    Property::Opacity,
    Property::Height,
    Property::Padding,
    Property::PaddingTop,
    Property::PaddingRight,
    Property::PaddingBottom,
    Property::PaddingLeft,
    Property::Gap,
    Property::FontFamily,
    Property::FontSize,
    Property::FontWeight,
    Property::FontStyle,
];

/// Old names of pieces that were renamed, and the piece they name now.
pub const ALIASES: &[(&str, Piece)] = &[];

/// Names of pieces that went, and the version of Keel that took them away.
pub const REMOVED: &[(&str, &str)] = &[];

/// The states a piece can be in, as `.tab.active` or `.row:hover`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct States(u8);

impl States {
    pub const NONE: States = States(0);
    /// The current one, as the open tab.
    pub const ACTIVE: States = States(1);
    /// Under the pointer.
    pub const HOVER: States = States(1 << 1);
    /// With the keyboard in it.
    pub const FOCUSED: States = States(1 << 2);
    /// Chosen in a list.
    pub const SELECTED: States = States(1 << 3);
    /// With changes not saved.
    pub const MODIFIED: States = States(1 << 4);
    /// A tab that the next file opened takes the place of.
    pub const PREVIEW: States = States(1 << 5);
    pub const PINNED: States = States(1 << 6);

    /// The names in the file, each as a class or a pseudo-class.
    pub const NAMES: [(&'static str, States); 7] = [
        ("active", States::ACTIVE),
        ("hover", States::HOVER),
        ("focused", States::FOCUSED),
        ("selected", States::SELECTED),
        ("modified", States::MODIFIED),
        ("preview", States::PREVIEW),
        ("pinned", States::PINNED),
    ];

    pub fn from_name(name: &str) -> Option<States> {
        let name = name.to_ascii_lowercase();
        // `:focus`, as CSS writes it, is `.focused`.
        let name = if name == "focus" { "focused" } else { &name };
        States::NAMES
            .into_iter()
            .find(|(known, _)| *known == name)
            .map(|(_, state)| state)
    }

    pub fn contains(self, other: States) -> bool {
        self.0 & other.0 == other.0
    }

    /// The same states with `state` on or off.
    pub fn with(self, state: States, on: bool) -> States {
        if on {
            States(self.0 | state.0)
        } else {
            States(self.0 & !state.0)
        }
    }

    pub fn count(self) -> u32 {
        self.0.count_ones()
    }
}

impl std::ops::BitOr for States {
    type Output = States;

    fn bitor(self, other: States) -> States {
        States(self.0 | other.0)
    }
}

/// A property the file can set, as `border-radius`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Property {
    Color,
    Background,
    BorderColor,
    Border,
    BorderTop,
    BorderRight,
    BorderBottom,
    BorderLeft,
    BorderWidth,
    BorderRadius,
    BoxShadow,
    Opacity,
    Height,
    MinHeight,
    MaxHeight,
    Width,
    MinWidth,
    MaxWidth,
    Padding,
    PaddingTop,
    PaddingRight,
    PaddingBottom,
    PaddingLeft,
    Gap,
    FontFamily,
    FontSize,
    FontWeight,
    FontStyle,
    LineHeight,
    TextTransform,
    Display,
    /// Keel's own: a panel floats on the window's background, or touches
    /// its neighbours.
    Floating,
    /// Keel's own: the side of the window a panel stays on.
    Side,
}

impl Property {
    pub const ALL: [Property; 33] = [
        Property::Color,
        Property::Background,
        Property::BorderColor,
        Property::Border,
        Property::BorderTop,
        Property::BorderRight,
        Property::BorderBottom,
        Property::BorderLeft,
        Property::BorderWidth,
        Property::BorderRadius,
        Property::BoxShadow,
        Property::Opacity,
        Property::Height,
        Property::MinHeight,
        Property::MaxHeight,
        Property::Width,
        Property::MinWidth,
        Property::MaxWidth,
        Property::Padding,
        Property::PaddingTop,
        Property::PaddingRight,
        Property::PaddingBottom,
        Property::PaddingLeft,
        Property::Gap,
        Property::FontFamily,
        Property::FontSize,
        Property::FontWeight,
        Property::FontStyle,
        Property::LineHeight,
        Property::TextTransform,
        Property::Display,
        Property::Floating,
        Property::Side,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Property::Color => "color",
            Property::Background => "background",
            Property::BorderColor => "border-color",
            Property::Border => "border",
            Property::BorderTop => "border-top",
            Property::BorderRight => "border-right",
            Property::BorderBottom => "border-bottom",
            Property::BorderLeft => "border-left",
            Property::BorderWidth => "border-width",
            Property::BorderRadius => "border-radius",
            Property::BoxShadow => "box-shadow",
            Property::Opacity => "opacity",
            Property::Height => "height",
            Property::MinHeight => "min-height",
            Property::MaxHeight => "max-height",
            Property::Width => "width",
            Property::MinWidth => "min-width",
            Property::MaxWidth => "max-width",
            Property::Padding => "padding",
            Property::PaddingTop => "padding-top",
            Property::PaddingRight => "padding-right",
            Property::PaddingBottom => "padding-bottom",
            Property::PaddingLeft => "padding-left",
            Property::Gap => "gap",
            Property::FontFamily => "font-family",
            Property::FontSize => "font-size",
            Property::FontWeight => "font-weight",
            Property::FontStyle => "font-style",
            Property::LineHeight => "line-height",
            Property::TextTransform => "text-transform",
            Property::Display => "display",
            Property::Floating => "floating",
            Property::Side => "side",
        }
    }

    /// The property of a name in the file; `background-color` is
    /// `background`, as Keel's backgrounds are colours only.
    pub fn from_name(name: &str) -> Option<Property> {
        let name = name.to_ascii_lowercase();
        let name = if name == "background-color" {
            "background"
        } else {
            &name
        };
        Property::ALL
            .into_iter()
            .find(|property| property.name() == name)
    }
}

/// A colour of the palette, set on `:root` as `--accent: #5b8cff;`. It
/// changes the colour wherever Keel and its controls use it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaletteColor {
    /// Around the panels.
    WindowBackground,
    /// The sidebar, Claude and the bottom panel.
    PanelBackground,
    EditorBackground,
    Text,
    /// Text that matters less, as paths and hints.
    MutedText,
    Border,
    /// Buttons, links, the focus ring.
    Accent,
    /// The chosen row of a list.
    Selected,
    /// A row or button under the pointer.
    Hover,
    /// The text selected in the editor.
    TextSelection,
    Caret,
    Danger,
    Warning,
    Success,
    Info,
}

impl PaletteColor {
    pub const ALL: [PaletteColor; 15] = [
        PaletteColor::WindowBackground,
        PaletteColor::PanelBackground,
        PaletteColor::EditorBackground,
        PaletteColor::Text,
        PaletteColor::MutedText,
        PaletteColor::Border,
        PaletteColor::Accent,
        PaletteColor::Selected,
        PaletteColor::Hover,
        PaletteColor::TextSelection,
        PaletteColor::Caret,
        PaletteColor::Danger,
        PaletteColor::Warning,
        PaletteColor::Success,
        PaletteColor::Info,
    ];

    /// The variable's name, with its two dashes.
    pub fn name(self) -> &'static str {
        match self {
            PaletteColor::WindowBackground => "--window-background",
            PaletteColor::PanelBackground => "--panel-background",
            PaletteColor::EditorBackground => "--editor-background",
            PaletteColor::Text => "--text",
            PaletteColor::MutedText => "--muted-text",
            PaletteColor::Border => "--border",
            PaletteColor::Accent => "--accent",
            PaletteColor::Selected => "--selected",
            PaletteColor::Hover => "--hover",
            PaletteColor::TextSelection => "--text-selection",
            PaletteColor::Caret => "--caret",
            PaletteColor::Danger => "--danger",
            PaletteColor::Warning => "--warning",
            PaletteColor::Success => "--success",
            PaletteColor::Info => "--info",
        }
    }

    pub fn from_name(name: &str) -> Option<PaletteColor> {
        let name = name.to_ascii_lowercase();
        PaletteColor::ALL
            .into_iter()
            .find(|color| color.name() == name)
    }
}

/// The known name closest to `name`, for "did you mean". Only one that
/// differs by a couple of letters.
pub fn nearest<'a>(name: &str, known: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let name = name.to_ascii_lowercase();
    let most = (name.chars().count() / 3).clamp(1, 3);
    known
        .into_iter()
        .map(|candidate| (distance(&name, candidate), candidate))
        .filter(|(distance, _)| *distance <= most)
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, candidate)| candidate)
}

/// Levenshtein's distance: how many letters to add, take away or change.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, left) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, right) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (above + 1)
                .min(row[j] + 1)
                .min(diagonal + usize::from(left != *right));
            diagonal = above;
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn every_name_is_one_piece_property_or_colour() {
        let pieces: HashSet<_> = Piece::ALL.iter().map(|piece| piece.name()).collect();
        assert_eq!(pieces.len(), Piece::ALL.len());
        for piece in Piece::ALL.into_iter().filter(|piece| *piece != Piece::Root) {
            assert_eq!(Piece::from_class(piece.name()), Some(piece));
        }
        // An old name never hides a current one, nor a name that went.
        for (old, _) in ALIASES {
            assert!(!pieces.contains(old), "{old}");
        }
        for (gone, _) in REMOVED {
            assert!(!pieces.contains(gone), "{gone}");
            assert!(ALIASES.iter().all(|(old, _)| old != gone), "{gone}");
        }
        let properties: HashSet<_> = Property::ALL
            .iter()
            .map(|property| property.name())
            .collect();
        assert_eq!(properties.len(), Property::ALL.len());
        for property in Property::ALL {
            assert_eq!(Property::from_name(property.name()), Some(property));
        }
        assert_eq!(
            Property::from_name("Background-Color"),
            Some(Property::Background)
        );
        for color in PaletteColor::ALL {
            assert_eq!(PaletteColor::from_name(color.name()), Some(color));
        }
        assert_eq!(Piece::from_class("root"), None);
    }

    #[test]
    fn states_are_classes_or_pseudo_classes() {
        assert_eq!(States::from_name("hover"), Some(States::HOVER));
        assert_eq!(States::from_name("focus"), Some(States::FOCUSED));
        assert_eq!(States::from_name("pressed"), None);
        let both = States::ACTIVE | States::HOVER;
        assert!(both.contains(States::ACTIVE));
        assert!(both.contains(States::NONE));
        assert!(!States::ACTIVE.contains(both));
        assert_eq!(both.with(States::HOVER, false), States::ACTIVE);
        assert_eq!(both.count(), 2);
    }

    #[test]
    fn a_name_off_by_a_letter_or_two_finds_its_piece() {
        let names = || Piece::ALL.iter().map(|piece| piece.name());
        assert_eq!(nearest("tabz", names()), Some("tabs"));
        assert_eq!(nearest("statusbar", names()), Some("statusbar"));
        assert_eq!(nearest("status-bar", names()), Some("statusbar"));
        assert_eq!(nearest("sidbar", names()), Some("sidebar"));
        assert_eq!(nearest("xyz", names()), None);
        assert_eq!(distance("kitten", "sitting"), 3);
    }
}
