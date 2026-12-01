//! The workbench: the window with its panels and editors, and the bridge
//! between Keel and the extension host. The layout is drawn in `shell`.

mod agent_cards;
mod agent_chats;
mod agent_findings;
mod agent_panel;
mod agent_review;
mod agent_session;
mod agent_tab;
mod agent_view;
mod background;
mod blame;
mod blame_card;
mod bookmarks;
mod breakpoints;
mod chat_search;
mod chat_worktrees;
mod claude_code;
mod claude_customize;
mod claude_diff;
mod claude_ide;
mod claude_inline;
mod clipboard_history;
mod code_actions;
mod code_navigation;
mod commit_view;
mod contributions;
mod debug;
mod debug_config;
mod debug_view;
mod dev_servers;
mod diff_edit;
mod diff_model;
mod diff_pane;
mod diff_view;
mod disk;
mod editing;
mod editor_overlays;
pub(crate) mod explorer;
mod explorer_more;
mod extension_features;
mod extensions_view;
mod file_commands;
mod file_pieces;
mod find_bar;
mod git_daily;
mod git_feedback;
mod git_graph;
mod git_gutter;
mod git_marks;
mod github;
mod host_watchdog;
mod image_diff;
mod import_extensions;
mod import_settings;
mod interface_page;
mod intro;
mod keybindings_view;
mod language_features;
mod language_servers;
mod line_hints;
mod local_history;
pub(crate) mod look;
mod markdown_preview;
mod motion_bits;
mod nav_history;
mod navigation;
mod notices;
mod npm_scripts;
mod other_editor;
mod other_files;
mod outline;
mod panel_views;
mod pdf_view;
mod peek;
mod problem_matchers;
mod problems;
mod project_icons;
mod pull_requests;
mod restore;
mod rulers;
mod scm_graph;
mod scm_worktrees;
mod search_results;
mod search_view;
mod settings_page;
mod settings_view;
mod setup_sheet;
mod side_question;
pub(crate) use intro::{WelcomePending, first_start};
pub(crate) use setup_sheet::InstallShellCommand;
pub use updates::start_pending_update;
mod shell;
mod signature_help;
#[cfg(feature = "snapshots")]
pub(crate) mod snapshots;
mod source_control;
mod status_items;
mod tabs;
mod task_config;
mod tasks;
mod terminal_commands;
mod terminal_fixes;
mod terminal_view;
mod terminals;
mod testing;
mod updates;
mod web_preview;
mod writing;

pub(crate) use editing::{
    CopyLinesDown, CopyLinesUp, DeleteLines, EDITOR_CONTEXT, Fold, FoldAll, FoldLevel1, FoldLevel2,
    FoldLevel3, FoldLevel4, FoldLevel5, FoldLevel6, FoldLevel7, InsertLineAfter, InsertLineBefore,
    MoveLinesDown, MoveLinesUp, ToggleBlockComment, ToggleLineComment, ToggleWordWrap, Unfold,
    UnfoldAll, ZoomIn, ZoomOut, ZoomReset,
};
pub(crate) use navigation::{GoToLine, QuickOpen};

pub(crate) use tabs::{
    CloseAllEditors, CloseEditor, CloseEditorsInGroup, CloseOtherEditors, CloseSavedEditors,
    FocusAboveGroup, FocusBelowGroup, FocusGroup1, FocusGroup2, FocusGroup3, FocusLeftGroup,
    FocusRightGroup, KeepEditor, NextEditor, OpenEditorAtIndex, PreviousEditor, ReopenClosedEditor,
    SplitEditor, SplitEditorDown, SplitEditorLeft, SplitEditorOrthogonal, SplitEditorUp,
    TogglePinEditor,
};
use tabs::{Group, OpenAs};

pub(crate) use agent_findings::{AskClaudeReview, AskClaudeReviewBranch};
pub(crate) use agent_panel::{AddToAgent, NewAgentConversation, OpenAgent};
pub(crate) use agent_tab::OpenAgentInTab;
pub(crate) use blame::{ShowFileHistory, ToggleBlame};
pub(crate) use bookmarks::{
    ClearBookmarks, ListBookmarks, NextBookmark, PreviousBookmark, ToggleBookmark,
};
pub use breakpoints::Breakpoint;
pub(crate) use breakpoints::{
    EditBreakpointCondition, EditLogpoint, RemoveAllBreakpoints, ToggleBreakpoint,
};
pub(crate) use claude_code::{OpenClaudeCode, OpenClaudeCodeInPanel};
pub(crate) use claude_customize::CustomizeClaude;
pub(crate) use claude_diff::{AcceptProposedDiff, RejectProposedDiff};
pub(crate) use claude_ide::InsertAtMention;
pub(crate) use claude_inline::{InlineEditWithClaude, bindings as inline_edit_bindings};
pub(crate) use clipboard_history::PasteFromHistory;
pub(crate) use code_actions::{FormatDocument, OrganizeImports};
pub(crate) use code_navigation::{
    GoToImplementation, GoToReferences, GoToSymbolInFile, GoToSymbolInWorkspace,
    GoToTypeDefinition, PeekDefinition, PeekReferences, RenameSymbol, RevealDefinition,
    ShowIncomingCalls, ShowOutgoingCalls,
};
pub(crate) use contributions::{SelectIconTheme, preload_keel_icons};
pub(crate) use debug::{
    DebugConfigure, DebugEvaluateSelection, DebugPause, DebugRestart, DebugRun, DebugRunToCursor,
    DebugSelectAndStart, DebugStart, DebugStepInto, DebugStepOut, DebugStepOver, DebugStop,
    DebugWatchSelection, ShowDebug, ToggleDebugConsole,
};
pub(crate) use dev_servers::ChooseDevServer;
pub(crate) use diff_edit::bindings as diff_edit_bindings;
pub(crate) use diff_view::{NextDiffChange, OpenAllChanges, PreviousDiffChange};
pub(crate) use extensions_view::{
    CheckExtensionUpdates, InstallFromVsix, RestartExtensions, UpdateAllExtensions,
};
pub(crate) use file_commands::{
    CloseFolder, RevertFile, SaveAll, SaveAs, ToggleAutoSave, UndoLastCommit,
};
pub(crate) use find_bar::bindings as find_bindings;
pub(crate) use git_daily::{
    CommitAndPush, CommitAndSync, CopyPermalink, OpenPermalink, ShowLineHistory, ShowStashes,
};
pub(crate) use git_graph::ShowGitGraph;
pub(crate) use git_gutter::{NextChange, PreviousChange, RevertChange, StageChange};
pub(crate) use import_extensions::{ImportFromCursor, ImportFromVsCode};
pub(crate) use language_servers::RestartLanguageServers;
pub(crate) use local_history::{CompareWithClipboard, FindDeletedFile, ShowLocalHistory};
pub(crate) use markdown_preview::{ShowMarkdownPreview, ShowMarkdownPreviewToSide};
pub(crate) use nav_history::{
    GoBack, GoForward, GoToLastEdit, RecentEditors, ShowRecentPlaces, bindings as nav_bindings,
};
pub(crate) use notices::{
    ClearNotifications, ShowHiddenNotices, ToggleDoNotDisturb, ToggleNotifications,
};
pub(crate) use npm_scripts::RunNpmScript;
pub(crate) use pdf_view::bindings as pdf_bindings;
pub(crate) use problems::{NextProblem, PreviousProblem};
pub(crate) use pull_requests::{CreatePullRequest, OpenBranchPullRequest, OpenPullRequests};
pub(crate) use scm_worktrees::CreateWorktree;
pub(crate) use search_results::OpenSearchResults;
pub(crate) use shell::window_options;
pub(crate) use side_question::AskSideQuestion;
pub(crate) use signature_help::TriggerParameterHints;
pub(crate) use source_control::{
    CheckoutBranch, Commit, CommitAmend, CompareWithBase, CreateBranch, DiscardAll,
    ExpandCommitMessage, GitFetch, GitPull, GitPush, GitRefresh, GitStash, GitStashPop, GitSync,
    StageAll, UnstageAll, bindings as source_control_bindings,
};
pub(crate) use tasks::{
    ConfigureTasks, RerunLastTask, RunBuildTask, RunTask, RunTestTask, TerminateTask,
};
pub(crate) use terminal_commands::{
    AskClaudeAboutTerminal, CopyLastCommand, CopyLastCommandOutput, RunRecentCommand,
    ScrollToNextCommand, ScrollToPreviousCommand,
};
pub(crate) use terminal_view::{TERMINAL_CONTEXT, bindings as terminal_bindings};
pub(crate) use terminals::{
    FocusNextTerminal, FocusPreviousTerminal, KillTerminal, NewTerminal, RenameTerminal,
    SplitTerminal, ToggleMaximizedPanel,
};
pub(crate) use testing::DebugTestAtCursor;
pub(crate) use testing::{RerunLastTests, RunAllTests, RunTestAtCursor, RunTestsInFile};
pub(crate) use web_preview::OpenWebPreview;
pub(crate) use writing::{
    DeleteDuplicateLines, ExpandSelection, JoinLines, JumpToBracket, ShrinkSelection,
    SortLinesAscending, SortLinesDescending, TransformToCamelcase, TransformToKebabcase,
    TransformToLowercase, TransformToSnakecase, TransformToTitlecase, TransformToUppercase,
};

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use editor::Document;
use extensions::{ExtensionHost, HostEvent, InstalledExtension};
use futures::StreamExt as _;
use futures::channel::mpsc::UnboundedReceiver;
use gpui::prelude::FluentBuilder as _;
use gpui::{
    App, AppContext as _, Context, Entity, EntityInputHandler as _, Focusable as _, FontStyle,
    FontWeight, HighlightStyle, Hsla, InteractiveElement as _, IntoElement, Keystroke,
    KeystrokeEvent, ParentElement as _, PromptLevel, Rgba, Styled as _, Subscription, Task, Window,
    actions, div, px,
};
use gpui_component::input::{
    CompletionProvider, Editor, EditorMode, EditorState, GutterDecoration,
    GutterDecorationCollection, InputEvent, InputModeKind as _, Redo, Rope, TextDecoration,
    TextDecorationCollection, Undo,
};
use gpui_component::{ActiveTheme as _, WindowExt as _};
use language::Language;
use lsp_types::{CompletionContext, CompletionItem, CompletionItemKind, CompletionResponse};
use serde_json::{Value, json};
use settings::Settings;
use workbench::position::{self, Position};
use workbench::uri::Uri;
use workbench::when_clause::{Context as WhenContext, WhenClause};

use crate::i18n::{Strings, UiLanguage};
use crate::layout::{Layout, PanelView, SideView};
use crate::paths;
use crate::project::Project;
use crate::quick_pick::{self, PickItem};

actions!(
    keel,
    [
        Save,
        CloseWindow,
        Quit,
        ShowCommands,
        SelectTheme,
        SelectLanguage,
        ToggleSidebar,
        TogglePanel,
        ToggleAgent,
        ShowExplorer,
        ShowSearch,
        ShowSourceControl,
        ShowExtensions,
        ToggleProblems,
        ToggleOutput,
        ToggleTerminal,
        NewFile,
        NewWindow,
        Open,
        OpenRecent,
        OpenSettings,
        CheckForUpdates,
        OpenSettingsJson,
        OpenMyStyle,
        OpenKeybindings,
        ImportCursorSettings,
        ImportVsCodeSettings,
        ShowWelcome
    ]
);

/// Opens a project folder, from File → Open Recent and the welcome screen.
#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(namespace = keel, no_json)]
pub struct OpenProject {
    pub path: PathBuf,
}

/// What a new window shows: a project folder, a file, both or neither.
pub struct Opening {
    root: Option<PathBuf>,
    file: Option<PathBuf>,
    document: Option<Document>,
    /// Where the session and the backups live; none keeps nothing.
    data_dir: Option<PathBuf>,
}

impl Opening {
    pub fn new(root: Option<PathBuf>, file: Option<PathBuf>) -> Self {
        Self {
            root,
            file,
            document: None,
            data_dir: None,
        }
    }

    /// Keeps the window's session and unsaved changes in `data_dir`, and
    /// brings them back.
    pub fn with_data_dir(mut self, data_dir: PathBuf) -> Self {
        self.data_dir = Some(data_dir);
        self
    }
}

impl From<Option<Document>> for Opening {
    /// A document already read, in the project that holds it.
    fn from(document: Option<Document>) -> Self {
        let root = document
            .as_ref()
            .and_then(|document| std::path::absolute(document.path()).ok())
            .and_then(|path| settings::project_root_for(&path));
        Self {
            root,
            file: None,
            document,
            data_dir: None,
        }
    }
}

/// The most lines the Output view keeps.
const OUTPUT_LINES: usize = 1000;

/// Registers the workbench with Keel's default key bindings.
#[cfg(test)]
pub fn init(cx: &mut App) {
    init_with_user_bindings(&[], cx);
}

/// Registers the workbench, with the user's `keybindings.json` applied on
/// top of Keel's defaults. Returns problems found in the user's bindings.
pub fn init_with_user_bindings(user: &[crate::keymap::UserBinding], cx: &mut App) -> Vec<String> {
    let warnings = crate::keymap::bind(user, cx);
    clipboard_history::init(cx);
    // Reached only when no window handles Quit, so nothing is left unsaved.
    cx.on_action(|_: &Quit, cx| cx.quit());
    warnings
}

/// Everything the workbench needs to run extensions.
pub struct ExtensionSetup {
    /// The user's `keybindings.json` entries, some of which may be for
    /// extension commands.
    pub user_bindings: Vec<crate::keymap::UserBinding>,
    pub host: ExtensionHost,
    pub events: UnboundedReceiver<HostEvent>,
    pub installed: Vec<InstalledExtension>,
    pub data_dir: PathBuf,
    /// Where to search and update extensions; none in most tests.
    pub marketplace: Option<extensions::marketplace::Marketplace>,
}

/// How a document's text is stored.
enum Backing {
    File(Document),
    Untitled,
    /// Owned by an extension's file system, such as `vsauto-ghost:`.
    Extension,
    /// Read-only text a language server shows, such as a Java class of a
    /// library (`jdt:`).
    Library,
    /// A page Keel draws, such as Settings.
    Page(settings_view::PageKind),
    /// An image shown in a preview; extensions never see it.
    Image(PathBuf),
    /// A file's differences, drawn by gpui-component's diff view.
    Diff(diff_view::DiffTab),
    /// The rendered Markdown of another document.
    Preview(markdown_preview::PreviewTab),
    /// A PDF file, drawn by PDFKit; boxed, being much larger than the rest.
    Pdf(Box<pdf_view::PdfTab>),
    /// The history of the repository, as Git Graph draws it.
    Graph(Box<git_graph::GraphTab>),
    /// An extension's details and README.
    ExtensionDetails(Box<extensions_view::ExtensionDetailsTab>),
    /// The search's results, editable, as Zed shows them.
    Results(Box<search_results::ResultsTab>),
}

impl OpenDocument {
    /// The file on disk behind the document, for files and images.
    fn disk_path(&self) -> Option<&Path> {
        match &self.backing {
            Backing::File(file) => Some(file.path()),
            Backing::Image(path) => Some(path),
            Backing::Diff(_)
            | Backing::Preview(_)
            | Backing::Pdf(_)
            | Backing::Graph(_)
            | Backing::ExtensionDetails(_)
            | Backing::Results(_)
            | Backing::Library
            | Backing::Page(_) => None,
            Backing::Untitled | Backing::Extension => None,
        }
    }
}

