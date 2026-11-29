//! The Explorer: the project's files as a tree, and creating, renaming,
//! moving and trashing them, as in VS Code.

use std::ops::Range;
use std::path::{Path, PathBuf};

use files::{FileTree, Row};
use gpui::{
    AnyElement, ClickEvent, ClipboardItem, Div, Render, ScrollStrategy,
    StatefulInteractiveElement as _, img, uniform_list,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::{Input, InputState};
use gpui_component::menu::ContextMenuExt as _;
use gpui_component::{Icon, Sizable as _};
use gpui_kit_assets::IconName;

use super::shell::{Colors, note, view_header};
use super::*;
use crate::user_style::Restyle as _;

pub(super) const ROW_HEIGHT: f32 = 24.;

/// The height of the tree's rows: the user's style's, else Keel's. The
/// scrolling to a file counts with it too.
pub(super) fn row_height(cx: &App) -> f32 {
    crate::user_style::of(
        &[
            style::Piece::Sidebar,
            style::Piece::Explorer,
            style::Piece::Row,
        ],
        style::States::NONE,
        cx,
    )
    .length(style::Field::Height)
    .unwrap_or(ROW_HEIGHT)
}
pub(super) const INDENT: f32 = 14.;

actions!(
    explorer,
    [
        SelectPrevious,
        SelectNext,
        CollapseSelected,
        ExpandSelected,
        RenameSelected,
        OpenSelected,
        TrashSelected,
        NewFileHere,
        NewFolderHere,
        Refresh,
        CollapseAll
    ]
);

/// Actions of the Explorer's context menu, on a given file or folder.
#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(namespace = explorer, no_json)]
pub struct NewFileIn {
    pub folder: PathBuf,
}

#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(namespace = explorer, no_json)]
pub struct NewFolderIn {
    pub folder: PathBuf,
}

#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(namespace = explorer, no_json)]
pub struct RenamePath {
    pub path: PathBuf,
}

#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(namespace = explorer, no_json)]
pub struct TrashPath {
    pub path: PathBuf,
}

#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(namespace = explorer, no_json)]
pub struct RevealInFinder {
    pub path: PathBuf,
}

#[derive(Clone, Debug, PartialEq, gpui::Action)]
#[action(namespace = explorer, no_json)]
pub struct CopyPath {
    pub path: PathBuf,
    pub relative: bool,
}

/// The keys of the tree, as in VS Code on the Mac.
pub const TREE_CONTEXT: &str = "FileTree";
pub fn tree_bindings() -> Vec<gpui::KeyBinding> {
    use gpui::KeyBinding;
    let context = Some(TREE_CONTEXT);
    vec![
        KeyBinding::new("up", SelectPrevious, context),
        KeyBinding::new("down", SelectNext, context),
        KeyBinding::new("left", CollapseSelected, context),
        KeyBinding::new("right", ExpandSelected, context),
        KeyBinding::new("enter", RenameSelected, context),
        KeyBinding::new("f2", RenameSelected, context),
        KeyBinding::new("cmd-down", OpenSelected, context),
        KeyBinding::new("space", super::explorer_more::QuickLookSelected, context),
        KeyBinding::new("cmd-backspace", TrashSelected, context),
        KeyBinding::new("cmd-c", super::explorer_more::CopyFiles, context),
        KeyBinding::new("cmd-x", super::explorer_more::CutFiles, context),
        KeyBinding::new("cmd-v", super::explorer_more::PasteFiles, context),
        KeyBinding::new("cmd-z", super::explorer_more::UndoFileChange, context),
        KeyBinding::new("cmd-alt-f", super::explorer_more::FilterTree, context),
    ]
}

/// What the name field in the tree is for.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum TreeEditKind {
    NewFile { folder: PathBuf },
    NewFolder { folder: PathBuf },
    Rename { path: PathBuf },
}

pub(super) struct TreeEdit {
    kind: TreeEditKind,
    input: Entity<InputState>,
    _subscription: Subscription,
}

/// A file or folder being dragged in the tree, with the others selected
/// along with it.
#[derive(Clone)]
pub(super) struct DraggedPath {
    pub(super) path: PathBuf,
    pub(super) name: String,
    pub(super) others: Vec<PathBuf>,
}

impl DraggedPath {
    pub(super) fn all(&self) -> Vec<PathBuf> {
        std::iter::once(self.path.clone())
            .chain(self.others.iter().cloned())
            .collect()
    }
}

impl Render for DraggedPath {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .px_2()
            .py_1()
            .rounded(px(6.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.popover)
            .text_sm()
            .text_color(theme.foreground)
            .child(self.name.clone())
    }
}

/// The glob patterns of hidden files: VS Code's defaults and the user's
/// `files.exclude`, where `{ "**/dist": true }` hides `dist`.
pub(super) fn excludes(settings: &Settings) -> Vec<String> {
    let mut patterns: Vec<String> = files::DEFAULT_EXCLUDES
        .iter()
        .map(|pattern| pattern.to_string())
        .collect();
    if let Some(Value::Object(user)) = settings.get("files.exclude") {
        for (pattern, hidden) in user {
            if hidden.as_bool() == Some(true) {
                patterns.push(pattern.clone());
            } else {
                patterns.retain(|known| known != pattern);
            }
        }
    }
    patterns
}

/// The icon and colour of a file, from its name.
pub(super) fn file_icon(name: &str) -> (IconName, Option<u32>) {
    let extension = name
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase());
    match extension.as_deref() {
        Some("ts" | "mts" | "cts") => (IconName::FileCode, Some(0x3178C6)),
        Some("tsx") => (IconName::FileCode, Some(0x3B9EEB)),
        Some("js" | "mjs" | "cjs" | "jsx") => (IconName::FileCode, Some(0xE8D44D)),
        Some("rs") => (IconName::FileCode, Some(0xDEA584)),
        Some("py") => (IconName::FileCode, Some(0x4B8BBE)),
        Some("java") => (IconName::FileCode, Some(0xE76F00)),
        Some("c" | "h") => (IconName::FileCode, Some(0x7F8DB2)),
        Some("cpp" | "cc" | "hpp") => (IconName::FileCode, Some(0xF34B7D)),
        Some("cs") => (IconName::FileCode, Some(0x9B4F96)),
        Some("swift") => (IconName::FileCode, Some(0xF05138)),
        Some("html" | "htm") => (IconName::FileCode, Some(0xE44D26)),
        Some("css" | "scss") => (IconName::FileCode, Some(0x42A5F5)),
        Some("json" | "jsonc") => (IconName::FileBraces, Some(0xCBCB41)),
        Some("toml" | "yaml" | "yml" | "prisma") => (IconName::FileBraces, Some(0x8A8F98)),
        Some("md" | "mdx" | "txt") => (IconName::FileText, Some(0x519ABA)),
        Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "ico") => {
            (IconName::FileImage, Some(0xA074C4))
        }
        _ => (IconName::File, None),
    }
}

