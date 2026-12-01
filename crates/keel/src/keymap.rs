//! Keel's commands and key bindings, with VS Code's command names and a
//! `keybindings.json` in VS Code's format to change them.

use std::path::Path;

use gpui::{Action, App, KeyBinding};
use serde_json::Value;

use crate::workbench_window::explorer;
use crate::workbench_window::{
    AcceptProposedDiff, AddToAgent, CheckExtensionUpdates, ImportFromCursor, ImportFromVsCode,
    InsertAtMention, InstallFromVsix, NewAgentConversation, OpenAgent, RejectProposedDiff,
    RestartExtensions, SelectIconTheme, ShowFileHistory, ToggleBlame, UpdateAllExtensions,
};
use crate::workbench_window::{
    AskClaudeAboutTerminal, CopyLastCommand, CopyLastCommandOutput, RunRecentCommand,
    ScrollToNextCommand, ScrollToPreviousCommand,
};
use crate::workbench_window::{
    CheckForUpdates, ImportCursorSettings, ImportVsCodeSettings, InstallShellCommand,
    OpenKeybindings, OpenMyStyle, OpenSettings, OpenSettingsJson, ShowWelcome,
};
use crate::workbench_window::{
    CheckoutBranch, Commit, CommitAmend, CreateBranch, DiscardAll, GitFetch, GitPull, GitPush,
    GitRefresh, GitStash, GitStashPop, GitSync, StageAll, UnstageAll,
};
use crate::workbench_window::{
    ClearBookmarks, InlineEditWithClaude, ListBookmarks, NextBookmark, PasteFromHistory,
    PreviousBookmark, RerunLastTests, RunAllTests, RunTestAtCursor, RunTestsInFile, ToggleBookmark,
};
use crate::workbench_window::{
    ClearNotifications, CloseFolder, RevertFile, SaveAll, SaveAs, ShowHiddenNotices,
    ToggleAutoSave, ToggleDoNotDisturb, ToggleNotifications, UndoLastCommit,
};
use crate::workbench_window::{
    CloseAllEditors, CloseEditor, CloseEditorsInGroup, CloseOtherEditors, FocusGroup1, FocusGroup2,
    FocusGroup3, KeepEditor, NextEditor, PreviousEditor, ReopenClosedEditor, SplitEditor,
    TogglePinEditor,
};
use crate::workbench_window::{CloseSavedEditors, OpenEditorAtIndex};
use crate::workbench_window::{
    CloseWindow, NewFile, NewWindow, Open, OpenRecent, Quit, Save, SelectLanguage, SelectTheme,
    ShowCommands, ShowExplorer, ShowExtensions, ShowSearch, ShowSourceControl, ToggleAgent,
    ToggleOutput, TogglePanel, ToggleProblems, ToggleSidebar, ToggleTerminal,
};
use crate::workbench_window::{
    CommitAndPush, CommitAndSync, CopyPermalink, OpenPermalink, ShowLineHistory, ShowStashes,
};
use crate::workbench_window::{CompareWithClipboard, FindDeletedFile, ShowLocalHistory};
use crate::workbench_window::{
    CopyLinesDown, CopyLinesUp, DeleteLines, EDITOR_CONTEXT, InsertLineAfter, InsertLineBefore,
    MoveLinesDown, MoveLinesUp, ToggleBlockComment, ToggleLineComment, ToggleWordWrap, ZoomIn,
    ZoomOut, ZoomReset,
};
use crate::workbench_window::{
    DeleteDuplicateLines, ExpandSelection, JoinLines, JumpToBracket, ShrinkSelection,
    SortLinesAscending, SortLinesDescending, TransformToCamelcase, TransformToKebabcase,
    TransformToLowercase, TransformToSnakecase, TransformToTitlecase, TransformToUppercase,
};
use crate::workbench_window::{
    FocusAboveGroup, FocusBelowGroup, FocusLeftGroup, FocusRightGroup, SplitEditorDown,
    SplitEditorLeft, SplitEditorOrthogonal, SplitEditorUp,
};
use crate::workbench_window::{
    FocusNextTerminal, FocusPreviousTerminal, KillTerminal, NewTerminal, OpenClaudeCode,
    OpenClaudeCodeInPanel, RenameTerminal, RunNpmScript, SplitTerminal, TERMINAL_CONTEXT,
    ToggleMaximizedPanel,
};
use crate::workbench_window::{
    Fold, FoldAll, FoldLevel1, FoldLevel2, FoldLevel3, FoldLevel4, FoldLevel5, FoldLevel6,
    FoldLevel7, Unfold, UnfoldAll,
};
use crate::workbench_window::{FormatDocument, OrganizeImports, ShowGitGraph};
use crate::workbench_window::{GoBack, GoForward, GoToLastEdit, RecentEditors, ShowRecentPlaces};
use crate::workbench_window::{
    GoToImplementation, GoToReferences, GoToSymbolInFile, GoToSymbolInWorkspace,
    GoToTypeDefinition, RenameSymbol, RevealDefinition,
};
use crate::workbench_window::{GoToLine, QuickOpen};
use crate::workbench_window::{NextChange, PreviousChange, RevertChange, StageChange};
use crate::workbench_window::{NextDiffChange, OpenAllChanges, PreviousDiffChange};
use crate::workbench_window::{
    NextProblem, PreviousProblem, RestartLanguageServers, TriggerParameterHints,
};
use crate::workbench_window::{
    PeekDefinition, PeekReferences, ShowIncomingCalls, ShowOutgoingCalls,
};
use crate::workbench_window::{ShowMarkdownPreview, ShowMarkdownPreviewToSide};