struct OpenDocument {
    uri: String,
    backing: Backing,
    language_id: String,
    version: u64,
    /// The text extensions were last told about.
    synced_text: String,
    modified: bool,
}

/// Whether a drag went past the window's edge, where other apps take it.
pub(super) fn left_the_window(position: gpui::Point<gpui::Pixels>, window: &Window) -> bool {
    let size = window.viewport_size();
    position.x < px(0.)
        || position.y < px(0.)
        || position.x > size.width
        || position.y > size.height
}

impl OpenDocument {
    fn name(&self) -> String {
        match &self.backing {
            Backing::Diff(tab) => return tab.title.clone(),
            Backing::Preview(tab) => return tab.title.clone(),
            Backing::Graph(_) => return "Git Graph".to_owned(),
            Backing::ExtensionDetails(tab) => return tab.title.clone(),
            Backing::Results(tab) => return tab.title.clone(),
            _ => {}
        }
        Uri::parse(&self.uri)
            .map(|uri| uri.file_name().to_owned())
            .unwrap_or_else(|| self.uri.clone())
    }
}

struct Pane {
    editor_id: String,
    uri: String,
    editor: Entity<EditorState>,
    decorations: HashMap<String, TextDecorationCollection>,
    gutter: Option<GutterDecorationCollection>,
    /// The blocks that differ from the staged version, for the margin.
    hunks: Vec<git::Hunk>,
    /// The completions offered last, to finish the one picked.
    completions: Rc<RefCell<language_features::CompletionSession>>,
    /// Drawn over and beside the editor, when the settings want them.
    sticky: Option<Entity<editor_overlays::StickyScroll>>,
    minimap: Option<Entity<editor_overlays::Minimap>>,
    _subscriptions: Vec<Subscription>,
}

/// A key binding contributed by an extension.
struct Binding {
    keystroke: BindingKeystroke,
    command: String,
    when: WhenClause,
    args: Option<Value>,
}

struct StatusItem {
    text: String,
    right: bool,
    priority: f64,
    visible: bool,
}

struct Extensions {
    host: Rc<ExtensionHost>,
    /// Commands registered by running extensions.
    commands: HashSet<String>,
    /// Commands declared in `package.json`, with their titles, for the palette.
    titles: Vec<(String, String)>,
    bindings: Vec<Binding>,
    decoration_types: HashMap<String, Value>,
    completion_providers: Vec<(u64, Value, Vec<String>)>,
    /// Code action providers: id and document selector.
    code_action_providers: Vec<(u64, Value)>,
    file_systems: HashSet<String>,
    content_providers: HashSet<String>,
    quick_diff: bool,
    status_items: BTreeMap<String, StatusItem>,
}

/// What to do once the user has dealt with unsaved changes.
#[derive(Clone, Copy)]
enum AfterConfirm {
    CloseWindow,
    /// Close Folder: the window closes and an empty one takes its place.
    CloseFolder,
    QuitApp,
}

pub struct Workbench {
    settings: Settings,
    language: UiLanguage,
    /// The editor groups, one per pane, with their tabs.
    groups: Vec<Group>,
    /// Files closed lately, for Reopen Closed Editor.
    closed: Vec<String>,
    /// The Search view's fields, switches and results.
    search: search_view::SearchView,
    find: find_bar::FindBar,
    keys: keybindings_view::KeybindingsView,
    /// Very large files the user agreed to open.
    large_files_ok: other_files::LargeFilesOk,
    /// Where the session and the backups are kept, if anywhere.
    data_dir: Option<PathBuf>,
    /// True while the session comes back, so it is not written meanwhile.
    restoring: bool,
    session_task: Task<()>,
    backup_task: Task<()>,
    autosave_task: Task<()>,
    /// Word wrap in every editor, from `editor.wordWrap` and Alt+Z.
    word_wrap: bool,
    /// The editors' font size, from `editor.fontSize` and the zoom keys.
    font_size: f32,
    project: Project,
    layout: Layout,
    /// The window's style and whether things move, from the settings.
    look: look::Look,
    /// Every installed extension, on or off.
    installed: Vec<InstalledExtension>,
    /// Which extensions are turned off, everywhere or in a project.
    extension_state: crate::extension_state::ExtensionState,
    /// Keel's data folder, where extensions are installed.
    extension_data: Option<PathBuf>,
    /// The Open VSX search and the updates found.
    store: extensions_view::ExtensionStore,
    /// Restarts a stuck extension host.
    watchdog: host_watchdog::HostWatchdog,
    /// The connection Claude Code makes to the window, as to VS Code.
    claude_ide: Option<claude_ide::ClaudeIde>,
    /// Edits Claude Code proposed, waiting for Accept or Reject.
    claude_diffs: Vec<claude_diff::ProposedEdit>,
    /// The web pages open in tabs, by the uri of their tab.
    web_pages: web_preview::WebPages,
    next_web_page: u64,
    /// Reads the open pages' address and title while any is open.
    web_watch: Option<Task<()>>,
    /// What the pages tell, by the uri of their tab, on its way here.
    web_events: Option<futures::channel::mpsc::UnboundedSender<(String, web::PageEvent)>>,
    /// The servers of `.claude/launch.json` started from here.
    dev_servers: Vec<dev_servers::DevServer>,
    /// Claude Code as a conversation, on the right.
    agent_panel: agent_panel::AgentPanel,
    /// The file icon theme of `workbench.iconTheme`; none uses Keel's icons.
    icon_theme: Option<Rc<extensions::icon_theme::IconTheme>>,
    /// Languages the running extensions add.
    extension_languages: Rc<extensions::languages::LanguageRegistry>,
    /// Keel's messages for the Output view: problems with the settings,
    /// extension logs and errors.
    output: Vec<(panel_views::OutputChannel, String)>,
    /// The channel the Output view shows.
    output_channel: panel_views::OutputChannel,
    /// The ports the terminals' programs listen on, looked up every few
    /// seconds while terminals are open.
    ports: Vec<terminal::ListeningPort>,
    watching_ports: bool,
    ports_task: Task<()>,
    documents: HashMap<String, OpenDocument>,
    panes: Vec<Pane>,
    active: usize,
    next_editor: u64,
    next_untitled: u64,
    extensions: Option<Extensions>,
    context: WhenContext,
    status_message: Option<String>,
    /// The indentation of documents, as their lines say or the user
    /// chose from the status bar, over the settings of their language.
    indent_overrides: HashMap<String, gpui_component::input::TabSize>,
    /// The keys of a chord waiting for its second key, as `⌘K`.
    pending_chord: Option<String>,
    /// Files Claude changed, marked in the Explorer until they are opened,
    /// as Cursor marks them.
    claude_touched: HashSet<PathBuf>,
    /// Lines marked with F3, kept with the session.
    bookmarks: Vec<crate::session::BookmarkState>,
    /// The editor and the part of it a dragged tab or file is over.
    tab_drop: Option<(usize, tabs::DropZone)>,
    /// Cmd+I under way: Claude rewriting lines in an editor.
    inline_edit: Option<claude_inline::InlineEdit>,
    /// The tests found in the files, and how their runs went.
    testing: testing::Testing,
    /// The tasks run, and their terminals.
    tasks: tasks::Tasks,
    /// The debugger: its sessions, breakpoints and console.
    debug: debug::Debugging,
    /// GitHub's pull requests.
    pulls: pull_requests::Pulls,
    discard_changes: bool,
    gutter_refresh: Task<()>,
    /// Whether the first frame was already drawn, for `KEEL_STARTUP_TIMING`.
    first_frame_drawn: bool,
    /// The selections extensions believe each editor has, by editor id.
    known_selections: HashMap<String, Value>,
    /// Holds the keyboard when no editor does, so shortcuts work on the
    /// welcome screen.
    focus_handle: gpui::FocusHandle,
    /// The Explorer: the project's tree, its rows as shown, the selected
    /// file or folder, and the name field when creating or renaming.
    tree: Option<files::FileTree>,
    tree_rows: Vec<files::Row>,
    tree_selection: Option<PathBuf>,
    tree_edit: Option<explorer::TreeEdit>,
    tree_focus: gpui::FocusHandle,
    /// Where each list of the sidebar is scrolled to, kept while another
    /// view is in front: the Explorer, Search, Source Control, and the
    /// views that scroll as a whole, such as Extensions.
    tree_scroll: gpui::UniformListScrollHandle,
    search_scroll: gpui::UniformListScrollHandle,
    scm_scroll: gpui::UniformListScrollHandle,
    side_scroll: gpui::ScrollHandle,
    /// What git says of each file and folder, for their colours.
    git_marks: git_marks::GitMarks,
    /// The notices shown lately, for the bell in the status bar.
    notices: notices::Notices,
    /// Git day by day: fetching by itself, the commits to push and pull,
    /// the last messages.
    git_daily: git_daily::GitDaily,
    /// Where you have been, for Back, Forward and Ctrl+Tab.
    nav: nav_history::NavHistory,
    /// What each editor shows on its text: brackets' colours, the word's
    /// places, the scrollbar's marks.
    decor: writing::DecorMap,
    /// The Explorer's selection of several rows, its clipboard, Undo and
    /// filter.
    tree_extras: explorer_more::TreeExtras,
    /// The symbols of the file in front, for the Outline section.
    outline: outline::Outline,
    /// A definition or the references, looked at in a frame.
    peek: Option<peek::Peek>,
    /// Watches the project for changes made outside Keel.
    watcher: Option<files::ProjectWatcher>,
    watching: Task<()>,
    /// The project's files for Quick Open, listed in the background.
    file_index: Option<std::sync::Arc<Vec<String>>>,
    indexing: Task<()>,
    /// The terminals of the bottom panel, and the one in front.
    terminals: Vec<terminals::TerminalTab>,
    active_terminal: usize,
    next_terminal_group: usize,
    /// The bottom panel's height, and whether it takes the editors' room.
    panel_height: f32,
    panel_maximized: bool,
    /// Claude Code's panel on the right: its width and its terminal.
    agent_width: f32,
    /// The sidebar's width, dragged from its edge.
    sidebar_width: f32,
    /// The page the Settings tab opens on: a counter that changes at each
    /// jump, and the extension whose settings to show, if any.
    settings_jump: (usize, Option<String>),
    /// The Settings tab: the page in view and where it was scrolled.
    settings_ui: settings_page::SettingsUi,
    /// The welcome of the first start, while it shows.
    intro: Option<intro::Intro>,
    /// «Prepara Keel», right after the welcome.
    setup: Option<setup_sheet::SetupSheet>,
    /// How installing the `keel` command went.
    shell_command: setup_sheet::CommandState,
    /// A new version of Keel offered in its window, and how far it got.
    update_offer: Option<updates::Offer>,
    /// Whether a check for updates asked from the Settings is running.
    checking_updates: bool,
    agent_terminal: Option<claude_code::AgentTerminal>,
    /// The staged text of files, for the margin, by path in the repository.
    git_baselines: HashMap<String, Option<String>>,
    /// The changed block under the cursor: pane and lines.
    hunk_bar: Option<(usize, usize, usize)>,
    /// Differences side by side, from `diffEditor.renderSideBySide`.
    diff_split: bool,
    /// Differences without the lines changed only in their spaces.
    diff_ignore_spaces: bool,
    /// What the clipboard held for Compare with Clipboard.
    clipboard_text: String,
    /// The project's git repository and the Source Control view.
    scm: source_control::SourceControl,
    /// The scripts of the project's `package.json`.
    npm_scripts: Option<npm_scripts::NpmScripts>,
    /// The NPM Scripts section is closed to its header.
    npm_collapsed: bool,
    /// The Graph section of Source Control is closed to its header.
    graph_collapsed: bool,
    /// The Graph section's height, dragged from the line above it.
    scm_graph_height: f32,
    /// The latest commits, for the Graph section of Source Control.
    scm_graph: scm_graph::SidebarGraph,
    /// The language servers of the open files.
    languages: language_servers::Languages,
    /// Their errors and warnings, as the Problems view lists them.
    problems: problems::ProblemsView,
    /// A snippet being filled in, and the snippet files read so far.
    snippet: Option<language_features::ActiveSnippet>,
    snippet_files: Rc<RefCell<language_features::SnippetFiles>>,
    /// Which of editor and preview scrolled the other last, and the top
    /// row each preview was last scrolled to.
    preview_sync: Option<(markdown_preview::SyncSide, std::time::Instant)>,
    preview_tops: HashMap<String, usize>,
    /// The files whose authors' column is on.
    blame: blame::BlameMap,
    /// The card of the blame the mouse rests on.
    blame_hover: blame_card::BlameHover,
    /// The types and lenses at the ends of lines.
    line_hints: line_hints::LineHints,
    /// Lines of a differences tab open to edit.
    diff_edit: Option<diff_edit::DiffEdit>,
    /// The commit chosen in Git Graph, shown under it.
    commit_view: Option<commit_view::CommitView>,
    /// The zoom of each image tab (fit when missing) and the images' sizes.
    image_zoom: HashMap<String, f32>,
    image_sizes: RefCell<HashMap<PathBuf, Option<(u32, u32)>>>,
    /// The signature shown above the cursor.
    signature: Option<signature_help::SignatureState>,
    signature_task: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl Workbench {
    pub fn new(
        opening: impl Into<Opening>,
        settings: Settings,
        extensions: Option<ExtensionSetup>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut subscriptions = Vec::new();
        // Keel's own file icons, until the extensions say otherwise.
        let icon_theme = contributions::initial_icon_theme(&settings);
        let this = cx.weak_entity();
        subscriptions.push(cx.intercept_keystrokes({
            let this = this.clone();
            move |event, window, cx| {
                let consumed = this
                    .update(cx, |this, cx| this.intercept_keystroke(event, window, cx))
                    .unwrap_or(false);
                if consumed {
                    cx.stop_propagation();
                }
            }
        }));
        subscriptions.push(cx.observe_window_activation(window, |this, window, cx| {
            // Leaving Keel keeps everything, and may save files.
            if !window.is_window_active() {
                this.auto_save_on(true, window, cx);
                this.persist_now(cx);
            }
            // Files may have changed in another app, such as Claude Code.
            if window.is_window_active() {
                crate::mac::attention_seen();
                // The chat in view is seen now.
                this.agent_panel.chat.unread = false;
                // The style too, saved in another editor.
                if crate::user_style::reload_if_changed(cx) {
                    this.style_changed(window, cx);
                }
                // What was copied in another app joins the history.
                clipboard_history::remember_clipboard(cx);
                crate::menus::set_auto_save(this.auto_save_is_on(), cx);
                this.project.refresh_branch();
                this.refresh_git(cx);
                this.refresh_tree(cx);
                this.index_files(cx);
                // A chat may have gone on in Claude Code elsewhere.
                if this.layout.agent && this.agent_panel.view == agent_panel::AgentView::Agent {
                    this.sync_agent_chat(window, cx);
                }
            }
        }));
        subscriptions.push(cx.observe_pending_input(window, |this, window, cx| {
            this.pending_input_changed(window, cx)
        }));
        subscriptions.push(cx.observe_window_appearance(window, |this, window, cx| {
            let choice = crate::theme::ThemeChoice::from_settings(&this.settings);
            if choice.follow_system {
                crate::theme::apply(&choice, Some(window), cx);
            }
        }));
        window.on_window_should_close(cx, {
            let this = this.clone();
            move |window, cx| {
                this.update(cx, |this, cx| {
                    let close = this.confirm(AfterConfirm::CloseWindow, window, cx);
                    if close {
                        this.before_close(cx);
                    }
                    close
                })
                .unwrap_or(true)
            }
        });

        let language = UiLanguage::from_setting(
            settings.string("keel.language"),
            UiLanguage::system_locale().as_deref(),
        );
        let mut warnings = settings.warnings.clone();
        // The first window says when the last run ended abruptly. Tests
        // never start the watch, so there is nothing to say.
        if let Some(unclean) = crate::crash::take_notice() {
            warnings.insert(0, language.strings().unclean_exit(unclean.log.as_deref()));
        }
        let status_message = warnings.first().cloned();
        let output = warnings
            .iter()
            .map(|warning| (panel_views::OutputChannel::Keel, warning.clone()))
            .collect();
        let (store, store_events) =
            extensions_view::ExtensionStore::new(language.strings(), window, cx);
        subscriptions.push(store_events);
        let (agent_panel, agent_events) =
            agent_panel::AgentPanel::new(language.strings(), window, cx);
        subscriptions.extend(agent_events);
        // Quitting may not drop the windows: Claude's announcement and the
        // adapter go away here.
        subscriptions.push(cx.on_app_quit(|this, _| {
            this.stop_claude();
            async {}
        }));
        let opening = opening.into();
        let project = Project::new(opening.root.clone());
        let word_wrap = settings
            .string("editor.wordWrap")
            .is_some_and(|wrap| wrap != "off");
        let font_size = editing::font_size_setting(&settings, cx);
        let look = look::Look::from_settings(&settings);
        let scm = source_control::SourceControl::new(
            project.root.as_deref(),
            language.strings(),
            window,
            cx,
        );
        let mut workbench = Self {
            settings,
            language,
            groups: Vec::new(),
            closed: Vec::new(),
            large_files_ok: Default::default(),
            search: Self::create_search_view(window, cx, language.strings()),
            find: Self::create_find_bar(window, cx, language.strings()),
            keys: Self::create_keybindings_view(window, cx, language.strings()),
            data_dir: None,
            restoring: false,
            session_task: Task::ready(()),
            backup_task: Task::ready(()),
            autosave_task: Task::ready(()),
            word_wrap,
            font_size,
            project,
            layout: Layout::default(),
            look,
            installed: Vec::new(),
            extension_state: Default::default(),
            extension_data: None,
            store,
            watchdog: Default::default(),
            claude_ide: None,
            claude_diffs: Vec::new(),
            web_pages: Default::default(),
            next_web_page: 0,
            web_watch: None,
            web_events: None,
            dev_servers: Vec::new(),
            icon_theme,
            agent_panel,
            extension_languages: Default::default(),
            output,
            output_channel: panel_views::OutputChannel::Keel,
            ports: Vec::new(),
            watching_ports: false,
            ports_task: Task::ready(()),
            documents: HashMap::new(),
            panes: Vec::new(),
            active: 0,
            next_editor: 1,
            next_untitled: 1,
            extensions: None,
            context: WhenContext::default(),
            status_message,
            indent_overrides: HashMap::new(),
            pending_chord: None,
            claude_touched: HashSet::new(),
            bookmarks: Vec::new(),
            tab_drop: None,
            inline_edit: None,
            testing: testing::Testing::default(),
            tasks: tasks::Tasks::default(),
            debug: debug::Debugging::default(),
            pulls: pull_requests::Pulls::default(),
            discard_changes: false,
            gutter_refresh: Task::ready(()),
            known_selections: HashMap::new(),
            focus_handle: cx.focus_handle(),
            tree: None,
            tree_rows: Vec::new(),
            tree_selection: None,
            tree_edit: None,
            tree_focus: cx.focus_handle(),
            tree_scroll: Default::default(),
            search_scroll: Default::default(),
            scm_scroll: Default::default(),
            side_scroll: Default::default(),
            git_marks: Default::default(),
            notices: Default::default(),
            git_daily: Default::default(),
            nav: Default::default(),
            outline: Default::default(),
            tree_extras: Default::default(),
            decor: Default::default(),
            peek: None,
            watcher: None,
            watching: Task::ready(()),
            file_index: None,
            indexing: Task::ready(()),
            terminals: Vec::new(),
            active_terminal: 0,
            next_terminal_group: 0,
            panel_height: terminals::PANEL_HEIGHT,
            panel_maximized: false,
            agent_width: claude_code::AGENT_WIDTH,
            sidebar_width: shell::SIDEBAR_WIDTH,
            settings_jump: (0, None),
            settings_ui: Default::default(),
            intro: None,
            setup: None,
            shell_command: setup_sheet::CommandState::Idle,
            update_offer: None,
            checking_updates: false,
            agent_terminal: None,
            npm_scripts: None,
            npm_collapsed: false,
            graph_collapsed: false,
            scm_graph_height: scm_graph::GRAPH_HEIGHT,
            scm_graph: Default::default(),
            scm,
            diff_split: true,
            diff_ignore_spaces: false,
            clipboard_text: String::new(),
            git_baselines: HashMap::new(),
            hunk_bar: None,
            first_frame_drawn: false,
            languages: language_servers::Languages::new(window, cx),
            problems: Default::default(),
            snippet: None,
            snippet_files: Default::default(),
            signature: None,
            signature_task: Task::ready(()),
            preview_sync: None,
            preview_tops: HashMap::new(),
            image_zoom: HashMap::new(),
            commit_view: None,
            blame: HashMap::new(),
            blame_hover: Default::default(),
            line_hints: Default::default(),
            diff_edit: None,
            image_sizes: RefCell::new(HashMap::new()),
            _subscriptions: subscriptions,
        };
        workbench.build_tree();
        workbench.refresh_npm_scripts();
        if let Some(root) = workbench.project.root.as_deref() {
            workbench.store.recommended = extensions_view::recommendations(root);
        }
        // Claude Code's chats in the project, for the Claude panel.
        workbench.read_claude_chats(cx);
        workbench.diff_split = workbench
            .settings
            .get("diffEditor.renderSideBySide")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        workbench.scm.by_folder = workbench.settings.string("scm.defaultViewMode") == Some("tree");
        workbench.refresh_git(cx);
        workbench.start_autofetch(window, cx);
        workbench.index_files(cx);
        workbench.watch_project(window, cx);
        workbench.data_dir = opening.data_dir.clone();
        workbench.snippet_files.borrow_mut().data_dir = workbench.data_dir.clone();
        workbench.restore(window, cx);
        if let Some(setup) = extensions {
            workbench.start_extensions(setup, window, cx);
        }
        if let Some(document) = opening.document {
            let uri = workbench.add_file_document(document);
            workbench.open_in_pane(&uri, 0, true, window, cx);
        } else if let Some(file) = opening.file {
            workbench.open_file(&file, window, cx);
        }
        if workbench.panes.is_empty() {
            workbench.focus_handle.focus(window, cx);
        }
        workbench.refresh_title(window);
        // What the style has to mend, and a start without it.
        workbench.log_style_problems(cx);
        if crate::user_style::skipped(cx) {
            let notice = workbench.strings().style_skipped.to_owned();
            workbench.log(notice.clone());
            workbench.status_message = Some(notice);
        }
        #[cfg(feature = "snapshots")]
        snapshots::measure_claude(window, cx);
        workbench
    }

    /// Whether the window shows nothing: no project and no files.
    pub fn is_blank(&self) -> bool {
        self.project.root.is_none() && self.documents.is_empty()
    }

    /// Opens a file in the active pane, or brings it forward if a pane
    /// already shows it. A missing file opens empty and is created on save.
    pub fn open_file(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        self.open_file_as(path, OpenAs::Normal, window, cx);
    }

    /// Opens a file in the active group, in a preview tab or a normal one.
    fn open_file_as(
        &mut self,
        path: &Path,
        open_as: OpenAs,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Seen: no longer marked as Claude's.
        self.claude_touched.remove(path);
        let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        let uri = Uri::file(&path).to_string();
        if !self.documents.contains_key(&uri) {
            if !self.large_file_ok(&path, open_as, window, cx) {
                return;
            }
            if let Err(message) = self.load_document(&path, window, cx) {
                self.report(message);
                cx.notify();
                return;
            }
        }
        let column = self.active.min(self.panes.len().saturating_sub(1));
        self.show_tab(&uri, column, open_as, true, window, cx);
    }

    /// Opens a new untitled document in the active pane.
    pub fn new_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let uri = self.add_untitled_document();
        let column = self.active.min(self.panes.len().saturating_sub(1));
        self.open_in_pane(&uri, column, true, window, cx);
    }