impl Workbench {
    // -----------------------------------------------------------------
    // The tree

    /// Builds the tree of the window's project.
    pub(super) fn build_tree(&mut self) {
        let on = |key: &str, default: bool| {
            self.settings
                .get(key)
                .and_then(Value::as_bool)
                .unwrap_or(default)
        };
        let compact = on("explorer.compactFolders", true);
        let nesting = on("explorer.fileNesting.enabled", true).then(|| {
            // `explorer.fileNesting.patterns`, as VS Code writes it: parent
            // names to comma-separated nested names.
            match self
                .settings
                .get("explorer.fileNesting.patterns")
                .and_then(Value::as_object)
            {
                Some(patterns) => patterns
                    .iter()
                    .filter_map(|(parent, children)| {
                        let children = children
                            .as_str()?
                            .split(',')
                            .map(|child| child.trim().to_owned())
                            .filter(|child| !child.is_empty())
                            .collect();
                        Some((parent.clone(), children))
                    })
                    .collect(),
                None => files::default_nesting(),
            }
        });
        self.tree = self.project.root.as_ref().map(|root| {
            let mut tree = FileTree::new(root.clone(), &excludes(&self.settings));
            tree.set_compact(compact);
            tree.set_nesting(nesting);
            tree
        });
        self.tree_changed();
    }

    pub(super) fn tree_changed(&mut self) {
        self.tree_rows = self.tree.as_ref().map(FileTree::rows).unwrap_or_default();
    }

    /// Reads the open folders again.
    pub(super) fn refresh_tree(&mut self, cx: &mut Context<Self>) {
        if let Some(tree) = &mut self.tree {
            tree.refresh();
        }
        self.refresh_npm_scripts();
        self.tree_changed();
        cx.notify();
    }

    /// Opens the folders down to the active file and selects it, as VS
    /// Code's `explorer.autoReveal` does, and scrolls the tree to it when it
    /// is out of sight. A differences tab counts as its file.
    pub(super) fn reveal_active_in_tree(&mut self, cx: &App) {
        let auto_reveal = self
            .settings
            .get("explorer.autoReveal")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let Some(path) = self.active_file_path() else {
            return;
        };
        if !auto_reveal {
            return;
        }
        let changed = self.tree_selection.as_ref() != Some(&path);
        if let Some(tree) = &mut self.tree {
            tree.reveal(&path);
            self.tree_selection = Some(path);
            self.tree_changed();
            // Coming back to the same file leaves the tree where you put it.
            if changed && !self.restoring {
                self.scroll_tree_to_selection(cx);
            }
        }
    }

    /// Scrolls the tree so the selected row shows, in the middle, unless
    /// it shows already.
    pub(super) fn scroll_tree_to_selection(&self, cx: &App) {
        let Some(index) = self.selected_index() else {
            return;
        };
        let (top, height) = {
            let state = self.tree_scroll.0.borrow();
            let handle = &state.base_handle;
            (-handle.offset().y, handle.bounds().size.height)
        };
        let row = px(row_height(cx));
        let row_top = row * index as f32;
        let visible = height > px(0.) && row_top >= top && row_top + row <= top + height;
        if !visible {
            self.tree_scroll
                .scroll_to_item(index, ScrollStrategy::Center);
        }
    }