/// A Keel command: its VS Code name, the action it runs and its default key.
pub struct KeelCommand {
    pub id: &'static str,
    pub action: fn() -> Box<dyn Action>,
    pub default_key: Option<&'static str>,
    /// Where the key works, such as only in an editor.
    pub context: Option<&'static str>,
}

/// Keel's own commands. Their names follow VS Code, so a `keybindings.json`
/// copied from VS Code or Cursor works for them.
pub const COMMANDS: &[KeelCommand] = &[
    KeelCommand {
        id: "workbench.action.files.save",
        action: || Box::new(Save),
        default_key: Some("cmd+s"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.closeWindow",
        action: || Box::new(CloseWindow),
        default_key: Some("cmd+shift+w"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.quit",
        action: || Box::new(Quit),
        default_key: Some("cmd+q"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.showCommands",
        action: || Box::new(ShowCommands),
        default_key: Some("cmd+shift+p"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.openSettings",
        action: || Box::new(OpenSettings),
        default_key: Some("cmd+,"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.installCommandLine",
        action: || Box::new(InstallShellCommand),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.showWelcome",
        action: || Box::new(ShowWelcome),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "update.checkForUpdates",
        action: || Box::new(CheckForUpdates),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.openSettingsJson",
        action: || Box::new(OpenSettingsJson),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.style.open",
        action: || Box::new(OpenMyStyle),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.settings.importFromVsCode",
        action: || Box::new(ImportVsCodeSettings),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.settings.importFromCursor",
        action: || Box::new(ImportCursorSettings),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.openGlobalKeybindings",
        action: || Box::new(OpenKeybindings),
        default_key: Some("cmd+k cmd+s"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.selectTheme",
        action: || Box::new(SelectTheme),
        default_key: Some("cmd+k cmd+t"),
        context: None,
    },
    KeelCommand {
        id: "keel.selectLanguage",
        action: || Box::new(SelectLanguage),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.toggleSidebarVisibility",
        action: || Box::new(ToggleSidebar),
        default_key: Some("cmd+b"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.togglePanel",
        action: || Box::new(TogglePanel),
        default_key: Some("cmd+j"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.toggleAuxiliaryBar",
        action: || Box::new(ToggleAgent),
        default_key: Some("cmd+alt+b"),
        context: None,
    },
    KeelCommand {
        id: "workbench.view.explorer",
        action: || Box::new(ShowExplorer),
        default_key: Some("cmd+shift+e"),
        context: None,
    },
    KeelCommand {
        id: "workbench.view.search",
        action: || Box::new(ShowSearch),
        default_key: Some("cmd+shift+f"),
        context: None,
    },
    KeelCommand {
        id: "workbench.view.scm",
        action: || Box::new(ShowSourceControl),
        default_key: Some("ctrl+shift+g"),
        context: None,
    },
    KeelCommand {
        id: "workbench.view.extensions",
        action: || Box::new(ShowExtensions),
        default_key: Some("cmd+shift+x"),
        context: None,
    },
    KeelCommand {
        id: "workbench.actions.view.problems",
        action: || Box::new(ToggleProblems),
        default_key: Some("cmd+shift+m"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.output.toggleOutput",
        action: || Box::new(ToggleOutput),
        default_key: Some("cmd+shift+u"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.terminal.toggleTerminal",
        action: || Box::new(ToggleTerminal),
        default_key: Some("ctrl+`"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.terminal.new",
        action: || Box::new(NewTerminal),
        default_key: Some("ctrl+shift+`"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.terminal.split",
        action: || Box::new(SplitTerminal),
        default_key: Some("cmd+\\"),
        context: Some(TERMINAL_CONTEXT),
    },
    KeelCommand {
        id: "workbench.action.terminal.kill",
        action: || Box::new(KillTerminal),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.terminal.rename",
        action: || Box::new(RenameTerminal),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.terminal.focusNext",
        action: || Box::new(FocusNextTerminal),
        default_key: Some("cmd+shift+]"),
        context: Some(TERMINAL_CONTEXT),
    },
    KeelCommand {
        id: "workbench.action.terminal.focusPrevious",
        action: || Box::new(FocusPreviousTerminal),
        default_key: Some("cmd+shift+["),
        context: Some(TERMINAL_CONTEXT),
    },
    KeelCommand {
        id: "search.action.openInEditor",
        action: || Box::new(crate::workbench_window::OpenSearchResults),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.tasks.runTask",
        action: || Box::new(crate::workbench_window::RunTask),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.tasks.build",
        action: || Box::new(crate::workbench_window::RunBuildTask),
        default_key: Some("cmd+shift+b"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.tasks.test",
        action: || Box::new(crate::workbench_window::RunTestTask),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.tasks.reRunTask",
        action: || Box::new(crate::workbench_window::RerunLastTask),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.tasks.terminate",
        action: || Box::new(crate::workbench_window::TerminateTask),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.tasks.configureTaskRunner",
        action: || Box::new(crate::workbench_window::ConfigureTasks),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.debug.start",
        action: || Box::new(crate::workbench_window::DebugStart),
        default_key: Some("f5"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.debug.run",
        action: || Box::new(crate::workbench_window::DebugRun),
        default_key: Some("ctrl+f5"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.debug.selectandstart",
        action: || Box::new(crate::workbench_window::DebugSelectAndStart),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.debug.stop",
        action: || Box::new(crate::workbench_window::DebugStop),
        default_key: Some("shift+f5"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.debug.restart",
        action: || Box::new(crate::workbench_window::DebugRestart),
        default_key: Some("cmd+shift+f5"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.debug.pause",
        action: || Box::new(crate::workbench_window::DebugPause),
        default_key: Some("f6"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.debug.stepOver",
        action: || Box::new(crate::workbench_window::DebugStepOver),
        default_key: Some("f10"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.debug.stepInto",
        action: || Box::new(crate::workbench_window::DebugStepInto),
        default_key: Some("f11"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.debug.stepOut",
        action: || Box::new(crate::workbench_window::DebugStepOut),
        default_key: Some("shift+f11"),
        context: None,
    },
    KeelCommand {
        id: "editor.debug.action.runToCursor",
        action: || Box::new(crate::workbench_window::DebugRunToCursor),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.debug.configure",
        action: || Box::new(crate::workbench_window::DebugConfigure),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "editor.debug.action.toggleBreakpoint",
        action: || Box::new(crate::workbench_window::ToggleBreakpoint),
        default_key: Some("f9"),
        context: None,
    },
    KeelCommand {
        id: "editor.debug.action.conditionalBreakpoint",
        action: || Box::new(crate::workbench_window::EditBreakpointCondition),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "editor.debug.action.addLogPoint",
        action: || Box::new(crate::workbench_window::EditLogpoint),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.debug.viewlet.action.removeAllBreakpoints",
        action: || Box::new(crate::workbench_window::RemoveAllBreakpoints),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.view.debug",
        action: || Box::new(crate::workbench_window::ShowDebug),
        default_key: Some("cmd+shift+d"),
        context: None,
    },
    KeelCommand {
        id: "workbench.debug.action.toggleRepl",
        action: || Box::new(crate::workbench_window::ToggleDebugConsole),
        default_key: Some("cmd+shift+y"),
        context: None,
    },
    KeelCommand {
        id: "editor.debug.action.selectionToRepl",
        action: || Box::new(crate::workbench_window::DebugEvaluateSelection),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "editor.debug.action.selectionToWatch",
        action: || Box::new(crate::workbench_window::DebugWatchSelection),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "pr.openPullRequests",
        action: || Box::new(crate::workbench_window::OpenPullRequests),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "pr.create",
        action: || Box::new(crate::workbench_window::CreatePullRequest),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "pr.openBranch",
        action: || Box::new(crate::workbench_window::OpenBranchPullRequest),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "testing.debugAtCursor",
        action: || Box::new(crate::workbench_window::DebugTestAtCursor),
        default_key: Some("cmd+; cmd+c"),
        context: None,
    },
    KeelCommand {
        id: "testing.runAtCursor",
        action: || Box::new(RunTestAtCursor),
        default_key: Some("cmd+; c"),
        context: None,
    },
    KeelCommand {
        id: "testing.runCurrentFile",
        action: || Box::new(RunTestsInFile),
        default_key: Some("cmd+; f"),
        context: None,
    },
    KeelCommand {
        id: "testing.runAll",
        action: || Box::new(RunAllTests),
        default_key: Some("cmd+; a"),
        context: None,
    },
    KeelCommand {
        id: "testing.reRunLastRun",
        action: || Box::new(RerunLastTests),
        default_key: Some("cmd+; l"),
        context: None,
    },
    KeelCommand {
        id: "inlineChat.start",
        action: || Box::new(InlineEditWithClaude),
        default_key: Some("cmd+i"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "keel.pasteFromHistory",
        action: || Box::new(PasteFromHistory),
        default_key: Some("cmd+alt+v"),
        context: Some(EDITOR_CONTEXT_INPUT),
    },
    KeelCommand {
        id: "bookmarks.toggle",
        action: || Box::new(ToggleBookmark),
        default_key: Some("f3"),
        context: Some(EDITOR_CONTEXT_INPUT),
    },
    KeelCommand {
        id: "bookmarks.jumpToNext",
        action: || Box::new(NextBookmark),
        default_key: Some("cmd+alt+l"),
        context: None,
    },
    KeelCommand {
        id: "bookmarks.jumpToPrevious",
        action: || Box::new(PreviousBookmark),
        default_key: Some("cmd+alt+j"),
        context: None,
    },
    KeelCommand {
        id: "bookmarks.list",
        action: || Box::new(ListBookmarks),
        default_key: Some("cmd+f3"),
        context: None,
    },
    KeelCommand {
        id: "bookmarks.clear",
        action: || Box::new(ClearBookmarks),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.terminal.scrollToPreviousCommand",
        action: || Box::new(ScrollToPreviousCommand),
        default_key: Some("cmd+up"),
        context: Some(TERMINAL_CONTEXT),
    },
    KeelCommand {
        id: "workbench.action.terminal.scrollToNextCommand",
        action: || Box::new(ScrollToNextCommand),
        default_key: Some("cmd+down"),
        context: Some(TERMINAL_CONTEXT),
    },
    KeelCommand {
        id: "workbench.action.terminal.copyLastCommandOutput",
        action: || Box::new(CopyLastCommandOutput),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.terminal.copyLastCommand",
        action: || Box::new(CopyLastCommand),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.terminal.runRecentCommand",
        action: || Box::new(RunRecentCommand),
        default_key: Some("ctrl+alt+r"),
        context: Some(TERMINAL_CONTEXT),
    },
    KeelCommand {
        id: "keel.terminal.askClaude",
        action: || Box::new(AskClaudeAboutTerminal),
        default_key: Some("cmd+l"),
        context: Some(TERMINAL_CONTEXT),
    },
    KeelCommand {
        id: "workbench.action.toggleMaximizedPanel",
        action: || Box::new(ToggleMaximizedPanel),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.claudeCode.open",
        action: || Box::new(OpenClaudeCode),
        default_key: Some("cmd+escape"),
        context: None,
    },
    KeelCommand {
        id: "keel.claudeCode.openInPanel",
        action: || Box::new(OpenClaudeCodeInPanel),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.commit",
        action: || Box::new(Commit),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.commitStagedAmend",
        action: || Box::new(CommitAmend),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.stageAll",
        action: || Box::new(StageAll),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.unstageAll",
        action: || Box::new(UnstageAll),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.cleanAll",
        action: || Box::new(DiscardAll),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "editor.action.triggerSuggest",
        action: || Box::new(gpui_component::input::ShowCompletions),
        default_key: Some("ctrl+space"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.triggerParameterHints",
        action: || Box::new(TriggerParameterHints),
        default_key: Some("cmd+shift+space"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "workbench.extensions.action.installVSIX",
        action: || Box::new(InstallFromVsix),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "claude-code.insertAtMentioned",
        action: || Box::new(InsertAtMention),
        default_key: Some("cmd+alt+k"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "keel.agent.open",
        action: || Box::new(OpenAgent),
        default_key: Some("cmd+shift+escape"),
        context: None,
    },
    KeelCommand {
        id: "keel.agent.newConversation",
        action: || Box::new(NewAgentConversation),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.agent.openInTab",
        action: || Box::new(crate::workbench_window::OpenAgentInTab),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.agent.customize",
        action: || Box::new(crate::workbench_window::CustomizeClaude),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.agent.sideQuestion",
        action: || Box::new(crate::workbench_window::AskSideQuestion),
        default_key: Some("cmd+;"),
        context: None,
    },
    KeelCommand {
        id: "keel.agent.review",
        action: || Box::new(crate::workbench_window::AskClaudeReview),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.agent.reviewBranch",
        action: || Box::new(crate::workbench_window::AskClaudeReviewBranch),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.git.compareWithBase",
        action: || Box::new(crate::workbench_window::CompareWithBase),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.git.expandCommitMessage",
        action: || Box::new(crate::workbench_window::ExpandCommitMessage),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.preview.open",
        action: || Box::new(crate::workbench_window::OpenWebPreview),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.preview.servers",
        action: || Box::new(crate::workbench_window::ChooseDevServer),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.agent.addToConversation",
        action: || Box::new(AddToAgent),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "claude-code.acceptProposedDiff",
        action: || Box::new(AcceptProposedDiff),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "claude-code.rejectProposedDiff",
        action: || Box::new(RejectProposedDiff),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.extensions.importFromVsCode",
        action: || Box::new(ImportFromVsCode),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.extensions.importFromCursor",
        action: || Box::new(ImportFromCursor),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.selectIconTheme",
        action: || Box::new(SelectIconTheme),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.restartExtensionHost",
        action: || Box::new(RestartExtensions),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.extensions.action.checkForUpdates",
        action: || Box::new(CheckExtensionUpdates),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.extensions.action.updateAllExtensions",
        action: || Box::new(UpdateAllExtensions),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "gitlens.toggleFileBlame",
        action: || Box::new(ToggleBlame),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.showFileHistory",
        action: || Box::new(ShowFileHistory),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git-graph.view",
        action: || Box::new(ShowGitGraph),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "markdown.showPreview",
        action: || Box::new(ShowMarkdownPreview),
        default_key: Some("cmd+shift+v"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "markdown.showPreviewToSide",
        action: || Box::new(ShowMarkdownPreviewToSide),
        default_key: Some("cmd+k v"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.formatDocument",
        action: || Box::new(FormatDocument),
        default_key: Some("shift+alt+f"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.organizeImports",
        action: || Box::new(OrganizeImports),
        default_key: Some("shift+alt+o"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.revealDefinition",
        action: || Box::new(RevealDefinition),
        default_key: Some("f12"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.goToImplementation",
        action: || Box::new(GoToImplementation),
        default_key: Some("cmd+f12"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.goToTypeDefinition",
        action: || Box::new(GoToTypeDefinition),
        default_key: None,
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.goToReferences",
        action: || Box::new(GoToReferences),
        default_key: Some("shift+f12"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.rename",
        action: || Box::new(RenameSymbol),
        default_key: Some("f2"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "workbench.action.gotoSymbol",
        action: || Box::new(GoToSymbolInFile),
        default_key: Some("cmd+shift+o"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.showAllSymbols",
        action: || Box::new(GoToSymbolInWorkspace),
        default_key: Some("cmd+t"),
        context: None,
    },
    KeelCommand {
        id: "editor.action.marker.nextInFiles",
        action: || Box::new(NextProblem),
        default_key: Some("f8"),
        context: None,
    },
    KeelCommand {
        id: "editor.action.marker.prevInFiles",
        action: || Box::new(PreviousProblem),
        default_key: Some("shift+f8"),
        context: None,
    },
    KeelCommand {
        id: "keel.restartLanguageServers",
        action: || Box::new(RestartLanguageServers),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.push",
        action: || Box::new(GitPush),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.pull",
        action: || Box::new(GitPull),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.fetch",
        action: || Box::new(GitFetch),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.sync",
        action: || Box::new(GitSync),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.stash",
        action: || Box::new(GitStash),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.stashPop",
        action: || Box::new(GitStashPop),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.refresh",
        action: || Box::new(GitRefresh),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.checkout",
        action: || Box::new(CheckoutBranch),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.branch",
        action: || Box::new(CreateBranch),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.stageSelectedRanges",
        action: || Box::new(StageChange),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.revertSelectedRanges",
        action: || Box::new(RevertChange),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.editor.nextChange",
        action: || Box::new(NextChange),
        default_key: Some("alt+f5"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "workbench.action.editor.previousChange",
        action: || Box::new(PreviousChange),
        default_key: Some("shift+alt+f5"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "keel.npm.runScript",
        action: || Box::new(RunNpmScript),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.files.openFileFolder",
        action: || Box::new(Open),
        default_key: Some("cmd+o"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.files.newUntitledFile",
        action: || Box::new(NewFile),
        default_key: Some("cmd+n"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.newWindow",
        action: || Box::new(NewWindow),
        default_key: Some("cmd+shift+n"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.openRecent",
        action: || Box::new(OpenRecent),
        default_key: Some("ctrl+r"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.closeActiveEditor",
        action: || Box::new(CloseEditor),
        default_key: Some("cmd+w"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.closeOtherEditors",
        action: || Box::new(CloseOtherEditors),
        default_key: Some("cmd+alt+t"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.closeEditorsInGroup",
        action: || Box::new(CloseEditorsInGroup),
        default_key: Some("cmd+k w"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.closeAllEditors",
        action: || Box::new(CloseAllEditors),
        default_key: Some("cmd+k cmd+w"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.reopenClosedEditor",
        action: || Box::new(ReopenClosedEditor),
        default_key: Some("cmd+shift+t"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.pinEditor",
        action: || Box::new(TogglePinEditor),
        default_key: Some("cmd+k shift+enter"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.keepEditor",
        action: || Box::new(KeepEditor),
        default_key: Some("cmd+k enter"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.nextEditor",
        action: || Box::new(NextEditor),
        default_key: Some("cmd+alt+right"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.previousEditor",
        action: || Box::new(PreviousEditor),
        default_key: Some("cmd+alt+left"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.splitEditor",
        action: || Box::new(SplitEditor),
        default_key: Some("cmd+\\"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.splitEditorOrthogonal",
        action: || Box::new(SplitEditorOrthogonal),
        default_key: Some("cmd+k cmd+\\"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.splitEditorLeft",
        action: || Box::new(SplitEditorLeft),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.splitEditorUp",
        action: || Box::new(SplitEditorUp),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.splitEditorDown",
        action: || Box::new(SplitEditorDown),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.focusLeftGroup",
        action: || Box::new(FocusLeftGroup),
        default_key: Some("cmd+k cmd+left"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.focusRightGroup",
        action: || Box::new(FocusRightGroup),
        default_key: Some("cmd+k cmd+right"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.focusAboveGroup",
        action: || Box::new(FocusAboveGroup),
        default_key: Some("cmd+k cmd+up"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.focusBelowGroup",
        action: || Box::new(FocusBelowGroup),
        default_key: Some("cmd+k cmd+down"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.focusFirstEditorGroup",
        action: || Box::new(FocusGroup1),
        default_key: Some("cmd+1"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.focusSecondEditorGroup",
        action: || Box::new(FocusGroup2),
        default_key: Some("cmd+2"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.focusThirdEditorGroup",
        action: || Box::new(FocusGroup3),
        default_key: Some("cmd+3"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.quickOpen",
        action: || Box::new(QuickOpen),
        default_key: Some("cmd+p"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.gotoLine",
        action: || Box::new(GoToLine),
        default_key: Some("ctrl+g"),
        context: None,
    },
    KeelCommand {
        id: "editor.action.commentLine",
        action: || Box::new(ToggleLineComment),
        default_key: Some("cmd+/"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.fold",
        action: || Box::new(Fold),
        default_key: Some("cmd+alt+["),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.unfold",
        action: || Box::new(Unfold),
        default_key: Some("cmd+alt+]"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.foldAll",
        action: || Box::new(FoldAll),
        default_key: Some("cmd+k cmd+0"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.unfoldAll",
        action: || Box::new(UnfoldAll),
        default_key: Some("cmd+k cmd+j"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.foldLevel1",
        action: || Box::new(FoldLevel1),
        default_key: Some("cmd+k cmd+1"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.foldLevel2",
        action: || Box::new(FoldLevel2),
        default_key: Some("cmd+k cmd+2"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.foldLevel3",
        action: || Box::new(FoldLevel3),
        default_key: Some("cmd+k cmd+3"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.foldLevel4",
        action: || Box::new(FoldLevel4),
        default_key: Some("cmd+k cmd+4"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.foldLevel5",
        action: || Box::new(FoldLevel5),
        default_key: Some("cmd+k cmd+5"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.foldLevel6",
        action: || Box::new(FoldLevel6),
        default_key: Some("cmd+k cmd+6"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.foldLevel7",
        action: || Box::new(FoldLevel7),
        default_key: Some("cmd+k cmd+7"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.blockComment",
        action: || Box::new(ToggleBlockComment),
        default_key: Some("shift+alt+a"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.moveLinesUpAction",
        action: || Box::new(MoveLinesUp),
        default_key: Some("alt+up"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.moveLinesDownAction",
        action: || Box::new(MoveLinesDown),
        default_key: Some("alt+down"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.copyLinesUpAction",
        action: || Box::new(CopyLinesUp),
        default_key: Some("shift+alt+up"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.copyLinesDownAction",
        action: || Box::new(CopyLinesDown),
        default_key: Some("shift+alt+down"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.deleteLines",
        action: || Box::new(DeleteLines),
        default_key: Some("cmd+shift+k"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.insertLineAfter",
        action: || Box::new(InsertLineAfter),
        default_key: Some("cmd+enter"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.insertLineBefore",
        action: || Box::new(InsertLineBefore),
        default_key: Some("cmd+shift+enter"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.toggleWordWrap",
        action: || Box::new(ToggleWordWrap),
        default_key: Some("alt+z"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.zoomIn",
        action: || Box::new(ZoomIn),
        default_key: Some("cmd+="),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.zoomOut",
        action: || Box::new(ZoomOut),
        default_key: Some("cmd+-"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.zoomReset",
        action: || Box::new(ZoomReset),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "explorer.newFile",
        action: || Box::new(explorer::NewFileHere),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "explorer.newFolder",
        action: || Box::new(explorer::NewFolderHere),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.files.action.refreshFilesExplorer",
        action: || Box::new(explorer::Refresh),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.files.action.collapseExplorerFolders",
        action: || Box::new(explorer::CollapseAll),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.files.saveAs",
        action: || Box::new(SaveAs),
        default_key: Some("cmd+shift+s"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.files.saveAll",
        action: || Box::new(SaveAll),
        default_key: Some("cmd+alt+s"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.files.revert",
        action: || Box::new(RevertFile),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.toggleAutoSave",
        action: || Box::new(ToggleAutoSave),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.closeFolder",
        action: || Box::new(CloseFolder),
        default_key: Some("cmd+k f"),
        context: None,
    },
    KeelCommand {
        id: "git.undoCommit",
        action: || Box::new(UndoLastCommit),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "notifications.toggleList",
        action: || Box::new(ToggleNotifications),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "notifications.clearAll",
        action: || Box::new(ClearNotifications),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.toggleDoNotDisturbMode",
        action: || Box::new(ToggleDoNotDisturb),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.notifications.showHidden",
        action: || Box::new(ShowHiddenNotices),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.viewChanges",
        action: || Box::new(OpenAllChanges),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.compareEditor.nextChange",
        action: || Box::new(NextDiffChange),
        default_key: Some("f7"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.compareEditor.previousChange",
        action: || Box::new(PreviousDiffChange),
        default_key: Some("shift+f7"),
        context: None,
    },
    KeelCommand {
        id: "git.viewStash",
        action: || Box::new(ShowStashes),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "git.createWorktree",
        action: || Box::new(crate::workbench_window::CreateWorktree),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.git.copyPermalink",
        action: || Box::new(CopyPermalink),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.git.openPermalink",
        action: || Box::new(OpenPermalink),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.git.lineHistory",
        action: || Box::new(ShowLineHistory),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.git.commitAndPush",
        action: || Box::new(CommitAndPush),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.git.commitAndSync",
        action: || Box::new(CommitAndSync),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "keel.localHistory.show",
        action: || Box::new(ShowLocalHistory),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.localHistory.restoreViaPicker",
        action: || Box::new(FindDeletedFile),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.files.action.compareWithClipboard",
        action: || Box::new(CompareWithClipboard),
        default_key: Some("cmd+k c"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.navigateBack",
        action: || Box::new(GoBack),
        default_key: Some("ctrl+-"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.navigateForward",
        action: || Box::new(GoForward),
        default_key: Some("ctrl+shift+-"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.navigateToLastEditLocation",
        action: || Box::new(GoToLastEdit),
        default_key: Some("cmd+k cmd+q"),
        context: None,
    },
    KeelCommand {
        id: "keel.recentPlaces",
        action: || Box::new(ShowRecentPlaces),
        default_key: None,
        context: None,
    },
    KeelCommand {
        id: "workbench.action.openNextRecentlyUsedEditor",
        action: || Box::new(RecentEditors),
        default_key: Some("ctrl+tab"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.closeUnmodifiedEditors",
        action: || Box::new(CloseSavedEditors),
        default_key: Some("cmd+k u"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.openEditorAtIndex1",
        action: || Box::new(OpenEditorAtIndex { index: 0 }),
        default_key: Some("ctrl+1"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.openEditorAtIndex2",
        action: || Box::new(OpenEditorAtIndex { index: 1 }),
        default_key: Some("ctrl+2"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.openEditorAtIndex3",
        action: || Box::new(OpenEditorAtIndex { index: 2 }),
        default_key: Some("ctrl+3"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.openEditorAtIndex4",
        action: || Box::new(OpenEditorAtIndex { index: 3 }),
        default_key: Some("ctrl+4"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.openEditorAtIndex5",
        action: || Box::new(OpenEditorAtIndex { index: 4 }),
        default_key: Some("ctrl+5"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.openEditorAtIndex6",
        action: || Box::new(OpenEditorAtIndex { index: 5 }),
        default_key: Some("ctrl+6"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.openEditorAtIndex7",
        action: || Box::new(OpenEditorAtIndex { index: 6 }),
        default_key: Some("ctrl+7"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.openEditorAtIndex8",
        action: || Box::new(OpenEditorAtIndex { index: 7 }),
        default_key: Some("ctrl+8"),
        context: None,
    },
    KeelCommand {
        id: "workbench.action.openEditorAtIndex9",
        action: || Box::new(OpenEditorAtIndex { index: 8 }),
        default_key: Some("ctrl+9"),
        context: None,
    },
    KeelCommand {
        id: "editor.action.peekDefinition",
        action: || Box::new(PeekDefinition),
        default_key: Some("alt+f12"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.referenceSearch.trigger",
        action: || Box::new(PeekReferences),
        default_key: None,
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.showIncomingCalls",
        action: || Box::new(ShowIncomingCalls),
        default_key: Some("shift+alt+h"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.showOutgoingCalls",
        action: || Box::new(ShowOutgoingCalls),
        default_key: None,
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.sortLinesAscending",
        action: || Box::new(SortLinesAscending),
        default_key: None,
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.sortLinesDescending",
        action: || Box::new(SortLinesDescending),
        default_key: None,
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.removeDuplicateLines",
        action: || Box::new(DeleteDuplicateLines),
        default_key: None,
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.joinLines",
        action: || Box::new(JoinLines),
        default_key: Some("ctrl+j"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.transformToUppercase",
        action: || Box::new(TransformToUppercase),
        default_key: None,
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.transformToLowercase",
        action: || Box::new(TransformToLowercase),
        default_key: None,
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.transformToTitlecase",
        action: || Box::new(TransformToTitlecase),
        default_key: None,
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.transformToSnakecase",
        action: || Box::new(TransformToSnakecase),
        default_key: None,
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.transformToCamelcase",
        action: || Box::new(TransformToCamelcase),
        default_key: None,
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.transformToKebabcase",
        action: || Box::new(TransformToKebabcase),
        default_key: None,
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.jumpToBracket",
        action: || Box::new(JumpToBracket),
        default_key: Some("cmd+shift+\\"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.smartSelect.expand",
        action: || Box::new(ExpandSelection),
        default_key: Some("ctrl+shift+cmd+right"),
        context: Some(EDITOR_CONTEXT),
    },
    KeelCommand {
        id: "editor.action.smartSelect.shrink",
        action: || Box::new(ShrinkSelection),
        default_key: Some("ctrl+shift+cmd+left"),
        context: Some(EDITOR_CONTEXT),
    },
];

/// The editor's own key that VS Code uses for something else: gpui-component
/// opens Replace with Cmd+Shift+F, which in VS Code searches all files.
/// Replace moves to Cmd+Alt+F, as in VS Code.
const EDITOR_CONTEXT_INPUT: &str = "Input";

/// An entry of the user's `keybindings.json`.
#[derive(Clone, Debug, PartialEq)]
pub struct UserBinding {
    /// The command, without the leading `-` of a removal.
    pub command: String,
    /// `true` for `"-command"` entries, which remove a binding.
    pub removes: bool,
    /// The keystrokes in GPUI's notation, such as `cmd-shift-p`.
    pub keystrokes: String,
    pub when: Option<String>,
    pub args: Option<Value>,
}

/// Reads `keybindings.json`. A missing file means no changes; entries Keel
/// cannot read are skipped and reported.
pub fn read_user_bindings(file: &Path) -> (Vec<UserBinding>, Vec<String>) {
    let mut warnings = Vec::new();
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (Vec::new(), warnings);
        }
        Err(error) => {
            warnings.push(format!("{}: {error}", file.display()));
            return (Vec::new(), warnings);
        }
    };
    let entries = match settings::parse_jsonc(&text) {
        Ok(Value::Array(entries)) => entries,
        Ok(_) => {
            warnings.push(format!(
                "{}: key bindings must be a JSON list",
                file.display()
            ));
            return (Vec::new(), warnings);
        }
        Err(error) => {
            warnings.push(format!("{}: {error}", file.display()));
            return (Vec::new(), warnings);
        }
    };
    let bindings = entries
        .iter()
        .filter_map(|entry| {
            let command = entry["command"].as_str()?;
            let key = entry["key"].as_str().unwrap_or_default();
            let Some(keystrokes) = workbench::keybinding::to_gpui(key, entry["mac"].as_str())
            else {
                warnings.push(format!("{}: cannot read the key \"{key}\"", file.display()));
                return None;
            };
            let (command, removes) = match command.strip_prefix('-') {
                Some(command) => (command, true),
                None => (command, false),
            };
            Some(UserBinding {
                command: command.to_owned(),
                removes,
                keystrokes,
                when: entry["when"].as_str().map(str::to_owned),
                args: entry.get("args").cloned(),
            })
        })
        .collect();
    (bindings, warnings)
}

/// The keystrokes of every Keel command: the defaults, minus the ones the
/// user removed, plus the ones the user added.
pub fn keel_bindings(user: &[UserBinding]) -> Vec<(&'static KeelCommand, String)> {
    let mut bindings = Vec::new();
    for command in COMMANDS {
        if let Some(key) = command.default_key {
            let keystrokes = workbench::keybinding::to_gpui(key, None).unwrap_or_default();
            let removed = user.iter().any(|binding| {
                binding.removes && binding.command == command.id && binding.keystrokes == keystrokes
            });
            if !removed {
                bindings.push((command, keystrokes));
            }
        }
    }
    for binding in user.iter().filter(|binding| !binding.removes) {
        if let Some(command) = COMMANDS
            .iter()
            .find(|command| command.id == binding.command)
        {
            bindings.push((command, binding.keystrokes.clone()));
        }
    }
    bindings
}

/// Commands whose keys still work in a terminal, as in VS Code's
/// `terminal.integrated.commandsToSkipShell`.
const SKIP_SHELL: &[&str] = &[
    "workbench.action.terminal.toggleTerminal",
    "workbench.action.terminal.new",
    "workbench.view.scm",
];

/// Keys of Keel's commands that a terminal keeps for the shell: those
/// without Cmd, such as Ctrl+R for the history and Ctrl+G, and the chords
/// that start with Cmd+K, so Cmd+K clears the terminal at once.
pub fn window_keys_for_shell(user: &[UserBinding]) -> Vec<String> {
    let mut keys: Vec<String> = keel_bindings(user)
        .into_iter()
        .filter(|(command, keystrokes)| {
            command.context.is_none()
                && !SKIP_SHELL.contains(&command.id)
                && (!keystrokes.contains("cmd-") || keystrokes.starts_with("cmd-k "))
        })
        .map(|(_, keystrokes)| keystrokes)
        .collect();
    keys.sort();
    keys.dedup();
    keys
}

/// Binds Keel's commands. Keys follow the physical layout of non-US
/// keyboards, such as the Italian one, the way macOS apps do.
pub fn bind(user: &[UserBinding], cx: &mut App) -> Vec<String> {
    let mut warnings = Vec::new();
    let mut key_bindings = Vec::new();
    for (command, keystrokes) in keel_bindings(user) {
        let context = command
            .context
            .and_then(|context| gpui::KeyBindingContextPredicate::parse(context).ok())
            .map(std::rc::Rc::new);
        match KeyBinding::load(&keystrokes, (command.action)(), context, true, None, cx) {
            Ok(binding) => key_bindings.push(binding),
            Err(error) => warnings.push(format!("{}: {error}", command.id)),
        }
    }
    key_bindings.extend(explorer::tree_bindings());
    key_bindings.extend(crate::workbench_window::source_control_bindings());
    key_bindings.extend(crate::workbench_window::pdf_bindings());
    key_bindings.extend(crate::workbench_window::find_bindings());
    key_bindings.extend(crate::workbench_window::nav_bindings());
    key_bindings.extend(crate::workbench_window::inline_edit_bindings());
    key_bindings.extend(crate::workbench_window::diff_edit_bindings());
    key_bindings.extend(crate::workbench_window::terminal_bindings(
        &window_keys_for_shell(user),
        cx,
    ));
    // Cmd+Enter inserts a line below, as in VS Code, rather than the
    // editor's own secondary Enter.
    let enter = gpui_component::input::Enter {
        secondary: true,
        shift: false,
    };
    key_bindings.push(KeyBinding::new(
        "cmd-enter",
        gpui::Unbind(enter.name().into()),
        Some(EDITOR_CONTEXT_INPUT),
    ));
    let replace = gpui_component::input::Replace;
    key_bindings.push(KeyBinding::new(
        "cmd-shift-f",
        gpui::Unbind(replace.name().into()),
        Some(EDITOR_CONTEXT_INPUT),
    ));
    key_bindings.push(KeyBinding::new(
        "cmd-alt-f",
        replace,
        Some(EDITOR_CONTEXT_INPUT),
    ));
    cx.bind_keys(key_bindings);
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user(text: &str) -> Vec<UserBinding> {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("keybindings.json");
        std::fs::write(&file, text).unwrap();
        let (bindings, warnings) = read_user_bindings(&file);
        assert!(warnings.is_empty(), "{warnings:?}");
        bindings
    }

    #[test]
    fn terminals_keep_the_shells_keys() {
        let keys = window_keys_for_shell(&[]);
        for key in ["ctrl-r", "ctrl-g", "alt-z", "cmd-k cmd-t"] {
            assert!(keys.contains(&key.to_owned()), "{key} in {keys:?}");
        }
        for key in ["ctrl-`", "cmd-p", "cmd-s", "ctrl-shift-g"] {
            assert!(!keys.contains(&key.to_owned()), "{key} in {keys:?}");
        }
    }

    #[test]
    fn reads_the_vs_code_format() {
        let bindings = user(
            r#"[
                // Cursor-style palette
                { "key": "cmd+shift+a", "command": "workbench.action.showCommands" },
                { "key": "cmd+s", "command": "-workbench.action.files.save" },
                { "key": "ctrl+g", "mac": "cmd+g", "command": "vsauto.start", "when": "editorTextFocus", "args": { "x": 1 } },
            ]"#,
        );
        assert_eq!(bindings.len(), 3);
        assert_eq!(bindings[0].keystrokes, "shift-cmd-a");
        assert!(bindings[1].removes);
        assert_eq!(bindings[1].command, "workbench.action.files.save");
        assert_eq!(bindings[2].keystrokes, "cmd-g");
        assert_eq!(bindings[2].when.as_deref(), Some("editorTextFocus"));
        assert_eq!(bindings[2].args, Some(serde_json::json!({ "x": 1 })));
    }

    #[test]
    fn defaults_can_be_removed_and_added() {
        let bindings = user(
            r#"[
                { "key": "cmd+s", "command": "-workbench.action.files.save" },
                { "key": "cmd+alt+s", "command": "workbench.action.files.save" },
            ]"#,
        );
        let keel = keel_bindings(&bindings);
        let save: Vec<&str> = keel
            .iter()
            .filter(|(command, _)| command.id == "workbench.action.files.save")
            .map(|(_, keystrokes)| keystrokes.as_str())
            .collect();
        assert_eq!(save, ["alt-cmd-s"]);
        assert!(keel.iter().any(
            |(command, keys)| command.id == "workbench.action.showCommands"
                && keys == "shift-cmd-p"
        ));
        assert!(keel.iter().any(
            |(command, keys)| command.id == "workbench.action.selectTheme" && keys == "cmd-k cmd-t"
        ));
    }

    #[test]
    fn no_file_means_the_defaults() {
        let (bindings, warnings) =
            read_user_bindings(Path::new("/nonexistent/keel/keybindings.json"));
        assert!(bindings.is_empty() && warnings.is_empty());
        assert_eq!(keel_bindings(&[]).len(), 141);
    }

    #[test]
    fn unreadable_keys_are_reported() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("keybindings.json");
        std::fs::write(&file, r#"[{ "key": "hyper+x", "command": "a" }]"#).unwrap();
        let (bindings, warnings) = read_user_bindings(&file);
        assert!(bindings.is_empty());
        assert_eq!(warnings.len(), 1);
    }
}