    /// Lets the user pick a recent project and opens it.
    fn choose_recent(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let projects = crate::recent::projects(cx);
        let strings = self.strings();
        if projects.is_empty() {
            self.status_message = Some(strings.no_recent_projects.to_owned());
            cx.notify();
            return;
        }
        let items = projects
            .iter()
            .map(|project| {
                let name = project
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_else(|| project.display().to_string());
                let mut item = PickItem::new(name);
                item.keywords.push(crate::recent::short_path(project));
                item
            })
            .collect();
        let title = Some(strings.open_recent_title.to_owned());
        let chosen = quick_pick::show(title, None, items, window, cx);
        cx.spawn_in(window, async move |_, cx| {
            if let Ok(Some(index)) = chosen.await {
                let path = projects[index].clone();
                let _ = cx.update(|_, cx| crate::windows::open(Some(path), cx));
            }
        })
        .detach();
    }

    fn strings(&self) -> &'static Strings {
        self.language.strings()
    }

    /// Indentation for files of `language_id`: `"[language]"` settings
    /// first, then VS Code's own default for the language (tabs in
    /// Makefiles, which need them), then the general settings.
    fn tab_size_for(&self, language_id: &str) -> gpui_component::input::TabSize {
        let tab_size = self
            .language_setting(language_id, "editor.tabSize")
            .and_then(|size| size.as_f64())
            .map_or(2, |size| size.clamp(1.0, 16.0) as usize);
        let insert_spaces = self
            .settings
            .get(&format!("[{language_id}]"))
            .and_then(|overrides| overrides.get("editor.insertSpaces"))
            .and_then(Value::as_bool)
            .or(match language_id {
                "makefile" => Some(false),
                _ => None,
            })
            .or_else(|| {
                self.settings
                    .get("editor.insertSpaces")
                    .and_then(Value::as_bool)
            });
        gpui_component::input::TabSize {
            tab_size,
            hard_tabs: insert_spaces == Some(false),
        }
    }

    /// Whether `uri` is the user's style.css.
    pub(super) fn is_user_style_uri(&self, uri: &str) -> bool {
        let Some(data) = &self.data_dir else {
            return false;
        };
        let Some(path) = Uri::parse(uri).and_then(|uri| uri.file_path()) else {
            return false;
        };
        let style = crate::paths::user_style_file(data);
        path == style
            || std::fs::canonicalize(&path)
                .ok()
                .zip(std::fs::canonicalize(&style).ok())
                .is_some_and(|(path, style)| path == style)
    }

    /// Adds a line to the Output view.
    fn log(&mut self, line: impl Into<String>) {
        self.log_to(panel_views::OutputChannel::Keel, line);
    }

    /// Shows a problem in the status bar and keeps it in the Output view.
    fn report(&mut self, message: String) {
        self.log(message.clone());
        self.status_message = Some(message);
    }

    /// The name shown for a document: its file name, or "Untitled 1".
    fn display_name(&self, document: &OpenDocument) -> String {
        match document.backing {
            Backing::Page(settings_view::PageKind::Settings) => {
                return self.strings().settings_tab_title.to_owned();
            }
            Backing::Page(settings_view::PageKind::Pulls) => {
                return self.strings().pulls_title_page.to_owned();
            }
            Backing::Page(settings_view::PageKind::Keybindings) => {
                return self.strings().keybindings_tab_title.to_owned();
            }
            Backing::Page(settings_view::PageKind::Web) => {
                return self.web_page_title(&document.uri);
            }
            Backing::Page(settings_view::PageKind::Customize) => {
                return self
                    .words("Personalizza Claude", "Customize Claude")
                    .to_owned();
            }
            Backing::Page(settings_view::PageKind::AgentChat) => return self.agent_title(),
            _ => {}
        }
        if document.uri == crate::licenses::URI {
            return self.strings().update_licenses.to_owned();
        }
        match document.uri.strip_prefix("untitled:Untitled-") {
            Some(number) => format!("{} {number}", self.strings().untitled),
            None => document.name(),
        }
    }

    // -----------------------------------------------------------------
    // Documents and panes

    fn add_file_document(&mut self, document: Document) -> String {
        let path =
            std::path::absolute(document.path()).unwrap_or_else(|_| document.path().to_path_buf());
        let uri = Uri::file(&path).to_string();
        let text = document.saved_text().to_owned();
        let language_id = self.language_id_for(&path);
        let uri = self.add_document(uri, Backing::File(document), language_id, text.clone());
        self.detect_indent(&uri, &text);
        uri
    }

    fn add_untitled_document(&mut self) -> String {
        let uri = format!("untitled:Untitled-{}", self.next_untitled);
        self.next_untitled += 1;
        self.add_document(
            uri,
            Backing::Untitled,
            "plaintext".to_owned(),
            String::new(),
        )
    }

    fn add_document(
        &mut self,
        uri: String,
        backing: Backing,
        language_id: String,
        text: String,
    ) -> String {
        self.notify_host(
            "documents/opened",
            json!({ "uri": uri, "languageId": language_id, "version": 1, "text": text, "isDirty": false }),
        );
        self.documents.insert(
            uri.clone(),
            OpenDocument {
                uri: uri.clone(),
                backing,
                language_id,
                version: 1,
                synced_text: text,
                modified: false,
            },
        );
        uri
    }

    fn pane_index(&self, uri: &str) -> Option<usize> {
        self.panes.iter().position(|pane| pane.uri == uri)
    }

    fn pane_by_editor_id(&self, editor_id: &str) -> Option<usize> {
        self.panes
            .iter()
            .position(|pane| pane.editor_id == editor_id)
    }

    /// Shows a loaded document in group `column`, creating the group when
    /// needed. Returns the editor id extensions know it by.
    fn open_in_pane(
        &mut self,
        uri: &str,
        column: usize,
        focus: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> String {
        self.show_tab(uri, column, OpenAs::Normal, focus, window, cx)
    }

    fn focus_pane(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.active = index;
        let editor = self.panes[index].editor.clone();
        editor.update(cx, |editor, cx| editor.focus(window, cx));
        self.reveal_active_in_tree(cx);
        self.ensure_line_blame(cx);
        self.note_active_editor(cx);
    }

    /// Closes the tab in view in group `index`, without asking.
    #[cfg(test)]
    fn close_pane(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(tab) = self.groups.get(index).map(|group| group.active) {
            self.close_tab_now(index, tab, window, cx);
        }
    }

    fn active_editor(&self) -> Option<Entity<EditorState>> {
        self.panes.get(self.active).map(|pane| pane.editor.clone())
    }

    fn active_editor_focused(&self, window: &Window, cx: &App) -> bool {
        self.panes
            .get(self.active)
            .is_some_and(|pane| pane.editor.read(cx).focus_handle(cx).is_focused(window))
    }

    /// Follows focus changes made by clicking into another pane.
    fn track_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let focused = self
            .panes
            .iter()
            .position(|pane| pane.editor.read(cx).focus_handle(cx).is_focused(window));
        if let Some(index) = focused.filter(|index| *index != self.active) {
            self.auto_save_on(false, window, cx);
            self.active = index;
            self.reveal_active_in_tree(cx);
            self.ensure_line_blame(cx);
            self.note_active_editor(cx);
            self.publish_editors(window, cx);
            self.refresh_title(window);
        }
    }

    /// Tells extensions about the new text of `uri`, unless they know it already.
    fn sync_document(&mut self, uri: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_document_from(uri, None, window, cx);
    }

    /// Takes the text of the editor that changed, `source` or the first
    /// one showing `uri`, into its document, and into the other editors
    /// showing the same file side by side.
    fn sync_document_from(
        &mut self,
        uri: &str,
        source: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(index) = source
            .and_then(|id| self.pane_by_editor_id(id))
            .or_else(|| self.pane_index(uri))
        else {
            return;
        };
        // The editor's file may have been renamed since it was created.
        let uri = self.panes[index].uri.clone();
        let uri = uri.as_str();
        let text = self.panes[index].editor.read(cx).value().to_string();
        let Some(document) = self.documents.get_mut(uri) else {
            return;
        };
        if text == document.synced_text {
            return;
        }
        document.version += 1;
        document.modified = match &document.backing {
            Backing::File(file) => file.is_modified(&text),
            Backing::Untitled => !text.is_empty(),
            Backing::Results(tab) => text != tab.saved,
            Backing::Extension
            | Backing::Image(_)
            | Backing::Diff(_)
            | Backing::Preview(_)
            | Backing::Pdf(_)
            | Backing::Graph(_)
            | Backing::ExtensionDetails(_)
            | Backing::Library
            | Backing::Page(_) => false,
        };
        let params = json!({
            "uri": uri,
            "version": document.version,
            "text": text,
            "isDirty": document.modified,
        });
        let old = std::mem::replace(&mut document.synced_text, text.clone());
        let modified = document.modified;
        self.shift_breakpoints(uri, &old, &text);
        self.notify_host("documents/changed", params);
        self.update_previews(uri, &text, cx);
        self.refresh_blame(uri, true, cx);
        // A completion picked from the menu is finished here, and the
        // signature follows typing.
        self.after_text_change(index, &old, &text, window, cx);
        self.signature_after_change(index, &old, &text, window, cx);
        // The underlines move with the text until the servers say more.
        if self.languages.diagnostics.contains_key(uri) {
            self.shift_problems(uri, &old, &text);
            let panes: Vec<usize> = (0..self.panes.len())
                .filter(|pane| self.panes[*pane].uri == uri)
                .collect();
            for pane in panes {
                self.underline_problems(pane, cx);
            }
        }
        self.backups_changed(cx);
        if modified {
            self.auto_save_after_change(window, cx);
        }
        // Editing a file keeps its preview tab.
        if modified {
            for tab in self
                .groups
                .iter_mut()
                .flat_map(|group| &mut group.tabs)
                .filter(|tab| tab.uri == uri)
            {
                tab.preview = false;
            }
        }
        let siblings: Vec<Entity<EditorState>> = self
            .panes
            .iter()
            .enumerate()
            .filter(|(other, pane)| *other != index && pane.uri == uri)
            .map(|(_, pane)| pane.editor.clone())
            .collect();
        for editor in siblings {
            tabs::replace_text(&editor, &text, window, cx);
        }
        self.schedule_gutter_refresh(window, cx);
        self.refresh_title(window);
        cx.notify();
    }

    fn selections_of(&self, index: usize, cx: &App) -> Value {
        let editor = self.panes[index].editor.read(cx);
        let text = editor.value().to_string();
        let range = editor.selected_range();
        let (anchor, active) = if editor.is_selection_reversed() {
            (range.end, range.start)
        } else {
            (range.start, range.end)
        };
        json!([{ "anchor": position::position_of(&text, anchor), "active": position::position_of(&text, active) }])
    }

    /// Tells extensions where an editor's cursor is, if they believe
    /// otherwise. Keel calls this after its own edits, before answering, and
    /// before running an extension command, since cursor moves by the user
    /// are not reported as they happen.
    fn publish_selection_if_changed(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.extensions.is_none() || index >= self.panes.len() {
            return;
        }
        let current = self.selections_of(index, cx);
        let editor_id = self.panes[index].editor_id.clone();
        if self.known_selections.get(&editor_id) == Some(&current) {
            return;
        }
        self.notify_host(
            "editors/selectionChanged",
            json!({ "id": editor_id, "selections": current, "kind": null }),
        );
        self.known_selections.insert(editor_id, current);
    }

    /// Sends the visible editors and the active one to extensions.
    fn publish_editors(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        // Tabs changed: keep the session a moment later.
        self.session_changed(cx);
        if self.extensions.is_none() {
            return;
        }
        let editors: Vec<Value> = self
            .panes
            .iter()
            .enumerate()
            .filter(|(_, pane)| {
                !matches!(
                    self.documents
                        .get(&pane.uri)
                        .map(|document| &document.backing),
                    Some(
                        Backing::Image(_)
                            | Backing::Diff(_)
                            | Backing::Preview(_)
                            | Backing::Pdf(_)
                    )
                )
            })
            .map(|(index, pane)| {
                json!({
                    "id": pane.editor_id,
                    "uri": pane.uri,
                    "viewColumn": index + 1,
                    "selections": self.selections_of(index, cx),
                })
            })
            .collect();
        for editor in &editors {
            if let Some(id) = editor["id"].as_str() {
                self.known_selections
                    .insert(id.to_owned(), editor["selections"].clone());
            }
        }
        let active = self
            .panes
            .get(self.active)
            .map(|pane| pane.editor_id.clone());
        self.notify_host(
            "editors/changed",
            json!({ "editors": editors, "activeId": active }),
        );
    }

    /// The window's title: the file and the project, as in VS Code.
    fn window_title(&self) -> String {
        let file = self
            .panes
            .get(self.active)
            .and_then(|pane| self.documents.get(&pane.uri))
            .map(|document| self.display_name(document));
        let project = self
            .project
            .root
            .as_ref()
            .map(|_| self.project.name.clone());
        match (file, project) {
            (Some(file), Some(project)) => format!("{file} — {project}"),
            (Some(name), None) | (None, Some(name)) => name,
            (None, None) => "Keel".to_owned(),
        }
    }

    fn refresh_title(&self, window: &mut Window) {
        window.set_window_title(&self.window_title());
        window.set_window_edited(self.has_unsaved_changes());
        let path = self
            .panes
            .get(self.active)
            .and_then(|pane| self.documents.get(&pane.uri))
            .and_then(|document| match &document.backing {
                Backing::File(file) => Some(file.path().to_path_buf()),
                _ => None,
            });
        window.set_document_path(path.as_deref());
    }

    fn has_unsaved_changes(&self) -> bool {
        self.documents.values().any(|document| {
            document.modified
                && matches!(
                    document.backing,
                    Backing::File(_) | Backing::Untitled | Backing::Results(_)
                )
        })
    }

    // -----------------------------------------------------------------
    // Saving, closing and quitting

    fn save(&mut self, _: &Save, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(uri) = self.panes.get(self.active).map(|pane| pane.uri.clone()) {
            self.save_document(&uri, None, window, cx);
        }
    }

    /// Saves a document, asking for a path if it is untitled, then runs
    /// `after` if the save went through.
    fn save_document(
        &mut self,
        uri: &str,
        after: Option<AfterConfirm>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(document) = self.documents.get(uri) else {
            return;
        };
        let text = document.synced_text.clone();
        match &document.backing {
            Backing::File(_) => self.save_with_participants(uri, after, window, cx),
            Backing::Untitled => self.save_as(uri.to_owned(), text, after, window, cx),
            Backing::Results(_) => self.save_search_results(uri, after, window, cx),
            Backing::Image(_)
            | Backing::Diff(_)
            | Backing::Preview(_)
            | Backing::Pdf(_)
            | Backing::Graph(_)
            | Backing::ExtensionDetails(_)
            | Backing::Library
            | Backing::Page(_) => {}
            Backing::Extension => {
                if let Some(extensions) = &self.extensions {
                    let write = extensions
                        .host
                        .call("fileSystem/writeFile", json!({ "uri": uri, "text": text }));
                    cx.spawn_in(window, async move |_, _| {
                        let _ = write.await;
                    })
                    .detach();
                }
            }
        }
    }

    fn save_as(
        &mut self,
        uri: String,
        text: String,
        after: Option<AfterConfirm>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A saved file suggests its own folder and name.
        let current = self
            .documents
            .get(&uri)
            .and_then(|document| document.disk_path())
            .map(Path::to_path_buf);
        let folder = current
            .as_ref()
            .and_then(|path| path.parent().map(Path::to_path_buf))
            .or_else(|| self.project.root.clone())
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("/"));
        let name = current
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| self.strings().untitled_file_name.to_owned());
        let chosen = cx.prompt_for_new_path(&folder, Some(&name));
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(path))) = chosen.await else {
                return;
            };
            this.update_in(cx, |this, window, cx| {
                let mut document = match Document::open(&path) {
                    Ok(document) => document,
                    Err(error) => {
                        let strings = this.strings();
                        let message = strings.could_not_use(&path.display().to_string());
                        show_error(&message, &error.to_string(), strings.ok, window, cx);
                        return;
                    }
                };
                if let Err(error) = document.save(&text) {
                    let strings = this.strings();
                    let message = strings.could_not_save(&document.file_name());
                    show_error(&message, &error.to_string(), strings.ok, window, cx);
                    return;
                }
                // The untitled buffer becomes the saved file, in the same tab.
                this.forget_backup(&uri);
                this.documents.remove(&uri);
                this.notify_host("documents/closed", json!({ "uri": uri }));
                let new_uri = this.add_file_document(document);
                this.retarget_uri(&uri, &new_uri);
                this.publish_editors(window, cx);
                this.refresh_title(window);
                cx.notify();
                if let Some(after) = after {
                    this.finish(after, window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn close_window(&mut self, _: &CloseWindow, window: &mut Window, cx: &mut Context<Self>) {
        if self.confirm(AfterConfirm::CloseWindow, window, cx) {
            self.before_close(cx);
            window.remove_window();
        }
    }

    /// Keeps the session before a window closes; unsaved changes the user
    /// chose not to save are dropped.
    fn before_close(&mut self, cx: &mut Context<Self>) {
        self.stop_claude();
        self.save_session_now(cx);
        self.save_terminal_contents(cx);
        if self.discard_changes {
            self.discard_backups();
        } else {
            self.write_backups_now();
        }
        crate::windows::window_closing(cx.entity_id(), cx);
    }

    /// Quits. With `files.hotExit` on, as by default in VS Code, nothing is
    /// asked: unsaved changes are kept and come back with their windows.
    fn quit(&mut self, _: &Quit, window: &mut Window, cx: &mut Context<Self>) {
        let hot_exit = self.settings.string("files.hotExit") != Some("off");
        if hot_exit && self.data_dir.is_some() {
            self.persist_now(cx);
            crate::windows::quit_keeping_everything(cx.entity_id(), cx);
            return;
        }
        if self.confirm(AfterConfirm::QuitApp, window, cx) {
            cx.quit();
        }
    }

    /// Returns `true` when it is safe to go ahead right away. Otherwise asks
    /// whether to save the changes, returns `false`, and finishes later.
    fn confirm(
        &mut self,
        after: AfterConfirm,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.discard_changes {
            return true;
        }
        let Some(uri) = self
            .documents
            .values()
            .find(|document| {
                document.modified
                    && matches!(
                        document.backing,
                        Backing::File(_) | Backing::Untitled | Backing::Results(_)
                    )
            })
            .map(|document| document.uri.clone())
        else {
            return true;
        };
        let strings = self.strings();
        let message = strings.save_changes(&self.display_name(&self.documents[&uri]));
        let answer = window.prompt(
            PromptLevel::Warning,
            &message,
            Some(strings.changes_lost),
            &[strings.save, strings.dont_save, strings.cancel],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            let Ok(choice) = answer.await else {
                return;
            };
            this.update_in(cx, |this, window, cx| match choice {
                0 => this.save_document(&uri, Some(after), window, cx),
                1 => {
                    this.discard_changes = true;
                    this.finish(after, window, cx);
                }
                _ => {}
            })
            .ok();
        })
        .detach();
        false
    }

    fn finish(&mut self, after: AfterConfirm, window: &mut Window, cx: &mut Context<Self>) {
        // Another file may still have unsaved changes.
        if !self.confirm(after, window, cx) {
            return;
        }
        match after {
            AfterConfirm::CloseWindow => {
                self.before_close(cx);
                window.remove_window();
            }
            AfterConfirm::CloseFolder => {
                self.before_close(cx);
                cx.dispatch_action(&NewWindow);
                window.remove_window();
            }
            AfterConfirm::QuitApp => cx.quit(),
        }
    }

    // -----------------------------------------------------------------
    // Command palette

    fn show_commands(&mut self, _: &ShowCommands, window: &mut Window, cx: &mut Context<Self>) {
        let strings = self.strings();
        let mut entries: Vec<(String, String)> = crate::keymap::COMMANDS
            .iter()
            .filter_map(|command| {
                Some((
                    command.id.to_owned(),
                    strings.command_title(command.id)?.to_owned(),
                ))
            })
            .collect();
        if let Some(extensions) = &self.extensions {
            entries.extend(extensions.titles.iter().cloned());
        }
        let items = entries
            .iter()
            .map(|(command, title)| {
                let mut item = PickItem::new(title.clone());
                item.keywords.push(command.clone());
                item
            })
            .collect();
        let chosen = quick_pick::show(
            None,
            Some(strings.type_a_command.to_owned()),
            items,
            window,
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Some(index)) = chosen.await else {
                return;
            };
            let command = entries[index].0.clone();
            this.update_in(cx, |this, window, cx| {
                if let Some(pane) = this.panes.get(this.active) {
                    let editor = pane.editor.clone();
                    editor.update(cx, |editor, cx| editor.focus(window, cx));
                }
                match crate::keymap::COMMANDS
                    .iter()
                    .find(|keel| keel.id == command)
                {
                    Some(keel) => window.dispatch_action((keel.action)(), cx),
                    None => this.run_extension_command(command, Vec::new(), window, cx),
                }
            })
            .ok();
        })
        .detach();
    }

    fn choose_language(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let items = vec![PickItem::new("Italiano"), PickItem::new("English")];
        let title = Some(self.strings().choose_language.to_owned());
        let chosen = quick_pick::show(title, None, items, window, cx);
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Some(index)) = chosen.await else {
                return;
            };
            let language = if index == 0 {
                UiLanguage::Italian
            } else {
                UiLanguage::English
            };
            this.update_in(cx, |this, window, cx| {
                this.set_language(language, window, cx)
            })
            .ok();
        })
        .detach();
    }

    fn choose_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let names = self.theme_names();
        let items = names
            .iter()
            .map(|name| PickItem::new(name.clone()))
            .collect();
        let title = Some(self.strings().choose_theme.to_owned());
        let chosen = quick_pick::show(title, None, items, window, cx);
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Some(index)) = chosen.await else {
                return;
            };
            this.update_in(cx, |this, window, cx| {
                this.set_theme(&names[index], window, cx)
            })
            .ok();
        })
        .detach();
    }

    /// Shows a theme at once and remembers it. When Keel follows macOS, the
    /// theme becomes the preferred one for its mode, light or dark.
    fn set_theme(&mut self, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut choice = crate::theme::ThemeChoice::from_settings(&self.settings);
        let key = if choice.follow_system {
            if crate::theme::is_dark(name, cx) {
                choice.dark = name.to_owned();
                "workbench.preferredDarkColorTheme"
            } else {
                choice.light = name.to_owned();
                "workbench.preferredLightColorTheme"
            }
        } else {
            choice.theme = name.to_owned();
            "workbench.colorTheme"
        };
        if let Err(error) = self.settings.update_user(key, Some(json!(name))) {
            self.report(error.to_string());
        }
        crate::theme::apply(&choice, Some(window), cx);
        cx.notify();
    }

    /// Switches the interface language at once and remembers it.
    fn set_language(&mut self, language: UiLanguage, window: &mut Window, cx: &mut Context<Self>) {
        self.language = language;
        if let Err(error) = self
            .settings
            .update_user("keel.language", Some(json!(language.code())))
        {
            self.report(error.to_string());
        }
        self.notify_host("env/changed", json!({ "language": language.code() }));
        crate::menus::set(language, cx);
        self.refresh_title(window);
        cx.notify();
    }

    // -----------------------------------------------------------------
    // Extensions

    fn start_extensions(
        &mut self,
        setup: ExtensionSetup,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ExtensionSetup {
            user_bindings,
            host,
            mut events,
            installed,
            data_dir,
            marketplace,
        } = setup;
        let host = Rc::new(host);
        let mut titles = Vec::new();
        let mut bindings = Vec::new();
        // Every one is listed; only those turned on for this project run.
        self.extension_data = Some(data_dir.clone());
        if self.store.client.is_none() {
            self.store.client = marketplace;
        }
        self.extension_state = crate::extension_state::ExtensionState::load(&data_dir);
        self.installed = installed.clone();
        self.check_extension_limits(cx);
        let installed: Vec<InstalledExtension> = installed
            .into_iter()
            .filter(|extension| self.extension_enabled(&extension.id()))
            .collect();
        // Themes, icons and languages, before files are told to extensions.
        self.apply_contributions(&installed, window, cx);
        for extension in &installed {
            for command in &extension.manifest.commands {
                let title = if command.title.is_empty() {
                    command.command.clone()
                } else {
                    command.title.clone()
                };
                titles.push((command.command.clone(), title));
            }
            bindings.extend(contributed_bindings(extension));
        }
        apply_user_bindings(&mut bindings, &user_bindings);
        // Extensions read the user's and the project's settings from the start.
        let mut workspace = self.settings.layer(settings::Source::VsCodeProject);
        workspace.extend(self.settings.layer(settings::Source::Project));
        let _ = host.notify(
            "configuration/changed",
            json!({
                "values": self.settings.merged(),
                "user": self.settings.layer(settings::Source::User),
                "workspace": workspace,
            }),
        );
        let _ = host.notify("env/changed", json!({ "language": self.language.code() }));
        let folders: Vec<String> = self
            .project
            .root
            .iter()
            .map(|root| Uri::file(root).to_string())
            .collect();
        let _ = host.notify("workspace/foldersChanged", json!({ "folders": folders }));
        self.extensions = Some(Extensions {
            host: host.clone(),
            commands: HashSet::new(),
            titles,
            bindings,
            decoration_types: HashMap::new(),
            completion_providers: Vec::new(),
            code_action_providers: Vec::new(),
            file_systems: HashSet::new(),
            content_providers: HashSet::new(),
            quick_diff: false,
            status_items: BTreeMap::new(),
        });
        self.watch_host(window, cx);

        cx.spawn_in(window, async move |this, cx| {
            while let Some(event) = events.next().await {
                let handled =
                    this.update_in(cx, |this, window, cx| this.on_host_event(event, window, cx));
                if handled.is_err() {
                    break;
                }
            }
        })
        .detach();

        // Files opened before the host started, or before a restart.
        for document in self.documents.values() {
            if matches!(
                document.backing,
                Backing::File(_) | Backing::Untitled | Backing::Extension
            ) {
                let _ = host.notify(
                    "documents/opened",
                    json!({
                        "uri": document.uri,
                        "languageId": document.language_id,
                        "version": document.version,
                        "text": document.synced_text,
                        "isDirty": document.modified,
                    }),
                );
            }
        }
        self.publish_editors(window, cx);
        // Once per window, as VS Code does at startup.
        let auto_check = self
            .settings
            .get("extensions.autoCheckUpdates")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        if auto_check && !self.store.checked_updates {
            self.check_extension_updates(false, window, cx);
        }

        let loads: Vec<_> = installed
            .iter()
            .map(|extension| {
                let storage = paths::extension_storage_dir(&data_dir, &extension.id());
                let starts_now = extension
                    .manifest
                    .activation_events
                    .iter()
                    .any(|event| event == "*" || event == "onStartupFinished");
                (
                    extension.id(),
                    host.load_extension(extension, &storage),
                    starts_now.then(|| host.activate(&extension.id())),
                )
            })
            .collect();
        cx.spawn_in(window, async move |this, cx| {
            for (id, load, activation) in loads {
                let result = match load.await {
                    Ok(()) => match activation {
                        Some(activation) => activation.await,
                        None => Ok(()),
                    },
                    Err(error) => Err(error),
                };
                if let Err(error) = result {
                    this.update_in(cx, |this, _, cx| {
                        this.status_message =
                            Some(format!("{id}: {}", first_line(&error.to_string())));
                        cx.notify();
                    })
                    .ok();
                }
            }
        })
        .detach();
    }

    fn notify_host(&self, method: &str, params: Value) {
        // The user's style.css is Keel's CSS, not a browser's: a CSS server
        // would mark Keel's own properties as mistakes.
        if !self.is_user_style_uri(params["uri"].as_str().unwrap_or_default()) {
            self.languages.document_event(method, &params);
        }
        if let Some(extensions) = &self.extensions {
            let _ = extensions.host.notify(method, params);
        }
    }

    fn reply(&self, id: u64, result: Result<Value, String>) {
        if let Some(extensions) = &self.extensions {
            let _ = extensions.host.reply(id, result);
        }
    }

    /// Runs an extension command, first telling extensions where the
    /// cursor is, since moving it is not reported as it happens.
    fn run_extension_command(
        &mut self,
        command: String,
        args: Vec<Value>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.extensions.is_none() {
            return;
        }
        self.publish_selection_if_changed(self.active, cx);
        let Some(extensions) = &self.extensions else {
            return;
        };
        let call = extensions.host.execute_command(&command, args);
        cx.spawn_in(window, async move |this, cx| {
            if let Err(error) = call.await {
                this.update_in(cx, |this, _, cx| {
                    this.status_message =
                        Some(format!("{command}: {}", first_line(&error.to_string())));
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    fn refresh_context(&mut self, window: &Window, cx: &App) {
        let focused = self.active_editor_focused(window, cx);
        let pane = self.panes.get(self.active);
        let document = pane.and_then(|pane| self.documents.get(&pane.uri));
        let uri = document.and_then(|document| Uri::parse(&document.uri));
        let menu_open =
            pane.is_some_and(|pane| EditorMode::is_context_menu_open(pane.editor.read(cx), cx));
        let context = &mut self.context;
        context.set("isMac", true);
        context.set("editorTextFocus", focused);
        context.set("editorFocus", focused);
        context.set("textInputFocus", focused);
        context.set("suggestWidgetVisible", menu_open);
        context.set(
            "editorLangId",
            document.map_or(String::new(), |document| document.language_id.clone()),
        );
        context.set(
            "resourceScheme",
            uri.as_ref().map_or(String::new(), |uri| uri.scheme.clone()),
        );
        let file_name = uri
            .as_ref()
            .map_or(String::new(), |uri| uri.file_name().to_owned());
        let extension = file_name
            .rfind('.')
            .map_or(String::new(), |dot| file_name[dot..].to_owned());
        context.set("resourceFilename", file_name);
        context.set("resourceExtname", extension);
    }

    /// Decides whether Keel or an extension handles a keystroke. Returns
    /// `true` when it must not reach the editor.
    fn intercept_keystroke(
        &mut self,
        event: &KeystrokeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let keystroke = &event.keystroke;
        if !keystroke.modifiers.modified() && self.commit_message_key(&keystroke.key, window, cx) {
            return true;
        }
        // The `/` and `@` menus of Claude's message box.
        if !keystroke.modifiers.modified() && self.composer_key(&keystroke.key, window, cx) {
            return true;
        }
        // ⌘D there dictates.
        if self.dictation_key(keystroke, window, cx) {
            return true;
        }
        // Esc closes a peek first, then the Explorer's filter.
        if keystroke.key == "escape"
            && !keystroke.modifiers.modified()
            && (self.close_peek(cx) || self.close_tree_filter(window, cx))
        {
            return true;
        }
        // Letters typed in the Explorer jump to a name, as in Finder.
        if self.tree_focus.is_focused(window)
            && self.tree_edit.is_none()
            && !keystroke.modifiers.modified()
            && self.tree_type_ahead(&keystroke.key, cx)
        {
            return true;
        }
        // A quote or a bracket typed over a selection surrounds it.
        if self.active_editor_focused(window, cx)
            && !keystroke.modifiers.platform
            && !keystroke.modifiers.control
            && !keystroke.modifiers.alt
            && let Some(typed) = keystroke.key_char.clone()
            && self.surround_selection(&typed, window, cx)
        {
            return true;
        }
        if self.active_editor_focused(window, cx) {
            self.track_completion_keys(keystroke, cx);
            let menu_open = self
                .active_editor()
                .is_some_and(|editor| editor.read(cx).completion_menu_state().open);
            let modifiers = keystroke.modifiers;
            // Tab moves through a snippet's places, unless the menu wants it.
            if keystroke.key == "tab"
                && !menu_open
                && !modifiers.platform
                && !modifiers.control
                && !modifiers.alt
                && self.snippet.is_some()
                && self.move_in_snippet(!modifiers.shift, window, cx)
            {
                return true;
            }
            if keystroke.key == "escape" && !modifiers.modified() {
                self.close_signature_help(cx);
                if !menu_open {
                    self.snippet = None;
                }
            }
        }
        // Typing `>` in JSX or HTML closes the tag, as in VS Code.
        if keystroke.key_char.as_deref() == Some(">")
            && !keystroke.modifiers.platform
            && !keystroke.modifiers.control
            && !keystroke.modifiers.alt
            && self.active_editor_focused(window, cx)
            && self.close_tag(window, cx)
        {
            return true;
        }
        // Escape leaves the Explorer's name field without changing anything.
        if self.tree_edit.is_some()
            && event.keystroke.key == "escape"
            && !event.keystroke.modifiers.modified()
        {
            self.finish_tree_edit(false, window, cx);
            return true;
        }
        if self.extensions.is_none() || window.has_active_dialog(cx) {
            return false;
        }
        self.track_focus(window, cx);
        self.refresh_context(window, cx);
        let keystroke = &event.keystroke;
        let Some(extensions) = &self.extensions else {
            return false;
        };
        // Like VS Code, the binding registered last wins.
        let binding = extensions.bindings.iter().rev().find(|binding| {
            same_keystroke(&binding.keystroke, keystroke) && binding.when.evaluate(&self.context)
        });
        if let Some(binding) = binding {
            let command = binding.command.clone();
            let args = binding.args.clone().into_iter().collect();
            self.run_extension_command(command, args, window, cx);
            return true;
        }
        if extensions.commands.contains("type")
            && self.active_editor_focused(window, cx)
            && let Some(text) = typed_text(keystroke)
        {
            self.run_extension_command(
                "type".to_owned(),
                vec![json!({ "text": text })],
                window,
                cx,
            );
            return true;
        }
        false
    }

    fn on_host_event(&mut self, event: HostEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            HostEvent::Notify { method, params } => self.on_notify(&method, params, window, cx),
            HostEvent::Call { id, method, params } => self.on_call(id, &method, params, window, cx),
        }
    }

    fn on_notify(
        &mut self,
        method: &str,
        params: Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(extensions) = self.extensions.as_mut() else {
            return;
        };
        match method {
            "log" => {
                let line = format!(
                    "[{}] {}",
                    params["level"].as_str().unwrap_or("info"),
                    params["message"].as_str().unwrap_or_default()
                );
                eprintln!("keel: extension {line}");
                self.log_to(panel_views::OutputChannel::Extensions, line);
            }
            "commands/registered" => {
                if let Some(command) = params["command"].as_str() {
                    extensions.commands.insert(command.to_owned());
                }
            }
            "commands/unregistered" => {
                if let Some(command) = params["command"].as_str() {
                    extensions.commands.remove(command);
                }
            }
            "extensions/activationFailed" => {
                let id = params["id"].as_str().unwrap_or_default();
                let error = first_line(params["error"].as_str().unwrap_or_default());
                let message = self.strings().could_not_start(id, error);
                self.report(message);
            }
            "decorations/createType" => {
                if let Some(key) = params["key"].as_str() {
                    extensions
                        .decoration_types
                        .insert(key.to_owned(), params["options"].clone());
                }
            }
            "decorations/disposeType" => {
                if let Some(key) = params["key"].as_str() {
                    extensions.decoration_types.remove(key);
                    for pane in &mut self.panes {
                        if let Some(collection) = pane.decorations.remove(key) {
                            collection.clear(cx);
                        }
                    }
                }
            }
            "editor/setDecorations" => self.set_decorations(&params, cx),
            "editor/setSelections" => self.set_selections(&params, cx),
            "editor/revealRange" => self.reveal_range(&params, window, cx),
            "fileSystem/registered" => {
                if let Some(scheme) = params["scheme"].as_str() {
                    extensions.file_systems.insert(scheme.to_owned());
                }
            }
            "contentProvider/registered" => {
                if let Some(scheme) = params["scheme"].as_str() {
                    extensions.content_providers.insert(scheme.to_owned());
                }
            }
            "contentProvider/changed" => self.schedule_gutter_refresh(window, cx),
            "completion/registered" => {
                let id = params["id"].as_u64().unwrap_or_default();
                let triggers = params["triggerCharacters"]
                    .as_array()
                    .map(|list| {
                        list.iter()
                            .filter_map(|value| value.as_str().map(str::to_owned))
                            .collect()
                    })
                    .unwrap_or_default();
                extensions
                    .completion_providers
                    .push((id, params["selector"].clone(), triggers));
                for index in 0..self.panes.len() {
                    self.install_completions(index, cx);
                }
            }
            "codeActions/registered" => {
                let id = params["id"].as_u64().unwrap_or_default();
                extensions
                    .code_action_providers
                    .push((id, params["selector"].clone()));
                for index in 0..self.panes.len() {
                    self.install_completions(index, cx);
                }
            }
            "codeActions/unregistered" => {
                let id = params["id"].as_u64().unwrap_or_default();
                extensions
                    .code_action_providers
                    .retain(|(other, _)| *other != id);
            }
            "diagnostics/set" => self.set_extension_diagnostics(&params, cx),
            "diagnostics/clear" => {
                let owner = params["owner"].as_str().map(str::to_owned);
                self.clear_extension_diagnostics(Some(owner.as_deref().unwrap_or_default()), cx);
            }
            "completion/unregistered" => {
                let id = params["id"].as_u64().unwrap_or_default();
                extensions
                    .completion_providers
                    .retain(|(other, _, _)| *other != id);
            }
            "scm/quickDiffProvider" => {
                extensions.quick_diff = params["active"].as_bool().unwrap_or(false);
                self.schedule_gutter_refresh(window, cx);
            }
            "scm/disposed" => {
                extensions.quick_diff = false;
                for pane in &mut self.panes {
                    if let Some(gutter) = pane.gutter.take() {
                        gutter.clear(cx);
                    }
                }
            }
            "statusBar/update" => {
                if let Some(id) = params["id"].as_str() {
                    extensions.status_items.insert(
                        id.to_owned(),
                        StatusItem {
                            text: params["text"].as_str().unwrap_or_default().to_owned(),
                            right: params["alignment"].as_i64() == Some(2),
                            priority: params["priority"].as_f64().unwrap_or(0.0),
                            visible: params["visible"].as_bool().unwrap_or(false),
                        },
                    );
                }
            }
            "statusBar/remove" => {
                if let Some(id) = params["id"].as_str() {
                    extensions.status_items.remove(id);
                }
            }
            "window/statusBarMessage" => {
                let text = params["text"].as_str().unwrap_or_default();
                self.status_message = (!text.is_empty()).then(|| text.to_owned());
            }
            _ => {}
        }
        cx.notify();
    }

    fn on_call(
        &mut self,
        id: u64,
        method: &str,
        params: Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match method {
            "commands/executeHost" => {
                let command = params["command"].as_str().unwrap_or_default().to_owned();
                let args = params["args"].as_array().cloned().unwrap_or_default();
                let result = self.execute_host_command(&command, &args, window, cx);
                self.reply(id, result);
            }
            "workspace/applyEdit" => {
                let mut result = Ok(json!(true));
                for entry in params["entries"].as_array().into_iter().flatten() {
                    let uri = entry["uri"].as_str().unwrap_or_default();
                    let edits = entry["edits"].as_array().cloned().unwrap_or_default();
                    if let Err(error) = self.apply_edits(uri, &edits, window, cx) {
                        result = Err(error);
                    }
                }
                self.reply(id, result.map(|_| json!(true)));
            }
            "workspace/openTextDocument" => {
                let uri = params["uri"].as_str().unwrap_or_default().to_owned();
                self.ensure_loaded(uri, window, cx, move |this, uri, _, _| {
                    this.reply(id, uri.map(|uri| json!(uri)));
                });
            }
            "window/showTextDocument" => {
                let uri = params["uri"].as_str().unwrap_or_default().to_owned();
                let view_column = params["viewColumn"].as_i64();
                let preserve_focus = params["preserveFocus"].as_bool().unwrap_or(false);
                self.ensure_loaded(uri, window, cx, move |this, uri, window, cx| match uri {
                    Ok(uri) => {
                        let column = match view_column {
                            Some(-2) => this.active + 1,
                            Some(column) if column >= 1 => (column - 1) as usize,
                            _ => this.active,
                        };
                        let editor_id =
                            this.open_in_pane(&uri, column, !preserve_focus, window, cx);
                        this.reply(id, Ok(json!(editor_id)));
                    }
                    Err(error) => this.reply(id, Err(error)),
                });
            }
            "window/closeTabs" => {
                let uris: Vec<String> = params["tabs"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|tab| tab["input"]["uri"].as_str().map(str::to_owned))
                    .collect();
                for uri in uris {
                    while let Some((group, tab)) = self.find_tab(&uri, self.active) {
                        self.close_tab_now(group, tab, window, cx);
                    }
                }
                self.reply(id, Ok(json!(true)));
            }
            "languages/setTextDocumentLanguage" => {
                let uri = params["uri"].as_str().unwrap_or_default();
                let language_id = params["languageId"]
                    .as_str()
                    .unwrap_or("plaintext")
                    .to_owned();
                if let Some(document) = self.documents.get_mut(uri) {
                    document.language_id = language_id.clone();
                }
                if let Some(index) = self.pane_index(uri) {
                    let language = Language::for_vscode_id(&language_id);
                    self.panes[index].editor.update(cx, |editor, cx| {
                        editor.set_highlighter(language.highlighter_name(), cx)
                    });
                    self.install_completions(index, cx);
                }
                self.notify_host(
                    "documents/changed",
                    json!({ "uri": uri, "languageId": language_id }),
                );
                self.reply(id, Ok(json!(true)));
            }
            "documents/save" => {
                let uri = params["uri"].as_str().unwrap_or_default().to_owned();
                self.save_document(&uri, None, window, cx);
                self.reply(id, Ok(json!(true)));
            }
            "window/showMessage" => self.show_message(id, &params, window, cx),
            "window/showQuickPick" => {
                let items = params["items"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|item| {
                        let mut pick = PickItem::new(item["label"].as_str().unwrap_or_default());
                        for key in ["description", "detail"] {
                            if let Some(text) = item[key].as_str() {
                                pick.keywords.push(text.to_owned());
                            }
                        }
                        pick
                    })
                    .collect();
                let options = &params["options"];
                let many = options["canPickMany"].as_bool().unwrap_or(false);
                let chosen = quick_pick::show(
                    options["title"].as_str().map(str::to_owned),
                    options["placeHolder"].as_str().map(str::to_owned),
                    items,
                    window,
                    cx,
                );
                cx.spawn_in(window, async move |this, cx| {
                    let choice = chosen.await.ok().flatten();
                    this.update(cx, |this, _| {
                        let result = match choice {
                            Some(index) if many => json!([index]),
                            Some(index) => json!(index),
                            None => Value::Null,
                        };
                        this.reply(id, Ok(result));
                    })
                    .ok();
                })
                .detach();
            }
            "configuration/update" => {
                let key = params["key"].as_str().unwrap_or_default().to_owned();
                let value = (!params["value"].is_null()).then(|| params["value"].clone());
                // The project's settings when one is open, as in VS Code.
                let project = params["target"] != "global" && self.settings.has_project();
                let saved = if project {
                    self.settings.update_project(&key, value)
                } else {
                    self.settings.update_user(&key, value)
                };
                let result = saved
                    // What wins now, which a project's `.keel` file may decide.
                    .map(|()| json!({ "value": self.settings.get(&key).cloned().unwrap_or(Value::Null) }))
                    .map_err(|error| error.to_string());
                if result.is_ok() {
                    self.language_settings_changed();
                    cx.notify();
                }
                self.reply(id, result);
            }
            "env/readClipboard" => {
                let text = cx
                    .read_from_clipboard()
                    .and_then(|item| item.text())
                    .unwrap_or_default();
                self.reply(id, Ok(json!(text)));
            }
            "env/writeClipboard" => {
                let text = params["text"].as_str().unwrap_or_default().to_owned();
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
                self.reply(id, Ok(Value::Null));
            }
            "env/openExternal" => {
                if let Some(uri) = params["uri"].as_str() {
                    cx.open_url(uri);
                }
                self.reply(id, Ok(json!(true)));
            }
            _ => self.reply(id, Err(format!("Keel does not support {method} yet"))),
        }
    }

    fn execute_host_command(
        &mut self,
        command: &str,
        args: &[Value],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<Value, String> {
        match command {
            "setContext" => {
                let key = args.first().and_then(Value::as_str).unwrap_or_default();
                match args.get(1) {
                    None | Some(Value::Null) => self.context.remove(key),
                    Some(value) => self.context.set(key, value.clone()),
                }
                Ok(Value::Null)
            }
            "default:type" => {
                let text = args
                    .first()
                    .and_then(|arg| arg["text"].as_str())
                    .unwrap_or_default()
                    .to_owned();
                if let Some(index) = self.panes.get(self.active).map(|_| self.active) {
                    let editor = self.panes[index].editor.clone();
                    editor.update(cx, |editor, cx| {
                        editor.replace_text_in_range(None, &text, window, cx)
                    });
                    let uri = self.panes[index].uri.clone();
                    self.sync_document(&uri, window, cx);
                    self.publish_selection_if_changed(index, cx);
                }
                Ok(Value::Null)
            }
            "hideSuggestWidget" => {
                if let Some(editor) = self.active_editor() {
                    editor.update(cx, EditorMode::hide_context_menu);
                }
                Ok(Value::Null)
            }
            "editor.action.triggerSuggest" => {
                if let Some(editor) = self.active_editor() {
                    editor.update(cx, |editor, cx| editor.show_completions(window, cx));
                }
                Ok(Value::Null)
            }
            "undo" => {
                window.dispatch_action(Box::new(Undo), cx);
                Ok(Value::Null)
            }
            "redo" => {
                window.dispatch_action(Box::new(Redo), cx);
                Ok(Value::Null)
            }
            "workbench.action.openSettings" => {
                self.open_page(settings_view::PageKind::Settings, window, cx);
                Ok(Value::Null)
            }
            _ => Err(format!("command '{command}' not found")),
        }
    }

    fn show_message(
        &mut self,
        id: u64,
        params: &Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let message = params["message"].as_str().unwrap_or_default().to_owned();
        let items: Vec<String> = params["items"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|item| item.as_str().map(str::to_owned))
            .collect();
        let modal = params["modal"].as_bool().unwrap_or(false);
        // As in VS Code, a message that is not modal is a notice in the
        // corner, with the extension's buttons; closing it answers nothing.
        if !modal {
            // The same words again and again can be told to stay away.
            let hide_key = format!("extension:{message}");
            let mut notice = match params["severity"].as_str() {
                Some("error") => notices::Notice::error(message),
                Some("warning") => notices::Notice::warning(message),
                _ => notices::Notice::info(message),
            }
            .can_hide(hide_key);
            let answered = Rc::new(std::cell::Cell::new(items.is_empty()));
            if items.is_empty() {
                self.reply(id, Ok(Value::Null));
            }
            for (index, item) in items.iter().enumerate() {
                let answered = answered.clone();
                notice = notice.action(item.clone(), move |this, _, _| {
                    if !answered.replace(true) {
                        this.reply(id, Ok(json!(index)));
                    }
                });
            }
            notice = notice.on_close(move |this, _, _| {
                if !answered.replace(true) {
                    this.reply(id, Ok(Value::Null));
                }
            });
            self.notify_user(notice, window, cx);
            return;
        }
        let level = match params["severity"].as_str() {
            Some("error") => PromptLevel::Critical,
            Some("warning") => PromptLevel::Warning,
            _ => PromptLevel::Info,
        };
        let mut buttons: Vec<&str> = items.iter().map(String::as_str).collect();
        buttons.push(self.strings().cancel);
        let answer = window.prompt(level, &message, params["detail"].as_str(), &buttons, cx);
        let count = items.len();
        cx.spawn_in(window, async move |this, cx| {
            let choice = answer.await.ok().filter(|index| *index < count);
            this.update(cx, |this, _| {
                this.reply(id, Ok(choice.map_or(Value::Null, |index| json!(index))))
            })
            .ok();
        })
        .detach();
    }

    /// Loads a document if Keel does not have it yet, then calls `done` with
    /// its URI. Documents of extension file systems are read through the host.
    fn ensure_loaded(
        &mut self,
        uri: String,
        window: &mut Window,
        cx: &mut Context<Self>,
        done: impl FnOnce(&mut Self, Result<String, String>, &mut Window, &mut Context<Self>) + 'static,
    ) {
        if self.documents.contains_key(&uri) {
            done(self, Ok(uri), window, cx);
            return;
        }
        let Some(parsed) = Uri::parse(&uri) else {
            done(self, Err(format!("not a valid URI: {uri}")), window, cx);
            return;
        };
        if let Some(path) = parsed.file_path() {
            let result = Document::open(&path)
                .map(|document| self.add_file_document(document))
                .map_err(|error| error.to_string());
            done(self, result, window, cx);
            return;
        }
        let Some(extensions) = &self.extensions else {
            done(
                self,
                Err(format!("no extension provides {uri}")),
                window,
                cx,
            );
            return;
        };
        let read = if extensions.file_systems.contains(&parsed.scheme) {
            Some(
                extensions
                    .host
                    .call("fileSystem/readFile", json!({ "uri": uri })),
            )
        } else if extensions.content_providers.contains(&parsed.scheme) {
            Some(
                extensions
                    .host
                    .call("contentProvider/provide", json!({ "uri": uri })),
            )
        } else {
            None
        };
        let Some(read) = read else {
            done(
                self,
                Err(format!(
                    "no extension provides {}: documents",
                    parsed.scheme
                )),
                window,
                cx,
            );
            return;
        };
        let language_id = self.language_id_for(std::path::Path::new(&parsed.path));
        cx.spawn_in(window, async move |this, cx| {
            let result = read.await;
            this.update_in(cx, |this, window, cx| match result {
                Ok(value) => {
                    let text = value["text"]
                        .as_str()
                        .or(value.as_str())
                        .unwrap_or_default()
                        .to_owned();
                    let uri = this.add_document(uri, Backing::Extension, language_id, text);
                    done(this, Ok(uri), window, cx);
                }
                Err(error) => done(this, Err(error.to_string()), window, cx),
            })
            .ok();
        })
        .detach();
    }

    /// Applies an extension's edits, given in VS Code positions of the text
    /// before the edit, then tells extensions about the new text.
    fn apply_edits(
        &mut self,
        uri: &str,
        edits: &[Value],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let Some(index) = self.pane_index(uri) else {
            let Some(document) = self.documents.get_mut(uri) else {
                return Err(format!("{uri} is not open"));
            };
            let mut text = document.synced_text.clone();
            for (range, new_text) in byte_edits(&text, edits).into_iter().rev() {
                text.replace_range(range, &new_text);
            }
            document.synced_text = text.clone();
            document.version += 1;
            let version = document.version;
            self.notify_host(
                "documents/changed",
                json!({ "uri": uri, "version": version, "text": text, "isDirty": false }),
            );
            return Ok(());
        };
        let editor = self.panes[index].editor.clone();
        editor.update(cx, |editor, cx| {
            let text = editor.value().to_string();
            let edits = byte_edits(&text, edits);
            let selection = editor.selected_range();
            let reversed = editor.is_selection_reversed();
            for (range, new_text) in edits.iter().rev() {
                editor.set_selected_range(range.clone(), cx);
                editor.replace(new_text.clone(), window, cx);
            }
            let start = map_offset(selection.start, &edits);
            let end = map_offset(selection.end, &edits);
            editor.set_selected_range_with_direction(start..end, reversed, cx);
        });
        self.sync_document(uri, window, cx);
        self.publish_selection_if_changed(index, cx);
        Ok(())
    }

    fn set_selections(&mut self, params: &Value, cx: &mut Context<Self>) {
        let Some(index) = params["editorId"]
            .as_str()
            .and_then(|id| self.pane_by_editor_id(id))
        else {
            return;
        };
        let selections: Vec<(Position, Position)> = params["selections"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|selection| {
                let anchor = serde_json::from_value(selection["anchor"].clone()).ok()?;
                let active = serde_json::from_value(selection["active"].clone()).ok()?;
                Some((anchor, active))
            })
            .collect();
        let editor = self.panes[index].editor.clone();
        editor.update(cx, |editor, cx| {
            let text = editor.value().to_string();
            for (number, (anchor, active)) in selections.iter().enumerate() {
                let anchor = position::offset_of(&text, *anchor);
                let active = position::offset_of(&text, *active);
                let range = anchor.min(active)..anchor.max(active);
                if number == 0 {
                    editor.set_selected_range_with_direction(range, active < anchor, cx);
                } else {
                    editor.add_selection(range, cx);
                }
            }
        });
        // What the editor now has, after clipping, is what extensions know.
        let current = self.selections_of(index, cx);
        self.known_selections
            .insert(self.panes[index].editor_id.clone(), current);
    }

    fn reveal_range(&mut self, params: &Value, window: &mut Window, cx: &mut Context<Self>) {
        let Some(index) = params["editorId"]
            .as_str()
            .and_then(|id| self.pane_by_editor_id(id))
        else {
            return;
        };
        if index != self.active || !self.active_editor_focused(window, cx) {
            return;
        }
        // Scrolling follows the cursor; re-placing an empty cursor brings it into view.
        let editor = self.panes[index].editor.clone();
        editor.update(cx, |editor, cx| {
            let range = editor.selected_range();
            if range.is_empty() {
                let text = editor.value().to_string();
                let line_position = position::position_of(&text, range.start);
                let line_start = position::offset_of(&text, Position::new(line_position.line, 0));
                let column = text[line_start..range.start].chars().count() as u32;
                editor.set_cursor_position(
                    lsp_types::Position::new(line_position.line, column),
                    window,
                    cx,
                );
            }
        });
    }

    fn set_decorations(&mut self, params: &Value, cx: &mut Context<Self>) {
        let Some(extensions) = &self.extensions else {
            return;
        };
        let key = params["key"].as_str().unwrap_or_default().to_owned();
        let Some(options) = extensions.decoration_types.get(&key) else {
            return;
        };
        let style = decoration_style(options, cx);
        let Some(index) = params["editorId"]
            .as_str()
            .and_then(|id| self.pane_by_editor_id(id))
        else {
            return;
        };
        let editor = self.panes[index].editor.clone();
        let text = editor.read(cx).value().to_string();
        let decorations: Vec<TextDecoration> = params["ranges"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|item| {
                let start = serde_json::from_value(item["range"]["start"].clone()).ok()?;
                let end = serde_json::from_value(item["range"]["end"].clone()).ok()?;
                let range = position::offset_of(&text, start)..position::offset_of(&text, end);
                (!range.is_empty()).then(|| TextDecoration::new(range, style))
            })
            .collect();
        let pane = &mut self.panes[index];
        match pane.decorations.get(&key) {
            Some(collection) => collection.set(decorations, cx),
            None => {
                let collection = editor.update(cx, |editor, cx| {
                    editor.create_decorations_collection(decorations, cx)
                });
                pane.decorations.insert(key, collection);
            }
        }
    }

    /// Gives a pane's editor its completions: from the language servers,
    /// snippets, and the extensions that provide them for its document.
    fn install_completions(&mut self, index: usize, cx: &mut Context<Self>) {
        let extension = self.extension_completions(index);
        self.install_language_features(index, extension, cx);
    }

    /// The extensions' completion provider for pane `index`, if any matches.
    fn extension_completions(&self, index: usize) -> Option<ExtensionCompletions> {
        let extensions = self.extensions.as_ref()?;
        let pane = self.panes.get(index)?;
        let document = self.documents.get(&pane.uri)?;
        let scheme = Uri::parse(&document.uri)
            .map(|uri| uri.scheme)
            .unwrap_or_default();
        let matching: Vec<&(u64, Value, Vec<String>)> = extensions
            .completion_providers
            .iter()
            .filter(|(_, selector, _)| selector_matches(selector, &scheme, &document.language_id))
            .collect();
        if matching.is_empty() {
            return None;
        }
        Some(ExtensionCompletions {
            host: extensions.host.clone(),
            uri: pane.uri.clone(),
            triggers: matching
                .iter()
                .flat_map(|(_, _, triggers)| triggers.clone())
                .collect(),
        })
    }

    /// Recomputes the green "added lines" bars shortly after the last change.
    fn schedule_gutter_refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Without an extension's quick diff, the margin shows git's changes.
        let Some(extensions) = self
            .extensions
            .as_ref()
            .filter(|extensions| extensions.quick_diff)
        else {
            self.schedule_git_gutter(cx);
            return;
        };
        let host = extensions.host.clone();
        let content_providers = extensions.content_providers.clone();
        let uris: Vec<String> = self
            .panes
            .iter()
            .filter(|pane| {
                !matches!(
                    self.documents
                        .get(&pane.uri)
                        .map(|document| &document.backing),
                    Some(
                        Backing::Image(_)
                            | Backing::Diff(_)
                            | Backing::Preview(_)
                            | Backing::Pdf(_)
                    )
                )
            })
            .map(|pane| pane.uri.clone())
            .collect();
        self.gutter_refresh = cx.spawn_in(window, async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(120))
                .await;
            for uri in uris {
                let Ok(original) = host
                    .call("scm/originalResource", json!({ "uri": uri }))
                    .await
                else {
                    continue;
                };
                let Some(original) = original.as_str().map(str::to_owned) else {
                    continue;
                };
                let scheme = Uri::parse(&original)
                    .map(|uri| uri.scheme)
                    .unwrap_or_default();
                let baseline = if content_providers.contains(&scheme) {
                    host.call("contentProvider/provide", json!({ "uri": original }))
                        .await
                        .ok()
                        .and_then(|value| value.as_str().map(str::to_owned))
                } else {
                    Uri::parse(&original)
                        .and_then(|uri| uri.file_path())
                        .and_then(|path| std::fs::read_to_string(path).ok())
                };
                let Some(baseline) = baseline else {
                    continue;
                };
                this.update(cx, |this, cx| this.set_gutter(&uri, &baseline, cx))
                    .ok();
            }
        });
    }

    fn set_gutter(&mut self, uri: &str, baseline: &str, cx: &mut Context<Self>) {
        let Some(index) = self.pane_index(uri) else {
            return;
        };
        let editor = self.panes[index].editor.clone();
        let text = editor.read(cx).value().to_string();
        let green: Hsla = gpui::rgb(0x2ea043).into();
        let decorations: Vec<GutterDecoration> = workbench::line_diff::added_lines(baseline, &text)
            .into_iter()
            .map(|line| {
                let start = position::offset_of(&text, Position::new(line as u32, 0));
                let end = position::offset_of(&text, Position::new(line as u32, u32::MAX));
                GutterDecoration::new(start..end.max(start)).with_color(green)
            })
            .collect();
        let pane = &mut self.panes[index];
        match &pane.gutter {
            Some(gutter) => gutter.set(decorations, cx),
            None => {
                pane.gutter = Some(editor.update(cx, |editor, cx| {
                    editor.create_gutter_decorations_collection(decorations, cx)
                }));
            }
        }
    }
}

/// Asks the extension host for completions.
struct ExtensionCompletions {
    host: Rc<ExtensionHost>,
    uri: String,
    triggers: Vec<String>,
}

impl CompletionProvider for ExtensionCompletions {
    fn completions(
        &self,
        text: &Rope,
        offset: usize,
        trigger: CompletionContext,
        _window: &mut Window,
        cx: &mut App,
    ) -> Task<anyhow::Result<CompletionResponse>> {
        let text = text.to_string();
        let position = position::position_of(&text, offset);
        let call = self.host.call(
            "completion/provide",
            json!({ "uri": self.uri, "position": position, "triggerCharacter": trigger.trigger_character }),
        );
        cx.spawn(async move |_| {
            let items = call.await?;
            let items = items
                .as_array()
                .into_iter()
                .flatten()
                .map(|item| CompletionItem {
                    label: item["label"].as_str().unwrap_or_default().to_owned(),
                    // VS Code counts kinds from 0, LSP from 1.
                    kind: item["kind"].as_i64().and_then(|kind| {
                        serde_json::from_value::<CompletionItemKind>(json!(kind + 1)).ok()
                    }),
                    detail: item["detail"].as_str().map(str::to_owned),
                    sort_text: item["sortText"].as_str().map(str::to_owned),
                    filter_text: item["filterText"].as_str().map(str::to_owned),
                    insert_text: item["insertText"].as_str().map(str::to_owned),
                    preselect: item["preselect"].as_bool(),
                    ..Default::default()
                })
                .collect();
            Ok(CompletionResponse::Array(items))
        })
    }

    fn is_completion_trigger(&self, _offset: usize, new_text: &str, _cx: &mut App) -> bool {
        self.triggers.iter().any(|trigger| trigger == new_text)
    }
}

/// Applies the user's `keybindings.json` to extension commands: `-command`
/// entries remove a binding, the others come last so they win.
fn apply_user_bindings(bindings: &mut Vec<Binding>, user: &[crate::keymap::UserBinding]) {
    let keel_commands: HashSet<&str> = crate::keymap::COMMANDS
        .iter()
        .map(|command| command.id)
        .collect();
    for entry in user
        .iter()
        .filter(|entry| !keel_commands.contains(entry.command.as_str()))
    {
        // Chords are not supported for extension commands yet.
        let Some(keystroke) = BindingKeystroke::parse(&entry.keystrokes) else {
            continue;
        };
        if entry.removes {
            bindings.retain(|binding| {
                !(binding.command == entry.command && binding.keystroke == keystroke)
            });
            continue;
        }
        let Ok(when) = WhenClause::parse(entry.when.as_deref().unwrap_or_default()) else {
            continue;
        };
        bindings.push(Binding {
            keystroke,
            command: entry.command.clone(),
            when,
            args: entry.args.clone(),
        });
    }
}

/// Key bindings an extension declares, ready to match keystrokes.
fn contributed_bindings(extension: &InstalledExtension) -> Vec<Binding> {
    let raw = &extension.manifest.raw()["contributes"]["keybindings"];
    raw.as_array()
        .into_iter()
        .flatten()
        .filter_map(|binding| {
            let key = binding["key"].as_str().unwrap_or_default();
            let keystrokes = workbench::keybinding::to_gpui(key, binding["mac"].as_str())?;
            // Chords are not supported yet.
            if keystrokes.contains(' ') {
                return None;
            }
            let keystroke = BindingKeystroke::parse(&keystrokes)?;
            let when = WhenClause::parse(binding["when"].as_str().unwrap_or_default()).ok()?;
            Some(Binding {
                keystroke,
                command: binding["command"].as_str()?.to_owned(),
                when,
                args: binding.get("args").cloned(),
            })
        })
        .collect()
}

/// A keystroke such as `shift-cmd-i`, read from an extension's bindings.
#[derive(Debug, PartialEq)]
struct BindingKeystroke {
    modifiers: gpui::Modifiers,
    key: String,
}

impl BindingKeystroke {
    fn parse(text: &str) -> Option<Self> {
        let mut modifiers = gpui::Modifiers::default();
        // The key itself may be "-", as in "cmd--".
        let (prefix, key) = match text.strip_suffix("--") {
            Some(prefix) => (prefix, "-"),
            None => match text.rsplit_once('-') {
                Some((prefix, key)) => (prefix, key),
                None => ("", text),
            },
        };
        for modifier in prefix.split('-').filter(|part| !part.is_empty()) {
            match modifier {
                "ctrl" => modifiers.control = true,
                "alt" => modifiers.alt = true,
                "shift" => modifiers.shift = true,
                "cmd" => modifiers.platform = true,
                "fn" => modifiers.function = true,
                _ => return None,
            }
        }
        (!key.is_empty()).then(|| Self {
            modifiers,
            key: key.to_owned(),
        })
    }
}

fn same_keystroke(binding: &BindingKeystroke, pressed: &Keystroke) -> bool {
    binding.modifiers == pressed.modifiers && binding.key == pressed.key
}

/// The text a keystroke types, if it types any.
fn typed_text(keystroke: &Keystroke) -> Option<String> {
    let modifiers = &keystroke.modifiers;
    if modifiers.control || modifiers.platform || modifiers.function {
        return None;
    }
    // macOS fills `key_char`; keystrokes built from text, as in tests, only
    // have the key name, which for printable keys is the character itself.
    let text = match &keystroke.key_char {
        Some(text) => text.clone(),
        None if keystroke.key.chars().count() == 1 => {
            if modifiers.shift {
                keystroke.key.to_uppercase()
            } else {
                keystroke.key.clone()
            }
        }
        None if keystroke.key == "space" => " ".to_owned(),
        None => return None,
    };
    (!text.is_empty() && !text.chars().any(char::is_control)).then_some(text)
}

/// Converts edits from VS Code positions to byte ranges of `text`, sorted.
fn byte_edits(text: &str, edits: &[Value]) -> Vec<(Range<usize>, String)> {
    let mut converted: Vec<(Range<usize>, String)> = edits
        .iter()
        .filter_map(|edit| {
            let start: Position = serde_json::from_value(edit["range"]["start"].clone()).ok()?;
            let end: Position = serde_json::from_value(edit["range"]["end"].clone()).ok()?;
            let start = position::offset_of(text, start);
            let end = position::offset_of(text, end);
            Some((
                start.min(end)..start.max(end),
                edit["newText"].as_str().unwrap_or_default().to_owned(),
            ))
        })
        .collect();
    converted.sort_by_key(|(range, _)| range.start);
    converted
}

/// Where a byte offset ends up after sorted edits are applied.
fn map_offset(offset: usize, edits: &[(Range<usize>, String)]) -> usize {
    let mut shift: isize = 0;
    for (range, new_text) in edits {
        if range.end <= offset {
            shift += new_text.len() as isize - range.len() as isize;
        } else if range.start < offset {
            return (range.start as isize + shift) as usize + new_text.len();
        }
    }
    (offset as isize + shift).max(0) as usize
}

fn selector_matches(selector: &Value, scheme: &str, language_id: &str) -> bool {
    match selector {
        Value::Array(parts) => parts
            .iter()
            .any(|part| selector_matches(part, scheme, language_id)),
        Value::String(language) => language == "*" || language == language_id,
        Value::Object(fields) => {
            let scheme_ok = fields
                .get("scheme")
                .and_then(Value::as_str)
                .is_none_or(|wanted| wanted == "*" || wanted == scheme);
            let language_ok = fields
                .get("language")
                .and_then(Value::as_str)
                .is_none_or(|wanted| wanted == "*" || wanted == language_id);
            scheme_ok && language_ok
        }
        _ => false,
    }
}

/// The highlight style of an extension decoration type.
fn decoration_style(options: &Value, cx: &App) -> HighlightStyle {
    let mut style = HighlightStyle::default();
    let mut color = match &options["color"] {
        Value::Object(color)
            if color.get("themeColor").and_then(Value::as_str)
                == Some("editorGhostText.foreground") =>
        {
            Some(cx.theme().muted_foreground)
        }
        Value::Object(_) => Some(cx.theme().muted_foreground),
        Value::String(css) => parse_css_color(css),
        _ => None,
    };
    if let (Some(color), Some(opacity)) = (
        color.as_mut(),
        options["opacity"]
            .as_str()
            .and_then(|value| value.parse::<f32>().ok()),
    ) {
        color.a *= opacity;
    }
    style.color = color;
    if options["fontStyle"].as_str() == Some("italic") {
        style.font_style = Some(FontStyle::Italic);
    }
    if options["fontWeight"].as_str() == Some("bold") {
        style.font_weight = Some(FontWeight::BOLD);
    }
    if let Some(background) = options["backgroundColor"]
        .as_str()
        .and_then(parse_css_color)
    {
        style.background_color = Some(background);
    }
    style
}

fn parse_css_color(css: &str) -> Option<Hsla> {
    Rgba::try_from(css).ok().map(Into::into)
}

/// VS Code status bar texts can contain icons such as `$(sync~spin)`.
fn strip_codicons(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("$(") {
        result.push_str(&rest[..start]);
        match rest[start..].find(')') {
            Some(end) => rest = &rest[start + end + 1..],
            None => {
                rest = &rest[start..];
                break;
            }
        }
    }
    result.push_str(rest);
    result.trim().to_owned()
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or_default()
}

/// Shows an error in a dialog with a single OK button.
fn show_error(message: &str, detail: &str, ok: &str, window: &mut Window, cx: &mut App) {
    // The dialog stays open on its own; there is no answer to wait for.
    let _dismissed = window.prompt(PromptLevel::Critical, message, Some(detail), &[ok], cx);
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;

    pub(super) fn test_settings() -> Settings {
        Settings::load("/nonexistent/keel-test/settings.json", None)
    }

    /// A window on one file, for the tests of each part.
    pub(super) fn window_with_file<'a>(
        cx: &'a mut TestAppContext,
        name: &str,
        text: &str,
    ) -> (
        tempfile::TempDir,
        std::path::PathBuf,
        Entity<Workbench>,
        &'a mut gpui::VisualTestContext,
    ) {
        set_up(cx);
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join(name);
        std::fs::write(&path, text).unwrap();
        let document = Document::open(&path).unwrap();
        let (view, cx) = cx.add_window_view(|window, cx| {
            Workbench::new(Some(document), test_settings(), None, window, cx)
        });
        (folder, path, view, cx)
    }

    fn set_up(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            language::register_grammars();
            init(cx);
        });
    }

    fn active_text(view: &Entity<Workbench>, cx: &mut gpui::VisualTestContext) -> String {
        view.read_with(cx, |view, cx| {
            view.panes[view.active].editor.read(cx).value().to_string()
        })
    }

    #[gpui::test]
    fn typing_marks_the_document_modified_and_save_writes_it(cx: &mut TestAppContext) {
        set_up(cx);
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("app.ts");
        std::fs::write(&path, "let total = 1;\n").unwrap();
        let document = Document::open(&path).unwrap();

        let (view, cx) = cx.add_window_view(|window, cx| {
            Workbench::new(Some(document), test_settings(), None, window, cx)
        });
        assert!(!view.read_with(cx, |view, _| view.has_unsaved_changes()));

        cx.simulate_input("è");
        cx.run_until_parked();
        assert!(view.read_with(cx, |view, _| view.has_unsaved_changes()));
        let typed = active_text(&view, cx);
        assert!(typed.contains('è'), "{typed:?}");

        cx.dispatch_action(Save);
        cx.run_until_parked();
        assert!(!view.read_with(cx, |view, _| view.has_unsaved_changes()));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), typed);
    }

    #[gpui::test]
    fn undoing_back_to_the_saved_text_clears_the_modified_mark(cx: &mut TestAppContext) {
        set_up(cx);
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("index.tsx");
        std::fs::write(&path, "export const a = <div />;\n").unwrap();
        let document = Document::open(&path).unwrap();

        let (view, cx) = cx.add_window_view(|window, cx| {
            Workbench::new(Some(document), test_settings(), None, window, cx)
        });
        cx.simulate_input("x");
        cx.run_until_parked();
        assert!(view.read_with(cx, |view, _| view.has_unsaved_changes()));

        cx.simulate_keystrokes("cmd-z");
        cx.run_until_parked();
        assert!(!view.read_with(cx, |view, _| view.has_unsaved_changes()));
    }

    #[gpui::test]
    fn the_interface_language_follows_the_setting_and_switches_at_once(cx: &mut TestAppContext) {
        set_up(cx);
        let folder = tempfile::tempdir().unwrap();
        let user_file = folder.path().join("settings.json");
        std::fs::write(&user_file, r#"{ "keel.language": "it" }"#).unwrap();
        let settings = Settings::load(&user_file, None);

        let (view, cx) =
            cx.add_window_view(|window, cx| Workbench::new(None, settings, None, window, cx));
        view.update_in(cx, |view, window, cx| view.new_file(window, cx));
        let name = |view: &Entity<Workbench>, cx: &mut gpui::VisualTestContext| {
            view.read_with(cx, |view, _| {
                let document = &view.documents[&view.panes[view.active].uri];
                view.display_name(document)
            })
        };
        assert_eq!(name(&view, cx), "Senza titolo 1");

        view.update_in(cx, |view, window, cx| {
            view.set_language(UiLanguage::English, window, cx)
        });
        assert_eq!(name(&view, cx), "Untitled 1");
        let saved = settings::parse_jsonc(&std::fs::read_to_string(&user_file).unwrap()).unwrap();
        assert_eq!(saved["keel.language"], "en");
    }

    #[gpui::test]
    fn choosing_a_theme_shows_it_and_saves_it(cx: &mut TestAppContext) {
        set_up(cx);
        cx.update(crate::theme::init);
        let folder = tempfile::tempdir().unwrap();
        let user_file = folder.path().join("settings.json");
        let settings = Settings::load(&user_file, None);
        let (view, cx) =
            cx.add_window_view(|window, cx| Workbench::new(None, settings, None, window, cx));

        view.update_in(cx, |view, window, cx| view.set_theme("Chiaro", window, cx));

        assert!(cx.update(|_, cx| !gpui_component::ActiveTheme::theme(cx).is_dark()));
        let saved = settings::parse_jsonc(&std::fs::read_to_string(&user_file).unwrap()).unwrap();
        assert_eq!(saved["workbench.colorTheme"], "Chiaro");
    }

    #[test]
    fn the_user_can_remove_and_add_extension_bindings() {
        let binding = |keys: &str, command: &str| Binding {
            keystroke: BindingKeystroke::parse(keys).unwrap(),
            command: command.to_owned(),
            when: WhenClause::True,
            args: None,
        };
        let mut bindings = vec![
            binding("cmd-i", "vsauto.stop"),
            binding("cmd-o", "vsauto.requestOrExpandSuggestion"),
        ];
        let user = vec![
            crate::keymap::UserBinding {
                command: "vsauto.stop".to_owned(),
                removes: true,
                keystrokes: "cmd-i".to_owned(),
                when: None,
                args: None,
            },
            crate::keymap::UserBinding {
                command: "vsauto.stop".to_owned(),
                removes: false,
                keystrokes: "cmd-.".to_owned(),
                when: Some("vsauto.running".to_owned()),
                args: None,
            },
            // Keel's own commands are bound by GPUI, not here.
            crate::keymap::UserBinding {
                command: "workbench.action.files.save".to_owned(),
                removes: false,
                keystrokes: "cmd-alt-s".to_owned(),
                when: None,
                args: None,
            },
        ];
        apply_user_bindings(&mut bindings, &user);
        let summary: Vec<(String, String)> = bindings
            .iter()
            .map(|binding| (binding.keystroke.key.clone(), binding.command.clone()))
            .collect();
        assert_eq!(
            summary,
            [
                (
                    "o".to_owned(),
                    "vsauto.requestOrExpandSuggestion".to_owned()
                ),
                (".".to_owned(), "vsauto.stop".to_owned())
            ]
        );
    }

    #[test]
    fn edits_shift_offsets_after_them() {
        let edits = vec![(2..4, "xyz".to_owned()), (10..10, "ab".to_owned())];
        assert_eq!(map_offset(1, &edits), 1);
        assert_eq!(map_offset(5, &edits), 6);
        assert_eq!(map_offset(3, &edits), 5);
        assert_eq!(map_offset(12, &edits), 15);
    }

    #[test]
    fn selectors_match_scheme_and_language() {
        let selector = json!({ "scheme": "vsauto-ghost" });
        assert!(selector_matches(
            &selector,
            "vsauto-ghost",
            "typescriptreact"
        ));
        assert!(!selector_matches(&selector, "file", "typescriptreact"));
        assert!(selector_matches(&json!("typescript"), "file", "typescript"));
        assert!(selector_matches(
            &json!([{ "language": "x" }, "*"]),
            "file",
            "y"
        ));
    }

    #[test]
    fn status_texts_lose_their_icons() {
        assert_eq!(strip_codicons("$(sync~spin) VSAuto 42%"), "VSAuto 42%");
        assert_eq!(strip_codicons("plain"), "plain");
    }

    #[test]
    fn extension_keystrokes_are_read() {
        let keystroke = BindingKeystroke::parse("shift-cmd-i").unwrap();
        assert!(
            keystroke.modifiers.shift
                && keystroke.modifiers.platform
                && !keystroke.modifiers.control
        );
        assert_eq!(keystroke.key, "i");
        assert_eq!(BindingKeystroke::parse("cmd--").unwrap().key, "-");
        assert_eq!(
            BindingKeystroke::parse("tab").unwrap().modifiers,
            gpui::Modifiers::default()
        );
        assert!(same_keystroke(
            &BindingKeystroke::parse("cmd-i").unwrap(),
            &Keystroke::parse("cmd-i").unwrap()
        ));
        assert_eq!(BindingKeystroke::parse("hyper-a"), None);
    }

    #[test]
    fn printable_keystrokes_type_text() {
        let typed = |text: &'static str| typed_text(&Keystroke::parse(text).unwrap());
        assert_eq!(typed("a"), Some("a".to_owned()));
        assert_eq!(typed("cmd-a"), None);
        assert_eq!(typed("enter"), None);
    }
}