    /// A breadcrumb's folder: what it holds, folders first, to open a file
    /// next to the one in view or go further down; the first entry shows
    /// the folder in the Explorer.
    pub(super) fn browse_folder(
        &mut self,
        folder: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let strings = self.strings();
        let excludes = excludes(&self.settings);
        let mut entries: Vec<(bool, String, PathBuf)> = std::fs::read_dir(&folder)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().into_owned();
                let hidden = excludes
                    .iter()
                    .any(|pattern| pattern.trim_start_matches("**/") == name);
                (!hidden).then(|| (path.is_dir(), name, path))
            })
            .collect();
        entries.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| files::compare_names(&a.1, &b.1)));
        let mut items = vec![crate::quick_pick::PickItem::new(
            strings.explorer_show_in_tree,
        )];
        items.extend(entries.iter().map(|(is_dir, name, _)| {
            let mut item = crate::quick_pick::PickItem::new(if *is_dir {
                format!("{name}/")
            } else {
                name.clone()
            });
            item.keywords.push(name.clone());
            item
        }));
        let title = folder
            .file_name()
            .map(|name| name.to_string_lossy().into_owned());
        let chosen = crate::quick_pick::show(title, None, items, window, cx);
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Some(picked)) = chosen.await else {
                return;
            };
            this.update_in(cx, |this, window, cx| {
                if picked == 0 {
                    this.show_folder_in_tree(&folder, cx);
                    return;
                }
                let (is_dir, _, path) = entries[picked - 1].clone();
                if is_dir {
                    this.browse_folder(path, window, cx);
                } else {
                    this.open_file(&path, window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Opens the Explorer on a folder and selects it.
    pub(super) fn show_folder_in_tree(&mut self, folder: &Path, cx: &mut Context<Self>) {
        let Some(tree) = &mut self.tree else {
            return;
        };
        tree.reveal(folder);
        tree.expand(folder);
        self.tree_selection = Some(folder.to_path_buf());
        self.layout
            .show_side_view(crate::layout::SideView::Explorer);
        self.tree_changed();
        cx.notify();
    }

    /// The file the active tab shows: its own, or the one whose
    /// differences it shows.
    fn active_file_path(&self) -> Option<PathBuf> {
        let pane = self.panes.get(self.active)?;
        let document = self.documents.get(&pane.uri)?;
        if let Some(path) = document.disk_path() {
            return Some(path.to_path_buf());
        }
        match &document.backing {
            Backing::Diff(tab) => {
                let path = Path::new(&tab.path);
                if path.is_absolute() {
                    return Some(path.to_path_buf());
                }
                let real = self.scm.repo.as_ref()?.absolute(&tab.path);
                Some(self.project_spelling(&real))
            }
            Backing::Preview(tab) => Uri::parse(&tab.source)?.file_path(),
            _ => None,
        }
    }

    /// A path as git gives it, with links resolved, spelled from the
    /// project's folder as Keel opened it.
    pub(super) fn project_spelling(&self, real: &Path) -> PathBuf {
        let Some(root) = &self.project.root else {
            return real.to_path_buf();
        };
        let real_root = root.canonicalize().unwrap_or_else(|_| root.clone());
        match real.strip_prefix(&real_root) {
            Ok(inside) => root.join(inside),
            Err(_) => real.to_path_buf(),
        }
    }

    pub(super) fn selected_index(&self) -> Option<usize> {
        let selection = self.tree_selection.as_ref()?;
        self.tree_rows.iter().position(|row| &row.path == selection)
    }

    /// The folder new files go in: the selected folder, the selected file's
    /// folder, or the project.
    fn target_folder(&self) -> Option<PathBuf> {
        let root = self.project.root.clone()?;
        let Some(selection) = &self.tree_selection else {
            return Some(root);
        };
        Some(if selection.is_dir() {
            selection.clone()
        } else {
            selection.parent().map(Path::to_path_buf).unwrap_or(root)
        })
    }

    fn click_tree_row(
        &mut self,
        index: usize,
        event: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(row) = self.tree_rows.get(index).cloned() else {
            return;
        };
        let modifiers = event.modifiers();
        // Cmd and Shift choose rows; Alt opens to the side.
        if modifiers.platform || modifiers.shift {
            self.choose_row(index, modifiers.shift);
            self.tree_focus.focus(window, cx);
            cx.notify();
            return;
        }
        self.tree_extras.selected.clear();
        self.tree_selection = Some(row.path.clone());
        if modifiers.alt && !row.is_dir {
            self.open_to_side(&row.path, window, cx);
            return;
        }
        if row.is_dir {
            if let Some(tree) = &mut self.tree {
                tree.toggle(&row.path);
            }
            self.tree_changed();
            self.tree_focus.focus(window, cx);
        } else {
            // One click shows the file in a preview tab and keeps the
            // keyboard in the tree; a double click keeps the tab and moves
            // to the editor.
            if event.click_count() < 2 {
                self.open_file_as(&row.path, OpenAs::Preview, window, cx);
                self.tree_focus.focus(window, cx);
            } else {
                self.open_file_as(&row.path, OpenAs::Normal, window, cx);
            }
        }
        cx.notify();
    }

    /// While a name is being typed, the tree's keys (arrows, Enter, space,
    /// Backspace) belong to the name field.
    pub(super) fn typing_a_name(&self, cx: &mut Context<Self>) -> bool {
        if self.tree_edit.is_some() {
            cx.propagate();
            return true;
        }
        false
    }

    fn move_selection(&mut self, step: isize, cx: &mut Context<Self>) {
        if self.tree_rows.is_empty() {
            return;
        }
        let last = self.tree_rows.len() as isize - 1;
        let index = match self.selected_index() {
            Some(index) => (index as isize + step).clamp(0, last),
            None if step > 0 => 0,
            None => last,
        };
        self.tree_selection = Some(self.tree_rows[index as usize].path.clone());
        cx.notify();
    }

    fn collapse_selected(&mut self, cx: &mut Context<Self>) {
        let Some(index) = self.selected_index() else {
            return;
        };
        let row = self.tree_rows[index].clone();
        if row.is_dir && row.expanded {
            if let Some(tree) = &mut self.tree {
                tree.collapse(&row.path);
            }
            self.tree_changed();
        } else if row.depth > 0 {
            self.tree_selection = row.path.parent().map(Path::to_path_buf);
        }
        cx.notify();
    }

    fn expand_selected(&mut self, cx: &mut Context<Self>) {
        let Some(index) = self.selected_index() else {
            return;
        };
        let row = self.tree_rows[index].clone();
        if !row.is_dir {
            return;
        }
        if row.expanded {
            if let Some(child) = self.tree_rows.get(index + 1)
                && child.depth > row.depth
            {
                self.tree_selection = Some(child.path.clone());
            }
        } else if let Some(tree) = &mut self.tree {
            tree.expand(&row.path);
            self.tree_changed();
        }
        cx.notify();
    }

    pub(super) fn open_selected(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(index) = self.selected_index() else {
            return;
        };
        let row = self.tree_rows[index].clone();
        if row.is_dir {
            if let Some(tree) = &mut self.tree {
                tree.toggle(&row.path);
            }
            self.tree_changed();
        } else {
            self.open_file(&row.path, window, cx);
        }
        cx.notify();
    }

    // -----------------------------------------------------------------
    // Creating and renaming

    pub(super) fn start_tree_edit(
        &mut self,
        kind: TreeEditKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(tree) = &mut self.tree else {
            return;
        };
        self.layout
            .show_side_view(crate::layout::SideView::Explorer);
        let (value, selected) = match &kind {
            TreeEditKind::NewFile { folder } | TreeEditKind::NewFolder { folder } => {
                tree.expand(folder);
                (String::new(), 0..0)
            }
            TreeEditKind::Rename { path } => {
                let name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                // Select the name without its extension, as Finder does.
                let stem = match name.rfind('.') {
                    Some(dot) if dot > 0 && !path.is_dir() => dot,
                    _ => name.len(),
                };
                (name, 0..stem)
            }
        };
        self.tree_changed();
        let input = cx.new(|cx| InputState::new(window, cx).default_value(value));
        input.update(cx, |input, cx| {
            input.set_selected_range(selected, cx);
            input.focus(window, cx);
        });
        let subscription = cx.subscribe_in(
            &input,
            window,
            |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::PressEnter { .. } => this.finish_tree_edit(true, window, cx),
                InputEvent::Blur => this.finish_tree_edit(true, window, cx),
                _ => {}
            },
        );
        self.tree_edit = Some(TreeEdit {
            kind,
            input,
            _subscription: subscription,
        });
        cx.notify();
    }

    /// Ends the name field: creates or renames with the typed name, or
    /// leaves everything as it was.
    pub(super) fn finish_tree_edit(
        &mut self,
        commit: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(edit) = self.tree_edit.take() else {
            return;
        };
        let name = edit.input.read(cx).value().trim().to_owned();
        self.tree_focus.focus(window, cx);
        cx.notify();
        if !commit || name.is_empty() {
            return;
        }
        if let TreeEditKind::Rename { path } = &edit.kind {
            // The imports follow the renamed file, where a server knows how.
            let (path, target) = (path.clone(), path.with_file_name(&name));
            self.move_with_imports(
                vec![(path.clone(), target)],
                move |this, window, cx| match files::rename(&path, &name) {
                    Ok(target) => {
                        this.path_moved(&path, &target, window, cx);
                        this.tree_extras
                            .changes
                            .push(super::explorer_more::FileChange::Moved {
                                from: path.clone(),
                                to: target.clone(),
                            });
                        this.after_file_change(Some(target), cx);
                    }
                    Err(error) => {
                        let message = this.strings().could_not_change(&name, &error.to_string());
                        this.report(message);
                    }
                },
                window,
                cx,
            );
            return;
        }
        let result = match &edit.kind {
            TreeEditKind::NewFile { folder } => files::create_file(folder, &name),
            TreeEditKind::NewFolder { folder } => files::create_folder(folder, &name),
            TreeEditKind::Rename { .. } => return,
        };
        if let Ok(made) = &result {
            self.tree_extras
                .changes
                .push(super::explorer_more::FileChange::Made(made.clone()));
        }
        match result {
            Ok(path) => {
                self.refresh_tree(cx);
                if let Some(tree) = &mut self.tree {
                    tree.reveal(&path);
                }
                self.tree_changed();
                self.tree_selection = Some(path.clone());
                if matches!(edit.kind, TreeEditKind::NewFile { .. }) {
                    self.open_file(&path, window, cx);
                }
            }
            Err(error) => {
                let message = self.strings().could_not_change(&name, &error.to_string());
                self.report(message);
            }
        }
    }

    // -----------------------------------------------------------------
    // Moving and trashing

    /// Moves a file or folder into another folder, after asking.
    /// Moves files and folders into another folder, after asking once;
    /// the imports that point at them follow, where a server knows how.
    pub(super) fn move_paths(
        &mut self,
        paths: Vec<PathBuf>,
        folder: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let paths: Vec<PathBuf> = paths
            .into_iter()
            .filter(|path| path.parent() != Some(folder.as_path()) && !folder.starts_with(path))
            .collect();
        let Some(path) = paths.first().cloned() else {
            return;
        };
        let strings = self.strings();
        let name = if paths.len() == 1 {
            display_file_name(&path)
        } else {
            strings.explorer_items(paths.len())
        };
        let message = strings.move_question(&name, &display_file_name(&folder));
        let answer = window.prompt(
            PromptLevel::Info,
            &message,
            None,
            &[strings.explorer_move, strings.cancel],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            if answer.await != Ok(0) {
                return;
            }
            this.update_in(cx, |this, window, cx| {
                let moves: Vec<(PathBuf, PathBuf)> = paths
                    .iter()
                    .filter_map(|path| Some((path.clone(), folder.join(path.file_name()?))))
                    .collect();
                this.move_with_imports(
                    moves,
                    move |this, window, cx| {
                        let mut last = None;
                        for path in &paths {
                            match files::move_into(path, &folder) {
                                Ok(target) => {
                                    this.path_moved(path, &target, window, cx);
                                    this.tree_extras.changes.push(
                                        super::explorer_more::FileChange::Moved {
                                            from: path.clone(),
                                            to: target.clone(),
                                        },
                                    );
                                    last = Some(target);
                                }
                                Err(error) => {
                                    let message = this.strings().could_not_change(
                                        &display_file_name(path),
                                        &error.to_string(),
                                    );
                                    this.report(message);
                                }
                            }
                        }
                        this.after_file_change(last, cx);
                    },
                    window,
                    cx,
                );
            })
            .ok();
        })
        .detach();
    }

    /// Moves a file or folder to the Trash, after asking.
    fn trash_path(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        if Some(&path) == self.project.root.as_ref() {
            return;
        }
        let strings = self.strings();
        let name = display_file_name(&path);
        let answer = window.prompt(
            PromptLevel::Warning,
            &strings.trash_question(&name),
            Some(strings.trash_detail),
            &[strings.explorer_trash, strings.cancel],
            cx,
        );
        cx.spawn_in(window, async move |this, cx| {
            if answer.await != Ok(0) {
                return;
            }
            this.update_in(cx, |this, _, cx| {
                match files::trash(&path) {
                    Ok(()) => this.remember_trashed(&path),
                    Err(error) => {
                        let message = this.strings().could_not_change(&name, &error.to_string());
                        this.report(message);
                    }
                }
                if this.tree_selection.as_ref() == Some(&path) {
                    this.tree_selection = path.parent().map(Path::to_path_buf);
                }
                this.refresh_tree(cx);
            })
            .ok();
        })
        .detach();
    }

    /// Keeps open documents on their files after a rename or a move: a
    /// file, or every file inside a folder.
    pub(super) fn path_moved(
        &mut self,
        from: &Path,
        to: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let moved: Vec<(String, PathBuf)> = self
            .documents
            .values()
            .filter_map(|document| match &document.backing {
                Backing::File(_) | Backing::Image(_) => {
                    let rest = document.disk_path()?.strip_prefix(from).ok()?;
                    let target = if rest.as_os_str().is_empty() {
                        to.to_path_buf()
                    } else {
                        to.join(rest)
                    };
                    Some((document.uri.clone(), target))
                }
                _ => None,
            })
            .collect();
        for (old_uri, target) in moved {
            let Some(mut document) = self.documents.remove(&old_uri) else {
                continue;
            };
            let new_uri = Uri::file(&target).to_string();
            match &mut document.backing {
                Backing::File(file) => file.set_path(target.clone()),
                Backing::Image(path) => *path = target.clone(),
                Backing::Untitled
                | Backing::Extension
                | Backing::Diff(_)
                | Backing::Preview(_)
                | Backing::Pdf(_)
                | Backing::Graph(_)
                | Backing::ExtensionDetails(_)
                | Backing::Results(_)
                | Backing::Library
                | Backing::Page(_) => {}
            }
            document.uri = new_uri.clone();
            document.language_id = self.language_id_for(&target);
            self.notify_host("documents/closed", json!({ "uri": old_uri }));
            self.notify_host(
                "documents/opened",
                json!({
                    "uri": new_uri,
                    "languageId": document.language_id,
                    "version": document.version,
                    "text": document.synced_text,
                    "isDirty": document.modified,
                }),
            );
            self.documents.insert(new_uri.clone(), document);
            self.retarget_uri(&old_uri, &new_uri);
            if self.tree_selection.as_deref() == Some(from) {
                self.tree_selection = Some(to.to_path_buf());
            }
        }
        self.publish_editors(window, cx);
        self.refresh_title(window);
    }

    // -----------------------------------------------------------------
    // Drawing

    pub(super) fn render_explorer(
        &self,
        colors: Colors,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let strings = self.strings();
        let Some(root) = self.project.root.clone() else {
            return note(strings.no_folder.to_owned(), colors).into_any_element();
        };
        let toolbar_button = |id: &'static str, icon: IconName, tooltip: &'static str| {
            Button::new(id)
                .ghost()
                .small()
                .icon(Icon::new(icon))
                .tooltip(tooltip)
        };
        let header = view_header(&self.project.name, colors, cx)
            .child(
                toolbar_button(
                    "explorer-new-file",
                    IconName::FilePlus,
                    strings.explorer_new_file,
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    if let Some(folder) = this.target_folder() {
                        this.start_tree_edit(TreeEditKind::NewFile { folder }, window, cx);
                    }
                })),
            )
            .child(
                toolbar_button(
                    "explorer-new-folder",
                    IconName::FolderPlus,
                    strings.explorer_new_folder,
                )
                .on_click(cx.listener(|this, _, window, cx| {
                    if let Some(folder) = this.target_folder() {
                        this.start_tree_edit(TreeEditKind::NewFolder { folder }, window, cx);
                    }
                })),
            )
            .child(
                toolbar_button(
                    "explorer-refresh",
                    IconName::RefreshCw,
                    strings.explorer_refresh,
                )
                .on_click(cx.listener(|this, _, _, cx| this.refresh_tree(cx))),
            )
            .child(
                toolbar_button(
                    "explorer-collapse",
                    IconName::ChevronsDownUp,
                    strings.explorer_collapse,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Some(tree) = &mut this.tree {
                        tree.collapse_all();
                    }
                    this.tree_changed();
                    cx.notify();
                })),
            );

        let count = self.tree_rows.len() + usize::from(self.new_entry_slot().is_some());
        let focus = self.tree_focus.clone();
        let list = uniform_list(
            "file-tree",
            count,
            cx.processor(|this, range: Range<usize>, window, cx| {
                this.render_tree_rows(range, window, cx)
            }),
        )
        .track_scroll(&self.tree_scroll)
        .size_full();
        let root_for_menu = root.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(header)
            .children(self.render_tree_filter(colors, cx))
            .when(self.tree_extras.filter.is_none(), |explorer| {
                explorer.child(
                    div()
                        .id("file-tree-area")
                        .flex_1()
                        .min_h_0()
                        .key_context(TREE_CONTEXT)
                        .track_focus(&self.tree_focus)
                        .on_action(cx.listener(|this, _: &SelectPrevious, _, cx| {
                            if !this.typing_a_name(cx) {
                                this.move_selection(-1, cx)
                            }
                        }))
                        .on_action(cx.listener(|this, _: &SelectNext, _, cx| {
                            if !this.typing_a_name(cx) {
                                this.move_selection(1, cx)
                            }
                        }))
                        .on_action(cx.listener(|this, _: &CollapseSelected, _, cx| {
                            if !this.typing_a_name(cx) {
                                this.collapse_selected(cx)
                            }
                        }))
                        .on_action(cx.listener(|this, _: &ExpandSelected, _, cx| {
                            if !this.typing_a_name(cx) {
                                this.expand_selected(cx)
                            }
                        }))
                        .on_action(cx.listener(|this, _: &OpenSelected, window, cx| {
                            if !this.typing_a_name(cx) {
                                this.open_selected(window, cx)
                            }
                        }))
                        .on_action(cx.listener(|this, _: &RenameSelected, window, cx| {
                            if this.typing_a_name(cx) {
                                return;
                            }
                            if let Some(path) = this.tree_selection.clone() {
                                this.start_tree_edit(TreeEditKind::Rename { path }, window, cx);
                            }
                        }))
                        .on_action(cx.listener(|this, _: &TrashSelected, window, cx| {
                            if this.typing_a_name(cx) {
                                return;
                            }
                            let chosen = this.chosen_paths();
                            if chosen.len() > 1 {
                                this.trash_paths(chosen, window, cx);
                            } else if let Some(path) = this.tree_selection.clone() {
                                this.trash_path(path, window, cx);
                            }
                        }))
                        .group("file-tree-area")
                        .relative()
                        .on_scroll(cx.listener(|this, _, _, cx| this.tree_scrolled(cx)))
                        .drag_over::<gpui::ExternalPaths>(move |style, _, _, _| {
                            style.bg(colors.hover)
                        })
                        .on_drop(cx.listener({
                            let root = root.clone();
                            move |this, paths: &gpui::ExternalPaths, window, cx| {
                                this.drop_external(paths, root.clone(), window, cx)
                            }
                        }))
                        .drag_over::<DraggedPath>(move |style, _, _, _| style.bg(colors.hover))
                        .on_drop(cx.listener({
                            let root = root.clone();
                            move |this, dragged: &DraggedPath, window, cx| {
                                this.move_paths(dragged.all(), root.clone(), window, cx)
                            }
                        }))
                        .context_menu(move |menu, _, _| {
                            menu.action_context(focus.clone())
                                .menu(
                                    strings.explorer_new_file,
                                    Box::new(NewFileIn {
                                        folder: root_for_menu.clone(),
                                    }),
                                )
                                .menu(
                                    strings.explorer_new_folder,
                                    Box::new(NewFolderIn {
                                        folder: root_for_menu.clone(),
                                    }),
                                )
                        })
                        .child(list)
                        .children(self.render_sticky_folders(colors, cx))
                        // An empty folder says so, with where to start.
                        .when(count == 0, |tree| {
                            tree.child(note(strings.explorer_empty.to_owned(), colors))
                        }),
                )
            })
            .children(self.render_outline(colors, window, cx))
            .children(self.render_npm_scripts(colors, window, cx))
            .into_any_element()
    }

    /// Where the field for a new file or folder sits: just under its
    /// folder, as `(row index, depth)`.
    fn new_entry_slot(&self) -> Option<(usize, usize)> {
        let edit = self.tree_edit.as_ref()?;
        let folder = match &edit.kind {
            TreeEditKind::NewFile { folder } | TreeEditKind::NewFolder { folder } => folder,
            TreeEditKind::Rename { .. } => return None,
        };
        if Some(folder) == self.project.root.as_ref() {
            return Some((0, 0));
        }
        let index = self.tree_rows.iter().position(|row| &row.path == folder)?;
        Some((index + 1, self.tree_rows[index].depth + 1))
    }

    fn render_tree_rows(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let colors = Colors::new(cx);
        let tree_focused = self.tree_focus.contains_focused(window, cx);
        let slot = self.new_entry_slot();
        range
            .map(|index| match slot {
                Some((at, depth)) if index == at => {
                    self.render_new_entry(depth, colors, row_height(cx))
                }
                Some((at, _)) if index > at => {
                    self.render_tree_row(index - 1, colors, tree_focused, cx)
                }
                _ => self.render_tree_row(index, colors, tree_focused, cx),
            })
            .collect()
    }

    fn render_new_entry(&self, depth: usize, colors: Colors, row: f32) -> AnyElement {
        let Some(edit) = &self.tree_edit else {
            return div().into_any_element();
        };
        let icon = match edit.kind {
            TreeEditKind::NewFolder { .. } => IconName::Folder,
            _ => IconName::File,
        };
        div()
            .h(px(row))
            .pl(px(8. + depth as f32 * INDENT + 16.))
            .pr_2()
            .flex()
            .items_center()
            .gap_1p5()
            .child(Icon::new(icon).small().text_color(colors.muted))
            .child(div().flex_1().child(Input::new(&edit.input).xsmall()))
            .into_any_element()
    }

    fn render_tree_row(
        &self,
        index: usize,
        colors: Colors,
        tree_focused: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(row) = self.tree_rows.get(index).cloned() else {
            return div().into_any_element();
        };
        let strings = self.strings();
        let Row {
            path,
            name,
            depth,
            is_dir,
            expanded,
            ignored,
            nested,
        } = row;
        let selected = self.tree_selection.as_ref() == Some(&path) || self.is_chosen(&path);
        let renaming = matches!(
            &self.tree_edit,
            Some(TreeEdit { kind: TreeEditKind::Rename { path: renamed }, .. }) if *renamed == path
        );
        let chevron = if let Some(open) = nested {
            // A file with others nested under it opens like a folder.
            let nest = path.clone();
            div()
                .id(("tree-nest", index))
                .size(px(12.))
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    if let Some(tree) = &mut this.tree {
                        tree.toggle_nest(&nest);
                    }
                    this.tree_changed();
                    cx.notify();
                }))
                .child(
                    Icon::new(if open {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronRight
                    })
                    .xsmall()
                    .text_color(colors.faint),
                )
                .into_any_element()
        } else if is_dir {
            Icon::new(if expanded {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            })
            .xsmall()
            .text_color(colors.faint)
            .into_any_element()
        } else {
            div().w(px(12.)).into_any_element()
        };
        let icon = if let Some(picture) = self.themed_icon(&path, is_dir, expanded, cx) {
            img(picture).size(px(16.)).flex_none().into_any_element()
        } else if is_dir {
            Icon::new(if expanded {
                IconName::FolderOpen
            } else {
                IconName::Folder
            })
            .small()
            .text_color(colors.accent)
            .into_any_element()
        } else {
            self.file_icon_element(&path, cx)
        };
        let label = if renaming {
            match &self.tree_edit {
                Some(edit) => div()
                    .flex_1()
                    .child(Input::new(&edit.input).xsmall())
                    .into_any_element(),
                None => div().into_any_element(),
            }
        } else {
            // Errors in red and warnings in yellow, as in VS Code; then
            // git's colours, with the letter at the right, or a dot on a
            // folder holding changes.
            let mark = self.problems.marks.get(&path).copied();
            let git = self.git_marks.of(&path, is_dir);
            let theme = cx.theme();
            let color = match (mark, git) {
                (Some((true, _)), _) => theme.danger,
                (Some((false, _)), _) => theme.warning,
                (None, Some(git)) => git.color(cx),
                (None, None) if ignored => colors.faint,
                (None, None) => colors.text,
            };
            let git_badge = git.map(|git| {
                let text = if is_dir { "•" } else { git.letter() };
                div()
                    .flex_none()
                    .w(px(12.))
                    .flex()
                    .justify_center()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(git.color(cx))
                    .child(text)
            });
            // Changed by Claude and not looked at yet: a spark, on the file
            // and on the closed folders holding it.
            let touched = !self.claude_touched.is_empty()
                && if is_dir {
                    !expanded
                        && self
                            .claude_touched
                            .iter()
                            .any(|file| file.starts_with(&path))
                } else {
                    self.claude_touched.contains(&path)
                };
            let touched_tip = self.strings().explorer_touched_by_claude;
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap_1()
                .text_color(color)
                .child(div().flex_1().min_w_0().truncate().child(name.clone()))
                .when(touched, |label| {
                    label.child(
                        div()
                            .id(("claude-touched", index))
                            .flex_none()
                            .tooltip(move |window, cx| {
                                gpui_component::tooltip::Tooltip::new(touched_tip).build(window, cx)
                            })
                            .child(
                                Icon::new(IconName::Sparkles)
                                    .xsmall()
                                    .text_color(colors.accent),
                            ),
                    )
                })
                .when_some(mark.filter(|(_, count)| *count > 0), |label, (_, count)| {
                    label.child(div().flex_none().text_xs().child(count.to_string()))
                })
                .children(git_badge)
                .into_any_element()
        };
        let drop_folder = if is_dir {
            path.clone()
        } else {
            path.parent().map(Path::to_path_buf).unwrap_or_default()
        };
        let focus = self.tree_focus.clone();
        let menu_path = path.clone();
        let menu_folder = drop_folder.clone();
        let external_folder = drop_folder.clone();
        let hover_folder = (is_dir && !expanded).then(|| path.clone());
        let others: Vec<PathBuf> = if selected {
            self.chosen_paths()
                .into_iter()
                .filter(|other| *other != path)
                .collect()
        } else {
            Vec::new()
        };
        let compare_with = self
            .tree_extras
            .compare_with
            .clone()
            .filter(|other| *other != path);
        // The user's style.css, over Keel's look of the row.
        let piece = [
            style::Piece::Sidebar,
            style::Piece::Explorer,
            style::Piece::Row,
        ];
        let states = style::States::NONE
            .with(style::States::SELECTED, selected)
            .with(style::States::FOCUSED, selected && tree_focused);
        let mine = crate::user_style::refinement(&piece, states, cx);
        let mine_hover = crate::user_style::hover_refinement(&piece, states, cx);
        div()
            .id(("tree-row", index))
            .relative()
            .children(super::explorer_more::indent_guides(depth, colors))
            .h(px(ROW_HEIGHT))
            .w_full()
            .pl(px(8. + depth as f32 * INDENT))
            .pr_2()
            .flex()
            .items_center()
            .gap_1p5()
            .text_sm()
            .rounded(px(6.))
            .when(selected, |row| {
                row.bg(if tree_focused {
                    colors.selected
                } else {
                    colors.hover
                })
            })
            .when(!selected, |row| {
                row.hover(|row| row.bg(colors.hover).restyle(mine_hover.as_ref()))
            })
            .restyle(mine.as_ref())
            .when(selected, |row| match &mine_hover {
                Some(hovered) => row.hover(|row| row.restyle(Some(hovered))),
                None => row,
            })
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                this.click_tree_row(index, event, window, cx)
            }))
            .on_drag(
                DraggedPath {
                    path: path.clone(),
                    name: name.clone(),
                    others,
                },
                |dragged, _, _, cx| cx.new(|_| dragged.clone()),
            )
            .drag_over::<DraggedPath>(move |style, _, _, _| style.bg(colors.selected))
            .drag_over::<gpui::ExternalPaths>(move |style, _, _, _| style.bg(colors.selected))
            .on_drag_move::<DraggedPath>(cx.listener(
                move |this, event: &gpui::DragMoveEvent<DraggedPath>, window, cx| {
                    // Out of the window, the files go on to the Finder,
                    // Mail or Slack.
                    if super::left_the_window(event.event.position, window) {
                        let paths = event.drag(cx).all();
                        if crate::mac::drag_files_out(&paths) {
                            cx.stop_active_drag(window);
                        }
                        return;
                    }
                    if event.bounds.contains(&event.event.position) {
                        this.drag_over_folder(hover_folder.clone(), cx);
                    }
                },
            ))
            .on_drop(cx.listener(move |this, dragged: &DraggedPath, window, cx| {
                this.move_paths(dragged.all(), drop_folder.clone(), window, cx)
            }))
            .on_drop(
                cx.listener(move |this, paths: &gpui::ExternalPaths, window, cx| {
                    this.drop_external(paths, external_folder.clone(), window, cx)
                }),
            )
            .context_menu(move |menu, _, _| {
                let menu = menu.action_context(focus.clone());
                let menu = if is_dir {
                    menu.menu(
                        strings.explorer_new_file,
                        Box::new(NewFileIn {
                            folder: menu_folder.clone(),
                        }),
                    )
                    .menu(
                        strings.explorer_new_folder,
                        Box::new(NewFolderIn {
                            folder: menu_folder.clone(),
                        }),
                    )
                    .separator()
                } else {
                    menu
                };
                let menu = if is_dir {
                    menu
                } else {
                    menu.menu(
                        strings.explorer_open_to_side,
                        Box::new(super::explorer_more::OpenToSide {
                            path: menu_path.clone(),
                        }),
                    )
                    .separator()
                    .menu(
                        strings.command_file_history,
                        Box::new(super::blame::ShowFileHistoryOf {
                            path: menu_path.clone(),
                        }),
                    )
                    .menu(
                        strings.history_menu,
                        Box::new(super::local_history::ShowLocalHistoryOf {
                            path: menu_path.clone(),
                        }),
                    )
                };
                let menu = match &compare_with {
                    Some(other) if !is_dir => menu.separator().menu(
                        strings.explorer_compare_with(&display_file_name(other)),
                        Box::new(super::explorer_more::CompareWithSelected {
                            path: menu_path.clone(),
                        }),
                    ),
                    _ if !is_dir => menu.separator().menu(
                        strings.explorer_select_compare,
                        Box::new(super::explorer_more::SelectForCompare {
                            path: menu_path.clone(),
                        }),
                    ),
                    _ => menu,
                };
                menu.separator()
                    .menu(
                        strings.agent_add_to_claude,
                        Box::new(super::explorer_more::AddToClaude {
                            path: menu_path.clone(),
                        }),
                    )
                    .separator()
                    .menu(
                        strings.explorer_cut,
                        Box::new(super::explorer_more::CutFiles),
                    )
                    .menu(
                        strings.explorer_copy,
                        Box::new(super::explorer_more::CopyFiles),
                    )
                    .menu(
                        strings.explorer_paste,
                        Box::new(super::explorer_more::PasteFiles),
                    )
                    .menu(
                        strings.explorer_duplicate,
                        Box::new(super::explorer_more::DuplicateFiles),
                    )
                    .separator()
                    .menu(
                        strings.explorer_find_in_folder,
                        Box::new(super::explorer_more::SearchInFolder {
                            path: menu_path.clone(),
                        }),
                    )
                    .menu(
                        strings.explorer_open_terminal,
                        Box::new(super::explorer_more::OpenInTerminal {
                            path: menu_path.clone(),
                        }),
                    )
                    .menu(
                        strings.explorer_reveal,
                        Box::new(RevealInFinder {
                            path: menu_path.clone(),
                        }),
                    )
                    .separator()
                    .menu(
                        strings.explorer_copy_path,
                        Box::new(CopyPath {
                            path: menu_path.clone(),
                            relative: false,
                        }),
                    )
                    .menu(
                        strings.explorer_copy_relative,
                        Box::new(CopyPath {
                            path: menu_path.clone(),
                            relative: true,
                        }),
                    )
                    .separator()
                    .menu(
                        strings.explorer_rename,
                        Box::new(RenamePath {
                            path: menu_path.clone(),
                        }),
                    )
                    .menu(
                        strings.explorer_trash,
                        Box::new(TrashPath {
                            path: menu_path.clone(),
                        }),
                    )
            })
            .child(chevron)
            .child(icon)
            .child(label)
            .into_any_element()
    }

    /// The handlers of the Explorer's actions, for the window's root.
    pub(super) fn explorer_actions(&self, root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(cx.listener(|this, action: &NewFileIn, window, cx| {
            this.start_tree_edit(
                TreeEditKind::NewFile {
                    folder: action.folder.clone(),
                },
                window,
                cx,
            )
        }))
        .on_action(cx.listener(|this, action: &NewFolderIn, window, cx| {
            this.start_tree_edit(
                TreeEditKind::NewFolder {
                    folder: action.folder.clone(),
                },
                window,
                cx,
            )
        }))
        .on_action(cx.listener(|this, action: &RenamePath, window, cx| {
            this.start_tree_edit(
                TreeEditKind::Rename {
                    path: action.path.clone(),
                },
                window,
                cx,
            )
        }))
        .on_action(cx.listener(|this, action: &TrashPath, window, cx| {
            this.trash_path(action.path.clone(), window, cx)
        }))
        .on_action(cx.listener(|_, action: &RevealInFinder, _, cx| cx.reveal_path(&action.path)))
        .on_action(cx.listener(|this, action: &CopyPath, _, cx| {
            let text = match (&this.project.root, action.relative) {
                (Some(root), true) => action
                    .path
                    .strip_prefix(root)
                    .unwrap_or(&action.path)
                    .display()
                    .to_string(),
                _ => action.path.display().to_string(),
            };
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }))
        .on_action(cx.listener(|this, _: &NewFileHere, window, cx| {
            if let Some(folder) = this.target_folder() {
                this.start_tree_edit(TreeEditKind::NewFile { folder }, window, cx);
            }
        }))
        .on_action(cx.listener(|this, _: &NewFolderHere, window, cx| {
            if let Some(folder) = this.target_folder() {
                this.start_tree_edit(TreeEditKind::NewFolder { folder }, window, cx);
            }
        }))
        .on_action(cx.listener(|this, _: &Refresh, _, cx| this.refresh_tree(cx)))
        .on_action(cx.listener(|this, _: &CollapseAll, _, cx| {
            if let Some(tree) = &mut this.tree {
                tree.collapse_all();
            }
            this.tree_changed();
            cx.notify();
        }))
    }
}

