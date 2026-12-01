# Changelog

What changes in each version of Keel, the latest first. Keel updates
itself: the notes it shows in the update come from here, shorter.

*In italiano: [docs/CHANGELOG.it.md](docs/CHANGELOG.it.md).*

## 0.1.4 — in progress

*The plan, with the reason for each item, is in
[docs/PIANO-0.1.4.md](docs/PIANO-0.1.4.md) (in Italian). Each item says
where it stands: **(to do)**, then **(done)** once it is on `develop`. When
the version comes out the section gets its date and the marks go.*

### Claude

- **Several Claude chats at once** (done): in the same window, in a row
  over the chat, each with its state: working, waiting for you (a
  permission or the plan to approve), stopped, finished and unread. A chat
  out of view goes on, with its own permissions, queue, checkpoints and
  changes; switching stops nothing, and what you wrote in the box stays
  with its chat. The notices say which chat and bring it into view, and
  the Dock counts the chats waiting for you.
- **A worktree per chat, if you want one** (done): an "In a worktree"
  switch under the message box of a new chat, off by default. With the
  first message Keel makes the worktree in `.claude/worktrees/<name>`, the
  same folder as Claude Code's, on the branch `claude/<name>` (the prefix
  is in Settings), and copies in the files listed in `.worktreeinclude`,
  such as `.env`, and Claude Code's local settings. The strip over the
  chat offers the differences against where it parted, the pull request,
  bringing the changes here (a commit and a merge, asked first), opening
  it in a window of its own and closing it (asked first; the branch
  stays). Source Control lists the worktrees too, and makes, opens and
  removes them; "Git: New Worktree…" is in the command palette.
- **A better review of the changes** (done): Accept and Reject on each
  block of a change, beside its comment: rejecting puts back only its
  lines. A Viewed box on each changed file, as on GitHub, which clears
  when Claude changes the file again. Under each answer, the files that
  turn changed with their lines, a click away from what the turn did.
  Ignore Spaces in the tab of a change. "Ask Claude to review" its
  changes, or the whole branch from the palette: each problem comes under
  its line, with its weight (important, there before, a detail), and in a
  card with Fix and Fix All.
- **The new adapter, 0.113** (done): a command's output fills its row
  while it runs; the next message Claude suggests shows in grey in the
  empty box, and Tab or → writes it there (a switch in Settings turns it
  off, as it costs a request each turn); the pencil on your message opens
  it in the box to change and send again, from that point, in a copy of
  the chat; an error says what happened, such as a model that needs usage
  credits; `/plugin` is in the `/` menu. Each model's reasoning levels come
  from the adapter. Subagents show apart, in "What runs in the
  background".
- **Search in chats** (done), in what you wrote and what Claude answered,
  not only in the titles: the words found show under the title. A chat's
  words are taken out of Claude Code's file once and kept until it goes
  on, so a search is quick even among hundreds of megabytes of chats.
- **A side question** (done): ⌘; or `/btw`, and Claude answers from the
  chat in a card over the box; neither the question nor the answer goes
  into the chat.
- **What runs in the background** (done): Claude's subagents, each with
  the step it is at and a stop, and the commands sent to the background,
  until they end, in one card. Claude Code's scheduled tasks stay rows of
  the chat: the adapter gives Keel no way to follow them.
- **Customize Claude** (done), in a tab: the MCP servers with their state,
  Reconnect, Turn On and Turn Off; the permission rules (allow, ask, deny)
  of Claude Code's settings, yours, the project's and the local ones, to
  add and take out; `CLAUDE.md`, to open or start; the hooks.
- **"Add to Claude" from Source Control** (done), with a right click on a
  changed file.
- **A chat in an editor tab** (done), beside the code, and back in the
  panel.

### The project's page

- **Pick an element** (done): ⌘⇧S or the bar's button, a click on a piece
  of the page, and the message to Claude gets its selector, HTML, the CSS
  it really has and a picture of it alone; with Shift, several elements;
  Esc stops.
- **The page's console** (done): logs, warnings and JavaScript errors at
  the bottom of the tab, the errors and warnings counted in its header,
  with "Show to Claude" on each error.