#[cfg(test)]
mod extension_tests {
    use std::path::Path;

    use gpui::{TestAppContext, VisualTestContext};

    use super::tests::test_settings;
    use super::*;

    fn wait_until(
        cx: &mut VisualTestContext,
        what: &str,
        mut done: impl FnMut(&mut VisualTestContext) -> bool,
    ) {
        // VSAuto Ghost types at a human pace with real timers, so allow time.
        for _ in 0..3000 {
            // GPUI's test clock only moves when told to.
            cx.executor().advance_clock(Duration::from_millis(20));
            cx.run_until_parked();
            if done(cx) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("timed out waiting for {what}");
    }

    fn describe(view: &Entity<Workbench>, cx: &mut VisualTestContext) -> String {
        view.update_in(cx, |view, window, cx| {
            let panes: Vec<String> = view
                .panes
                .iter()
                .map(|pane| {
                    let editor = pane.editor.read(cx);
                    format!(
                        "{} focused={} cursor={:?} text={:?}",
                        pane.uri,
                        editor.focus_handle(cx).is_focused(window),
                        editor.selected_range(),
                        editor.value().chars().take(60).collect::<String>()
                    )
                })
                .collect();
            format!(
                "active={} status={:?} running={:?} ghostFocused={:?} type={}\n{}",
                view.active,
                view.status_message,
                view.context.get("vsauto.running"),
                view.context.get("vsauto.ghostFocused"),
                view.extensions
                    .as_ref()
                    .is_some_and(|extensions| extensions.commands.contains("type")),
                panes.join("\n")
            )
        })
    }

    fn pane_texts(view: &Entity<Workbench>, cx: &mut VisualTestContext) -> Vec<(String, String)> {
        view.read_with(cx, |view, cx| {
            view.panes
                .iter()
                .map(|pane| (pane.uri.clone(), pane.editor.read(cx).value().to_string()))
                .collect()
        })
    }

    #[gpui::test]
    fn vsauto_ghost_types_the_original_file_into_its_ghost(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        cx.update(|cx| {
            gpui_component::init(cx);
            language::register_grammars();
            init(cx);
        });
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
        let data = tempfile::tempdir().unwrap();
        let installed = crate::paths::install_extension(
            data.path(),
            &fixtures.join("extensions/vsauto-ghost-local-0.6.1-editor-layout.vsix"),
        )
        .unwrap();
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("booking-card.tsx");
        std::fs::copy(fixtures.join("samples/booking-card.tsx"), &path).unwrap();
        let original = std::fs::read_to_string(&path).unwrap();

        let (host, events) = ExtensionHost::start().unwrap();
        let setup = ExtensionSetup {
            user_bindings: Vec::new(),
            host,
            events,
            installed: vec![installed],
            data_dir: data.path().to_path_buf(),
            marketplace: None,
        };
        let document = Document::open(&path).unwrap();
        // Dialogs need gpui-component's Root around the workbench, as in Keel.
        let mut workbench = None;
        let (_root, cx) = cx.add_window_view(|window, cx| {
            let view = cx
                .new(|cx| Workbench::new(Some(document), test_settings(), Some(setup), window, cx));
            workbench = Some(view.clone());
            gpui_component::Root::new(view, window, cx)
        });
        let view = workbench.unwrap();

        view.update_in(cx, |view, window, cx| {
            view.run_extension_command("vsauto.start".to_owned(), Vec::new(), window, cx);
        });
        wait_until(cx, "the ghost editor beside the original", |cx| {
            pane_texts(&view, cx).len() == 2
        });
        let ghost_uri = pane_texts(&view, cx)[1].0.clone();
        assert!(ghost_uri.starts_with("vsauto-ghost:"), "{ghost_uri}");
        wait_until(cx, "the running session", |cx| {
            view.read_with(cx, |view, _| {
                view.context.get("vsauto.running") == Some(&json!(true))
                    && view.context.get("vsauto.ghostFocused") == Some(&json!(true))
            })
        });

        // Keys come at a human pace: VSAuto Ghost drops the extra ones of a
        // burst on purpose, so no backlog builds up during its pauses.
        for _ in 0..30 {
            cx.simulate_keystrokes("a");
            for _ in 0..4 {
                cx.executor().advance_clock(Duration::from_millis(20));
                cx.run_until_parked();
                std::thread::sleep(Duration::from_millis(15));
            }
        }
        for _ in 0..3000 {
            cx.executor().advance_clock(Duration::from_millis(20));
            cx.run_until_parked();
            if pane_texts(&view, cx)[1].1.len() >= 20 {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            pane_texts(&view, cx)[1].1.len() >= 20,
            "nothing typed: {}",
            describe(&view, cx)
        );

        let (_, ghost_text) = pane_texts(&view, cx)[1].clone();
        assert!(
            original.starts_with(&ghost_text),
            "the ghost should hold the start of the original file, found {ghost_text:?}"
        );
        // The original file is untouched.
        assert_eq!(std::fs::read_to_string(&path).unwrap(), original);

        // The typed lines get the green bar, and grey suggestions show up in pauses.
        wait_until(cx, "the green bar of added lines", |cx| {
            view.read_with(cx, |view, _| view.panes[1].gutter.is_some())
        });
        // Suggestions show up at random in pauses; Cmd+O asks for one.
        cx.simulate_keystrokes("cmd-o");
        wait_until(cx, "a grey suggestion", |cx| {
            view.read_with(cx, |view, cx| {
                view.panes[1]
                    .decorations
                    .values()
                    .any(|collection| !collection.get_ranges(cx).is_empty())
            })
        });
        let (_, with_suggestion) = pane_texts(&view, cx)[1].clone();
        assert!(
            original.starts_with(&with_suggestion),
            "{with_suggestion:?}"
        );
        println!(
            "ghost: {} characters typed, {} with the grey suggestion",
            ghost_text.chars().count(),
            with_suggestion.chars().count()
        );

        cx.simulate_keystrokes("cmd-i");
        wait_until(cx, "the session to stop", |cx| {
            view.read_with(cx, |view, _| {
                view.context.get("vsauto.running") != Some(&json!(true))
            })
        });
    }
}