fn display_file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use gpui::{TestAppContext, VisualTestContext};

    use super::*;

    fn set_up(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            language::register_grammars();
            crate::workbench_window::init(cx);
        });
    }

    /// A project with `src/app.ts` open, in English.
    fn project_window(
        cx: &mut TestAppContext,
    ) -> (
        tempfile::TempDir,
        PathBuf,
        Entity<Workbench>,
        &mut VisualTestContext,
    ) {
        set_up(cx);
        let folder = tempfile::tempdir().unwrap();
        let base = fs::canonicalize(folder.path()).unwrap();
        let root = base.join("Hospitality");
        fs::create_dir_all(root.join("src/components")).unwrap();
        fs::write(root.join("src/app.ts"), "export {};\n").unwrap();
        fs::write(root.join("src/components/card.tsx"), "").unwrap();
        fs::write(root.join("README.md"), "").unwrap();
        let settings_file = base.join("settings.json");
        fs::write(&settings_file, r#"{ "keel.language": "en" }"#).unwrap();
        let settings = Settings::load(&settings_file, None);
        let opening = Opening::new(Some(root.clone()), Some(root.join("src/app.ts")));
        let (view, cx) =
            cx.add_window_view(|window, cx| Workbench::new(opening, settings, None, window, cx));
        (folder, root, view, cx)
    }

    fn shown(view: &Entity<Workbench>, cx: &mut VisualTestContext) -> Vec<String> {
        view.read_with(cx, |view, _| {
            view.tree_rows
                .iter()
                .map(|row| format!("{}{}", "  ".repeat(row.depth), row.name))
                .collect()
        })
    }

    fn selected(view: &Entity<Workbench>, cx: &mut VisualTestContext) -> Option<String> {
        view.read_with(cx, |view, _| {
            view.tree_selection
                .as_ref()
                .and_then(|path| path.file_name())
                .map(|name| name.to_string_lossy().into_owned())
        })
    }

    #[gpui::test]
    fn the_open_file_is_revealed_and_the_keys_move_around(cx: &mut TestAppContext) {
        let (_folder, _root, view, cx) = project_window(cx);
        assert_eq!(
            shown(&view, cx),
            ["src", "  components", "  app.ts", "README.md"]
        );
        assert_eq!(selected(&view, cx).as_deref(), Some("app.ts"));

        view.update_in(cx, |view, window, cx| view.tree_focus.focus(window, cx));
        cx.simulate_keystrokes("up");
        assert_eq!(selected(&view, cx).as_deref(), Some("components"));
        cx.simulate_keystrokes("right");
        assert!(shown(&view, cx).contains(&"    card.tsx".to_owned()));
        cx.simulate_keystrokes("right");
        assert_eq!(selected(&view, cx).as_deref(), Some("card.tsx"));
        cx.simulate_keystrokes("left");
        assert_eq!(selected(&view, cx).as_deref(), Some("components"));
        cx.simulate_keystrokes("left");
        assert!(!shown(&view, cx).contains(&"    card.tsx".to_owned()));
        cx.simulate_keystrokes("down down");
        assert_eq!(selected(&view, cx).as_deref(), Some("README.md"));
        cx.simulate_keystrokes("cmd-down");
        let title = view.read_with(cx, |view, _| view.window_title());
        assert_eq!(title, "README.md — Hospitality");
    }

    #[gpui::test]
    fn new_files_and_folders_are_named_in_the_tree(cx: &mut TestAppContext) {
        let (_folder, root, view, cx) = project_window(cx);
        let src = root.join("src");
        view.update_in(cx, |view, window, cx| {
            view.start_tree_edit(
                TreeEditKind::NewFile {
                    folder: src.clone(),
                },
                window,
                cx,
            )
        });
        cx.simulate_input("lib/utils.ts");
        cx.simulate_keystrokes("enter");
        assert!(src.join("lib/utils.ts").is_file());
        let title = view.read_with(cx, |view, _| view.window_title());
        assert_eq!(title, "utils.ts — Hospitality");
        assert!(shown(&view, cx).contains(&"    utils.ts".to_owned()));

        // Escape leaves without creating anything.
        view.update_in(cx, |view, window, cx| {
            view.start_tree_edit(
                TreeEditKind::NewFolder {
                    folder: root.clone(),
                },
                window,
                cx,
            )
        });
        cx.simulate_input("public");
        cx.simulate_keystrokes("escape");
        assert!(!root.join("public").exists());
        assert!(view.read_with(cx, |view, _| view.tree_edit.is_none()));
    }

    #[gpui::test]
    fn renaming_and_moving_keep_open_files_open(cx: &mut TestAppContext) {
        let (_folder, root, view, cx) = project_window(cx);
        let app = root.join("src/app.ts");
        view.update_in(cx, |view, window, cx| {
            view.start_tree_edit(TreeEditKind::Rename { path: app.clone() }, window, cx)
        });
        // The name is selected without its extension.
        cx.simulate_input("main");
        cx.simulate_keystrokes("enter");
        let main = root.join("src/main.ts");
        assert!(main.is_file() && !app.exists());
        view.read_with(cx, |view, _| {
            assert_eq!(view.window_title(), "main.ts — Hospitality");
            assert!(view.documents.contains_key(&Uri::file(&main).to_string()));
        });

        // Moving the folder asks first, then keeps the file open.
        view.update_in(cx, |view, window, cx| {
            view.move_paths(
                vec![root.join("src")],
                root.join("src/components"),
                window,
                cx,
            )
        });
        assert!(!cx.has_pending_prompt(), "a folder cannot go inside itself");
        fs::create_dir_all(root.join("lib")).unwrap();
        view.update_in(cx, |view, window, cx| {
            view.move_paths(vec![root.join("src")], root.join("lib"), window, cx)
        });
        assert!(cx.has_pending_prompt());
        cx.simulate_prompt_answer("Move");
        cx.run_until_parked();
        let moved = root.join("lib/src/main.ts");
        assert!(moved.is_file());
        view.read_with(cx, |view, _| {
            assert!(view.documents.contains_key(&Uri::file(&moved).to_string()));
        });
    }

    /// The tree stays where you scrolled it while another view is in
    /// front, and goes to a file opened elsewhere only when it is out of
    /// sight.
    #[gpui::test]
    fn the_tree_keeps_its_place_and_finds_the_open_file(cx: &mut TestAppContext) {
        let (_folder, root, view, cx) = project_window(cx);
        for index in 0..200 {
            fs::write(root.join(format!("note-{index:03}.md")), "").unwrap();
        }
        view.update(cx, |view, cx| view.refresh_tree(cx));
        let draw = |cx: &mut VisualTestContext| {
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
        };
        let top = |view: &Entity<Workbench>, cx: &mut VisualTestContext| {
            view.read_with(cx, |view, _| {
                -view.tree_scroll.0.borrow().base_handle.offset().y.as_f32()
            })
        };
        draw(cx);
        view.read_with(cx, |view, _| {
            view.tree_scroll
                .0
                .borrow()
                .base_handle
                .set_offset(gpui::point(px(0.), px(-2400.)));
        });
        draw(cx);
        assert_eq!(top(&view, cx), 2400.);

        for side in [
            SideView::Search,
            SideView::SourceControl,
            SideView::Explorer,
        ] {
            view.update(cx, |view, cx| view.show_side_view(side, cx));
            draw(cx);
        }
        assert_eq!(top(&view, cx), 2400., "back where it was");

        // A file far above: the tree goes to it.
        view.update_in(cx, |view, window, cx| {
            view.open_file(&root.join("note-005.md"), window, cx)
        });
        draw(cx);
        let found = top(&view, cx);
        assert!(found < 400., "scrolled up to the file, at {found}");
        // Another file already in sight: the tree does not move.
        view.update_in(cx, |view, window, cx| {
            view.open_file(&root.join("note-006.md"), window, cx)
        });
        draw(cx);
        assert_eq!(top(&view, cx), found);
    }
}