- **Dev servers from `.claude/launch.json`** (done): started and stopped
  from the Server menu in the page's bar, or from the palette, each in a
  terminal of its own; the page opens when the port answers. A server that
  stops by itself keeps its terminal, with what it said, and starts there
  again; one that already answers only gets its page.

### Your own style

- **Your `style.css`** (done): a CSS file in Keel's data folder changes the
  whole interface: the palette's colours, the fonts, and the sizes,
  spacing, corners, borders and shadows of the window's pieces; pieces to
  hide, the sidebar on the right, panels attached to the window's edge.
  "Preferences: Open My Style" opens it, with examples in comments.
  - **Your file always wins:** it comes after Keel's values and the theme,
    it applies before the window shows, and updates never touch it.
  - **The names of the pieces stay stable** across versions: a renamed
    piece keeps its old name too, and a piece that goes is reported in the
    Output.
  - **It applies as you save.** A mistake names its line in the Output and
    the rest of the file holds; "Use My Style" in Settings turns it off;
    starting with ⌥ held, Keel starts without it.
  - **A page with every name,** [docs/STILE.md](docs/STILE.md) (in
    Italian), and Keel's names suggested as you write the file.

### The engine

- **GPUI Kit 0.11 and GPUI 0.3.14** (done): folding by level ("Fold Level
  1" to 7, ⌘K ⌘1…7), macOS's Reduce motion in GPUI's own animations too,
  faster wrapping in large files, fixes for typing with Asian keyboards,
  the first step towards VoiceOver. Keel weighs less: 146 MB 40 seconds
  after starting, against 180 MB on 27 November.

### To fix

- **Claude's adapter starting by itself** (done): nothing in Keel starts
  it unasked, and a test now leaves a window alone for a minute to check.
- **A Keel that did not quit** (done) on the quit signal: it did not
  happen again. With the adapter on, Keel quits in under three seconds and
  the adapter ends with it.
- **Buttons past the edge** (done) with a narrow Claude panel, in the bar
  of a change's tab, in the Git Graph and on the page of all changes.
- **The defects of 0.1.3's tests by hand** (to do), when they come.

*Moved to 0.1.5: "Resolve with Claude" on conflicts, GitHub Actions in the
status bar, Mermaid diagrams and formulas in the Markdown preview.*

## 0.1.3 — 27 November 2026

### Claude

- **Chats of other projects open here,** in the window you work in, with
  Claude working in their folder: a strip over the chat says where, with
  "Open the project". "+" comes back to this project.
- **Write while Claude works:** a message waits over the box and goes as
  soon as the turn ends; several go as one. Esc in the box stops Claude.
- **The open chat comes back** when you open the project again.
- **Bring the code back to a message:** on one of your messages, every
  file changed from that turn on goes back as it was; a file Claude made
  goes to the Trash. From an answer, **go on in a new chat** from there.
- **The plan in a tab:** when Claude asks "Ready to code?", its plan opens
  in the editor, to read whole, change and annotate; "Revise with my
  notes" sends it back.
- **Comments on Claude's changes:** in a change's tab, a line's number or a
  block's 💬 opens a comment; the comments show under their lines and go
  to Claude together, each with its code.
- **Dictation** in the message box: the microphone, or ⌘D.
- **Rename a chat, copy an answer,** and "Add to Claude" with a right click
  on files of the tree.
- **Model names you can read** ("Opus 5.5"), and the Mac stays awake while
  Claude works (Settings › Files and Windows).

### Icons

- **Material Icon Theme built in:** files by name and extension (`.tsx`
  with React's atom, `package.json`, `Dockerfile`…) and folders open or
  closed, from the first start, in the tree, tabs, Git, Search, Quick Open,
  Problems and Claude's panel. The plain symbols stay as "Simple icons".
- **Projects with their own picture** (their icon, favicon or logo) in the
  recent projects and in Claude's chats.

### The page beside the code

- **A web page in a tab:** the project's page (`localhost:3000`) opens in
  Keel, from Ports or the palette, with back, forward, reload, a phone's
  and a tablet's width, Safari's inspector, "Open in the browser" and
  "Show to Claude", which puts a picture of the page in the next message.
  It is macOS's WebKit: its processes exist only while a page is open.

### Git

- **What the branch changes** against `main`, in one page, before opening a
  pull request.
- **The commit message in a big window:** Shift+Esc in the message, or ⤢
  under it; ⌘↩ commits from there.
- **Files dragged from Source Control** into the terminal (their path), the
  editor (they open) or Claude's chat.

### Smaller things

- **Quick Open:** → in an empty field, or ⌥↩, opens a file behind the list
  and keeps the list open.
- **"Don't Show Again"** on the notices that come back (extensions,
  programs in the terminal, long commands, Claude); a command brings them
  back.
- **⌘ with the wheel** makes the terminal's text bigger or smaller.

### Fixed

- The tests of a crate in a subfolder of a project without a Cargo
  workspace did not start.

## 0.1.2 — 25 November 2026

### Claude's panel, redone

- **Sign in and out from the panel.** Without a login, the panel offers a
  Claude subscription (Pro, Max, Team, Enterprise) or the Anthropic
  Console: Claude Code's own login runs in a terminal and the browser
  opens; the chat starts as soon as it lands. The account menu shows the
  plan and the e-mail, and logs out.
- **An API key of your own,** kept in the macOS keychain, never in a file,
  and given to Claude Code when it starts. It can be forgotten again.
- **Model, reasoning and mode in cards** over the message box: the main
  models first and the older ones under "More models"; the reasoning on a
  slider to drag, with a name for each level and Auto as a switch; fast
  mode; the mode (Manual, Accept edits, Plan, Auto, Bypass permissions)
  with a line on what each one does.
- **`/` for commands and skills:** at the start of a message, Claude Code's
  commands and your own skills, filtered as you type.
- **`@` for files and folders:** anywhere in the message, the selection,
  the open files and any file or folder of the project, by fuzzy search.
- **Context and plan limits:** a ring in the message box shows how full the
  chat's context is; its card shows the tokens, the 5-hour and weekly
  limits of your plan with when they reset, read with Claude Code's own
  `/usage` without spending tokens. With an API key, the chat's cost.
- **Chats shared with Claude Code and the Claude app:** a chat continued in
  the terminal, or anywhere else, is read again when you come back to it.
  The Claude app's chats show under their title, one card for each
  project, the open project first; a chat of another project opens in that
  project's window.
- **Delete a chat** from its bin, with a second click to confirm.
- **New look:** Claude's mark, a home with things to ask, your messages in
  bubbles, tools as quiet rows (commands of several lines no longer spill
  over the rows below, and opened rows no longer vanish in a scrolled
  chat), reasoning on one line that opens readable, the plan with its
  progress, permissions in their own card.

### The first minutes

- **Import from VS Code**, as from Cursor: settings, shortcuts, snippets,
  recent projects and extensions. Nothing of Keel's is overwritten.
- **"Set up Keel"** after the first start's welcome: the theme, import
  from the editors found on the Mac, the `keel` command.
- **The `keel` command in the Terminal:** `keel .` opens the folder in Keel
  and gives the prompt back at once, as `code .` does.

### Fixed

- Keel at rest, with a file open, used about 7% of a core and kept its
  graphics memory: now it uses none, and memory went from 272 to 157 MB.
  The caret stops blinking after 10 seconds without typing.

## 0.1.1 — 24 November 2026

- **Settings redrawn:** each page with its icon, one search over every
  setting (name, description and key), cards by group, a mark on what you
  changed and a button back to Keel's value.
- **Keyboard shortcuts** with a search, keys drawn as keys and the buttons
  only on the row under the pointer.
- **Welcome page** with Keel's mark, the actions and the recent projects in
  two columns, and a calm sea at the bottom.
- **A welcome for the first start:** sky, sea and Keel's boat, then "Come
  aboard". Help › Show the Welcome Again plays it again.
- The notices of the open source software built into Keel travel with it,
  in Settings › Updates.

## 0.1.0 — 23 November 2026

The first public version: editor, Git with its graph, terminal, debugger,
tests, pull requests and Claude Code in a single app for the Mac. From here
on, updates come from Keel itself.
