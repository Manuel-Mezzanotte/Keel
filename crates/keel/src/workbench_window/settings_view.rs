//! The Settings tab (Cmd+,): the settings Keel reads, by page, with a
//! switch, a menu, a number or a text field each, as VS Code's settings
//! editor. A change is written to the user's `settings.json` at once,
//! keeping its comments, and takes effect in the window.
//! "Open Settings (JSON)" opens the file itself.

use extensions::configuration::{self, SettingKind};
use gpui::{AnyWindowHandle, SharedString, WeakEntity};

use super::*;

/// The special tabs drawn by Keel rather than an editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PageKind {
    Settings,
    Keybindings,
    Pulls,
    /// A web page; each has its own uri, this one and a number.
    Web,
    /// "Customize Claude": MCP servers, permissions, CLAUDE.md, hooks.
    Customize,
    /// The chat of Claude, in a tab beside the code.
    AgentChat,
}

impl PageKind {
    pub(super) fn uri(self) -> &'static str {
        match self {
            PageKind::Settings => "keel-settings:",
            PageKind::Keybindings => "keel-keybindings:",
            PageKind::Pulls => "keel-pulls:",
            PageKind::Web => "keel-web:",
            PageKind::Customize => "keel-claude-customize:",
            PageKind::AgentChat => "keel-claude-chat:",
        }
    }
}

/// What kind of value a setting takes.
#[derive(Clone, Copy)]
pub(super) enum Kind {
    Switch,
    Number {
        min: f64,
        max: f64,
    },
    /// The values and their names in Italian and English.
    Choice(&'static [(&'static str, &'static str, &'static str)]),
    Text,
    /// An object or a list: edited in `settings.json`.
    Json,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Page {
    Appearance,
    Editor,
    Files,
    Terminal,
    Git,
    Languages,
    Extensions,
    Updates,
}

pub(super) struct Entry {
    pub(super) key: &'static str,
    pub(super) page: Page,
    pub(super) kind: Kind,
    /// The value when nobody sets it, as JSON.
    pub(super) default: &'static str,
    pub(super) title: (&'static str, &'static str),
    pub(super) description: (&'static str, &'static str),
}

const ON_OFF: &[(&str, &str, &str)] = &[("off", "Spento", "Off"), ("on", "Acceso", "On")];

/// Every setting the window offers, as VS Code names them.
pub(super) const CATALOG: &[Entry] = &[
    Entry {
        key: crate::user_style::ENABLED_SETTING,
        page: Page::Appearance,
        kind: Kind::Switch,
        default: "true",
        title: ("Usa il mio stile", "Use My Style"),
        description: (
            "Il file style.css, nella cartella dei dati di Keel, cambia l'aspetto di tutta la finestra e vince su Keel e sul tema. «Preferenze: Apri il mio stile» lo apre. Spento, Keel torna com'è di serie.",
            "The style.css file, in Keel's data folder, changes how the whole window looks and wins over Keel and the theme. \"Preferences: Open My Style\" opens it. Off, Keel looks as it comes.",
        ),
    },
    Entry {
        key: super::look::STYLE_SETTING,
        page: Page::Appearance,
        kind: Kind::Choice(&[
            ("floating", "Pannelli sospesi", "Floating Panels"),
            ("flat", "Piatto", "Flat"),
        ]),
        default: "\"floating\"",
        title: ("Stile della finestra", "Window Style"),
        description: (
            "Pannelli arrotondati sospesi sullo sfondo, oppure piatti e divisi da linee sottili.",
            "Rounded panels floating on the background, or flat ones divided by thin lines.",
        ),
    },
    Entry {
        key: super::look::MOTION_SETTING,
        page: Page::Appearance,
        kind: Kind::Switch,
        default: "true",
        title: ("Animazioni", "Animations"),
        description: (
            "I pannelli scorrono, le viste compaiono, le finestre si aprono con garbo. Riduci movimento di macOS le spegne comunque.",
            "Panels slide, views fade in, overlays open gently. macOS's Reduce Motion turns them off anyway.",
        ),
    },
    Entry {
        key: super::look::RADIUS_SETTING,
        page: Page::Appearance,
        kind: Kind::Number { min: 0., max: 24. },
        default: "12",
        title: ("Raggio dei pannelli", "Panel Corner Radius"),
        description: (
            "Quanto sono arrotondati gli angoli dei pannelli sospesi, in punti.",
            "How round the corners of the floating panels are, in points.",
        ),
    },
    Entry {
        key: super::look::GAP_SETTING,
        page: Page::Appearance,
        kind: Kind::Number { min: 0., max: 24. },
        default: "8",
        title: ("Spazio fra i pannelli", "Panel Spacing"),
        description: (
            "Lo spazio attorno ai pannelli sospesi, in punti.",
            "The space around the floating panels, in points.",
        ),
    },
    Entry {
        key: "workbench.editor.wrapTabs",
        page: Page::Appearance,
        kind: Kind::Switch,
        default: "false",
        title: ("Schede su più righe", "Wrap Tabs"),
        description: (
            "Quando le schede non ci stanno, vanno a capo invece di scorrere.",
            "When the tabs do not fit, they wrap to more rows instead of scrolling.",
        ),
    },
    Entry {
        key: "keel.language",
        page: Page::Appearance,
        kind: Kind::Choice(&[
            ("auto", "Come macOS", "Like macOS"),
            ("it", "Italiano", "Italian"),
            ("en", "Inglese", "English"),
        ]),
        default: "\"auto\"",
        title: ("Lingua", "Language"),
        description: (
            "La lingua dei menu e dei testi di Keel.",
            "The language of Keel's menus and texts.",
        ),
    },
    Entry {
        key: "workbench.colorTheme",
        page: Page::Appearance,
        kind: Kind::Text,
        default: "\"Mezzanotte\"",
        title: ("Tema dei colori", "Color Theme"),
        description: (
            "Il nome del tema; «Preferenze: Tema colori» li elenca.",
            "The theme's name; \"Preferences: Color Theme\" lists them.",
        ),
    },
    Entry {
        key: "window.autoDetectColorScheme",
        page: Page::Appearance,
        kind: Kind::Switch,
        default: "false",
        title: (
            "Segui chiaro e scuro di macOS",
            "Follow macOS Light and Dark",
        ),
        description: (
            "Usa il tema chiaro o scuro preferito secondo l'aspetto di macOS.",
            "Use the preferred light or dark theme as macOS changes appearance.",
        ),
    },
    Entry {
        key: "workbench.preferredDarkColorTheme",
        page: Page::Appearance,
        kind: Kind::Text,
        default: "\"Mezzanotte\"",
        title: ("Tema scuro preferito", "Preferred Dark Theme"),
        description: (
            "Il tema quando macOS è scuro.",
            "The theme when macOS is dark.",
        ),
    },
    Entry {
        key: "workbench.preferredLightColorTheme",
        page: Page::Appearance,
        kind: Kind::Text,
        default: "\"Chiaro\"",
        title: ("Tema chiaro preferito", "Preferred Light Theme"),
        description: (
            "Il tema quando macOS è chiaro.",
            "The theme when macOS is light.",
        ),
    },
    Entry {
        key: "breadcrumbs.enabled",
        page: Page::Appearance,
        kind: Kind::Switch,
        default: "true",
        title: ("Percorso sopra l'editor", "Breadcrumbs"),
        description: (
            "Mostra il percorso del file sotto le schede.",
            "Show the file's path under the tabs.",
        ),
    },
    Entry {
        key: "editor.fontSize",
        page: Page::Editor,
        kind: Kind::Number { min: 6., max: 72. },
        default: "14",
        title: ("Dimensione del testo", "Font Size"),
        description: (
            "In punti. Cmd+= e Cmd+- la cambiano per la sessione.",
            "In points. Cmd+= and Cmd+- change it for the session.",
        ),
    },
    Entry {
        key: "editor.tabSize",
        page: Page::Editor,
        kind: Kind::Number { min: 1., max: 16. },
        default: "2",
        title: ("Larghezza del rientro", "Tab Size"),
        description: (
            "Quanti spazi vale un rientro.",
            "How many spaces an indentation is.",
        ),
    },
    Entry {
        key: "editor.cursorSmoothCaretAnimation",
        page: Page::Editor,
        kind: Kind::Choice(&[("on", "Acceso", "On"), ("off", "Spento", "Off")]),
        default: "\"on\"",
        title: ("Cursore che scivola", "Smooth Caret Animation"),
        description: (
            "Il cursore scivola dove va invece di saltare. Riduci movimento di macOS lo ferma.",
            "The caret glides to where it goes instead of jumping. macOS's Reduce Motion stops it.",
        ),
    },
    Entry {
        key: "editor.cursorBlinking",
        page: Page::Editor,
        kind: Kind::Choice(&[("blink", "Lampeggia", "Blink"), ("solid", "Fermo", "Solid")]),
        default: "\"blink\"",
        title: ("Cursore che lampeggia", "Cursor Blinking"),
        description: (
            "Il cursore lampeggia mentre scrivi e si ferma, sempre visibile, dopo dieci secondi senza far niente.",
            "The cursor blinks while you type and holds still, always visible, after ten seconds of nothing.",
        ),
    },
    Entry {
        key: "editor.detectIndentation",
        page: Page::Editor,
        kind: Kind::Switch,
        default: "true",
        title: ("Rileva il rientro", "Detect Indentation"),
        description: (
            "Il rientro di ogni file si legge dalle sue righe, sopra le impostazioni.",
            "Each file's indentation is read from its lines, over the settings.",
        ),
    },
    Entry {
        key: "editor.insertSpaces",
        page: Page::Editor,
        kind: Kind::Switch,
        default: "true",
        title: ("Rientra con spazi", "Insert Spaces"),
        description: (
            "Spenta, Tab scrive un tab vero. I Makefile usano sempre i tab.",
            "Off, Tab types a real tab. Makefiles always use tabs.",
        ),
    },
    Entry {
        key: "editor.wordWrap",
        page: Page::Editor,
        kind: Kind::Choice(ON_OFF),
        default: "\"off\"",
        title: ("A capo automatico", "Word Wrap"),
        description: (
            "Le righe lunghe vanno a capo; Alt+Z lo cambia al volo.",
            "Long lines wrap; Alt+Z toggles it.",
        ),
    },
    Entry {
        key: "editor.formatOnSave",
        page: Page::Editor,
        kind: Kind::Switch,
        default: "false",
        title: ("Formatta al salvataggio", "Format on Save"),
        description: (
            "Cmd+S formatta il file prima di salvarlo.",
            "Cmd+S formats the file before saving it.",
        ),
    },
    Entry {
        key: "editor.defaultFormatter",
        page: Page::Editor,
        kind: Kind::Text,
        default: "\"\"",
        title: ("Chi formatta", "Default Formatter"),
        description: (
            "Vuoto: Prettier del progetto se c'è, altrimenti il server del linguaggio. «esbenp.prettier-vscode» vale Prettier.",
            "Empty: the project's Prettier if any, otherwise the language server. \"esbenp.prettier-vscode\" means Prettier.",
        ),
    },
    Entry {
        key: "editor.codeActionsOnSave",
        page: Page::Editor,
        kind: Kind::Json,
        default: "{}",
        title: ("Azioni al salvataggio", "Code Actions on Save"),
        description: (
            "Per esempio { \"source.fixAll.eslint\": \"explicit\" }.",
            "For example { \"source.fixAll.eslint\": \"explicit\" }.",
        ),
    },
    Entry {
        key: "editor.stickyScroll.enabled",
        page: Page::Editor,
        kind: Kind::Switch,
        default: "true",
        title: ("Righe ferme in alto (sticky scroll)", "Sticky Scroll"),
        description: (
            "Le prime righe dei blocchi in cui sei restano in cima. Vale per i file aperti dopo.",
            "The first lines of the blocks you are in stay at the top. Applies to files opened after.",
        ),
    },
    Entry {
        key: "editor.glyphMargin",
        page: Page::Editor,
        kind: Kind::Switch,
        default: "true",
        title: ("Margine dei punti di interruzione", "Breakpoint Margin"),
        description: (
            "Accanto ai numeri di riga, nei file che si possono eseguire con il debug. Senza, i punti si mettono con F9.",
            "Beside the line numbers, in files that can be debugged. Without it, F9 sets breakpoints.",
        ),
    },
    Entry {
        key: "debug.inlineValues",
        page: Page::Editor,
        kind: Kind::Choice(&[
            ("auto", "Accanto alle righe", "Beside the Lines"),
            ("off", "Mai", "Never"),
        ]),
        default: "\"auto\"",
        title: ("Valori durante il debug", "Values While Debugging"),
        description: (
            "Quando il programma è fermo, il valore delle variabili in fondo alle righe che le nominano.",
            "When the program is stopped, the values of the variables at the end of the lines that name them.",
        ),
    },
    Entry {
        key: "editor.rulers",
        page: Page::Editor,
        kind: Kind::Json,
        default: "[]",
        title: ("Righelli", "Rulers"),
        description: (
            "Linee verticali alle colonne indicate, come [80, 100], o con il loro colore: { \"column\": 100, \"color\": \"#ff000060\" }.",
            "Vertical lines at the given columns, such as [80, 100], or with their color: { \"column\": 100, \"color\": \"#ff000060\" }.",
        ),
    },
    Entry {
        key: "editor.codeLens",
        page: Page::Editor,
        kind: Kind::Switch,
        default: "true",
        title: ("Riferimenti a fine riga", "References at Line Ends"),
        description: (
            "«3 riferimenti» in fondo alle dichiarazioni, dal server del linguaggio; un clic li apre.",
            "«3 references» at the end of declarations, from the language server; a click opens them.",
        ),
    },
    Entry {
        key: "editor.inlayHints.enabled",
        page: Page::Editor,
        kind: Kind::Choice(&[
            (
                "offUnlessPressed",
                "Tenendo premuti Ctrl+Opzione",
                "While Ctrl+Option Is Held",
            ),
            ("on", "Sempre", "Always"),
            (
                "onUnlessPressed",
                "Nascosti tenendo premuti Ctrl+Opzione",
                "Hidden While Ctrl+Option Is Held",
            ),
            ("off", "Mai", "Never"),
        ]),
        default: "\"offUnlessPressed\"",
        title: ("Tipi suggeriti", "Inlay Hints"),
        description: (
            "I tipi che il server del linguaggio deduce, attenuati in fondo alla riga.",
            "The types the language server infers, dimmed at the end of the line.",
        ),
    },
    Entry {
        key: "editor.minimap.enabled",
        page: Page::Editor,
        kind: Kind::Switch,
        default: "true",
        title: ("Minimappa", "Minimap"),
        description: (
            "Il file in piccolo a destra. Vale per i file aperti dopo.",
            "The file in small on the right. Applies to files opened after.",
        ),
    },
    Entry {
        key: "workbench.editor.enablePreview",
        page: Page::Editor,
        kind: Kind::Switch,
        default: "true",
        title: ("Schede di anteprima", "Preview Tabs"),
        description: (
            "Un file aperto con un clic prende il posto del precedente finché non lo modifichi.",
            "A file opened with one click takes the previous one's place until you edit it.",
        ),
    },
    Entry {
        key: "diffEditor.renderSideBySide",
        page: Page::Editor,
        kind: Kind::Switch,
        default: "true",
        title: ("Differenze affiancate", "Side by Side Diff"),
        description: (
            "Spenta, le differenze sono in una colonna sola.",
            "Off, differences are in a single column.",
        ),
    },
    Entry {
        key: "files.autoSave",
        page: Page::Files,
        kind: Kind::Choice(&[
            ("off", "Spento", "Off"),
            ("afterDelay", "Dopo una pausa", "After Delay"),
            ("onFocusChange", "Cambiando editor", "On Focus Change"),
            ("onWindowChange", "Cambiando finestra", "On Window Change"),
        ]),
        default: if cfg!(test) {
            "\"off\""
        } else {
            "\"afterDelay\""
        },
        title: ("Salvataggio automatico", "Auto Save"),
        description: (
            "Quando salvare i file da soli.",
            "When to save files by themselves.",
        ),
    },
    Entry {
        key: "files.autoSaveDelay",
        page: Page::Files,
        kind: Kind::Number {
            min: 100.,
            max: 60_000.,
        },
        default: "1000",
        title: ("Pausa del salvataggio automatico", "Auto Save Delay"),
        description: (
            "In millisecondi, con «Dopo una pausa».",
            "In milliseconds, with \"After Delay\".",
        ),
    },
    Entry {
        key: "files.trimTrailingWhitespace",
        page: Page::Files,
        kind: Kind::Switch,
        default: "false",
        title: (
            "Togli gli spazi in fondo alle righe",
            "Trim Trailing Whitespace",
        ),
        description: ("Al salvataggio.", "On save."),
    },
    Entry {
        key: "files.insertFinalNewline",
        page: Page::Files,
        kind: Kind::Switch,
        default: "false",
        title: ("A capo alla fine del file", "Insert Final Newline"),
        description: ("Al salvataggio.", "On save."),
    },
    Entry {
        key: "files.hotExit",
        page: Page::Files,
        kind: Kind::Choice(&[
            ("onExit", "All'uscita", "On Exit"),
            ("off", "Spento", "Off"),
        ]),
        default: "\"onExit\"",
        title: ("Uscita senza domande", "Hot Exit"),
        description: (
            "Cmd+Q tiene le modifiche non salvate per la prossima volta.",
            "Cmd+Q keeps unsaved changes for next time.",
        ),
    },
    Entry {
        key: "window.restoreWindows",
        page: Page::Files,
        kind: Kind::Choice(&[("all", "Tutte", "All"), ("none", "Nessuna", "None")]),
        default: "\"all\"",
        title: ("Riapri le finestre", "Restore Windows"),
        description: (
            "Aprendo Keel senza percorso.",
            "When Keel opens without a path.",
        ),
    },
    Entry {
        key: super::notices::HIDDEN_SETTING,
        page: Page::Files,
        kind: Kind::Json,
        default: "[]",
        title: ("Avvisi nascosti", "Hidden Notifications"),
        description: (
            "Gli avvisi chiusi con «Non mostrare più». Il comando «Avvisi: mostra di nuovo quelli nascosti» li fa tornare tutti.",
            "The notifications closed with «Don't Show Again». The command «Notifications: Show Hidden Ones Again» brings them all back.",
        ),
    },
    Entry {
        key: super::agent_panel::KEEP_AWAKE_SETTING,
        page: Page::Files,
        kind: Kind::Switch,
        default: "true",
        title: (
            "Mac sveglio mentre Claude lavora",
            "Mac Awake While Claude Works",
        ),
        description: (
            "Il Mac non va in stop mentre Claude risponde; lo schermo si spegne e si blocca come sempre.",
            "The Mac does not go to sleep while Claude answers; the screen still dims and locks as usual.",
        ),
    },
    Entry {
        key: super::agent_panel::PROMPT_SUGGESTIONS_SETTING,
        page: Page::Files,
        kind: Kind::Switch,
        default: "true",
        title: ("Prossimo messaggio suggerito", "Next Message Suggested"),
        description: (
            "Dopo ogni risposta Claude propone il messaggio che potresti mandare, in grigio nel campo: Tab o → lo scrive. Costa una richiesta in più a ogni turno. Spento, il suggerimento sparisce subito e Claude smette di prepararlo dalla prossima volta che parte.",
            "After each answer Claude proposes the message you might send, in grey in the box: Tab or → writes it. It costs one more request each turn. Turned off, the suggestion goes at once and Claude stops making it from the next time it starts.",
        ),
    },
    Entry {
        key: "explorer.autoReveal",
        page: Page::Files,
        kind: Kind::Switch,
        default: "true",
        title: ("Mostra il file nell'albero", "Auto Reveal"),
        description: (
            "L'Esplora risorse segue il file aperto.",
            "The Explorer follows the open file.",
        ),
    },
    Entry {
        key: "npm.enableScriptExplorer",
        page: Page::Files,
        kind: Kind::Switch,
        default: "true",
        title: ("Script npm sotto i file", "NPM Scripts in the Explorer"),
        description: (
            "Mostra gli script di package.json sotto l'albero dei file.",
            "Show package.json's scripts under the file tree.",
        ),
    },
    Entry {
        key: "files.exclude",
        page: Page::Files,
        kind: Kind::Json,
        default: "{}",
        title: ("File nascosti", "Files Exclude"),
        description: (
            "Per esempio { \"**/dist\": true }.",
            "For example { \"**/dist\": true }.",
        ),
    },
    Entry {
        key: "terminal.integrated.fontSize",
        page: Page::Terminal,
        kind: Kind::Number { min: 6., max: 72. },
        default: "12",
        title: ("Dimensione del testo", "Font Size"),
        description: ("Del terminale, in punti.", "Of the terminal, in points."),
    },
    Entry {
        key: "terminal.integrated.fontFamily",
        page: Page::Terminal,
        kind: Kind::Text,
        default: "\"\"",
        title: ("Carattere", "Font Family"),
        description: ("Vuoto: quello dell'editor.", "Empty: the editor's."),
    },
    Entry {
        key: "terminal.integrated.macOptionIsMeta",
        page: Page::Terminal,
        kind: Kind::Switch,
        default: "false",
        title: ("Alt come Meta", "Option Is Meta"),
        description: (
            "Per le scorciatoie di zsh e di Emacs; spenta, Alt scrive le lettere accentate.",
            "For zsh and Emacs shortcuts; off, Option types accented letters.",
        ),
    },
    Entry {
        key: "keel.languageServers.autoInstall",
        page: Page::Languages,
        kind: Kind::Switch,
        default: "true",
        title: ("Installa i server da solo", "Install Servers Automatically"),
        description: (
            "Scarica il server di un linguaggio la prima volta che serve.",
            "Download a language's server the first time it is needed.",
        ),
    },
    Entry {
        key: "keel.languageServers.disabled",
        page: Page::Languages,
        kind: Kind::Json,
        default: "[]",
        title: ("Server spenti", "Disabled Servers"),
        description: (
            "Per esempio [\"eslint\", \"tailwindcss\"].",
            "For example [\"eslint\", \"tailwindcss\"].",
        ),
    },
    Entry {
        key: "explorer.compactFolders",
        page: Page::Files,
        kind: Kind::Switch,
        default: "true",
        title: ("Cartelle compatte", "Compact Folders"),
        description: (
            "Una cartella che contiene solo un'altra cartella si mostra su una riga, come src/main/java.",
            "A folder holding only one folder shows on one row, as src/main/java.",
        ),
    },
    Entry {
        key: "explorer.fileNesting.enabled",
        page: Page::Files,
        kind: Kind::Switch,
        default: "true",
        title: ("File annidati", "File Nesting"),
        description: (
            "I file legati si raccolgono sotto un altro: il lock sotto package.json, i test sotto il loro file.",
            "Related files gather under another: the lock under package.json, tests under their file.",
        ),
    },
    Entry {
        key: super::chat_worktrees::PREFIX_SETTING,
        page: Page::Git,
        kind: Kind::Text,
        default: "\"claude\"",
        title: ("Prefisso dei rami dei worktree", "Worktree Branch Prefix"),
        description: (
            "Un worktree di una chat di Claude sta in .claude/worktrees, sul ramo «prefisso/nome», come «claude/calm-tide». Vuoto, il ramo è solo il nome.",
            "A worktree of a Claude chat lives in .claude/worktrees, on the branch “prefix/name”, as “claude/calm-tide”. Empty, the branch is the name alone.",
        ),
    },
    Entry {
        key: "git.autofetch",
        page: Page::Git,
        kind: Kind::Switch,
        default: "true",
        title: ("Fetch automatico", "Auto Fetch"),
        description: (
            "Chiede al remoto ogni tanto se ci sono commit nuovi, e te lo dice.",
            "Asks the remote now and then for new commits, and tells you.",
        ),
    },
    Entry {
        key: "git.autofetchPeriod",
        page: Page::Git,
        kind: Kind::Number {
            min: 30.,
            max: 86_400.,
        },
        default: "180",
        title: ("Ogni quanto", "Auto Fetch Period"),
        description: ("In secondi.", "In seconds."),
    },
    Entry {
        key: "git.enableSmartCommit",
        page: Page::Git,
        kind: Kind::Switch,
        default: "false",
        title: ("Commit di tutto", "Smart Commit"),
        description: (
            "Senza niente in stage, il commit prende tutte le modifiche senza chiedere.",
            "With nothing staged, a commit takes every change without asking.",
        ),
    },
    Entry {
        key: "git.postCommitCommand",
        page: Page::Git,
        kind: Kind::Choice(&[
            ("none", "Niente", "None"),
            ("push", "Push", "Push"),
            ("sync", "Sincronizza", "Sync"),
        ]),
        default: "\"none\"",
        title: ("Dopo il commit", "After Commit"),
        description: (
            "Cosa fare subito dopo ogni commit.",
            "What to do right after each commit.",
        ),
    },
    Entry {
        key: "git.branchProtection",
        page: Page::Git,
        kind: Kind::Json,
        default: "[]",
        title: ("Branch protetti", "Protected Branches"),
        description: (
            "Prima di un commit su questi chiede conferma, per esempio [\"main\"].",
            "Asks before a commit on these, for example [\"main\"].",
        ),
    },
    Entry {
        key: "git.blame.statusBarItem.enabled",
        page: Page::Git,
        kind: Kind::Switch,
        default: "true",
        title: ("Autore della riga", "Line Author"),
        description: (
            "Nella barra di stato: chi ha cambiato la riga del cursore, quando e perché.",
            "In the status bar: who changed the cursor's line, when and why.",
        ),
    },
    Entry {
        key: super::updates::AUTOMATIC_SETTING,
        page: Page::Updates,
        kind: Kind::Switch,
        default: "true",
        title: ("Aggiornamento automatico", "Automatic Updates"),
        description: (
            "All'avvio Keel controlla se c'è una versione nuova e te la propone. Mentre è aperto non controlla mai.",
            "At start Keel looks for a new version and offers it. It never looks while it is open.",
        ),
    },
    Entry {
        key: "extensions.autoCheckUpdates",
        page: Page::Extensions,
        kind: Kind::Switch,
        default: "true",
        title: ("Controlla gli aggiornamenti", "Check for Updates"),
        description: (
            "Cerca nuove versioni delle estensioni su Open VSX.",
            "Look for new versions of extensions on Open VSX.",
        ),
    },
];

impl Workbench {
    /// Opens a special tab, or shows it if it is open.
    pub(super) fn open_page(
        &mut self,
        kind: PageKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let uri = kind.uri().to_owned();
        if !self.documents.contains_key(&uri) {
            self.documents.insert(
                uri.clone(),
                OpenDocument {
                    uri: uri.clone(),
                    backing: Backing::Page(kind),
                    language_id: "keel-page".to_owned(),
                    version: 1,
                    synced_text: String::new(),
                    modified: false,
                },
            );
        }
        let column = self.active.min(self.panes.len().saturating_sub(1));
        self.show_tab(&uri, column, OpenAs::Normal, true, window, cx);
    }

    /// Opens the notices of the software inside Keel, in a read-only tab.
    pub(super) fn open_licenses(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let uri = crate::licenses::URI.to_owned();
        if !self.documents.contains_key(&uri) {
            self.add_document(
                uri.clone(),
                Backing::Library,
                "plaintext".to_owned(),
                crate::licenses::NOTICES.to_owned(),
            );
        }
        let column = self.active.min(self.panes.len().saturating_sub(1));
        self.show_tab(&uri, column, OpenAs::Normal, true, window, cx);
    }

    /// Opens the user's `settings.json`, creating it empty if needed.
    pub(super) fn open_settings_json(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(data) = self.data_dir.clone() else {
            return;
        };
        let file = crate::paths::user_settings_file(&data);
        if !file.exists() {
            let _ = std::fs::create_dir_all(&data);
            let _ = std::fs::write(&file, "{\n}\n");
        }
        self.open_file(&file, window, cx);
    }

    /// Opens the user's `style.css`, written first with what it does and
    /// examples in comments when there is none.
    pub(super) fn open_my_style(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(data) = self.data_dir.clone() else {
            return;
        };
        let file = crate::paths::user_style_file(&data);
        if !file.exists() {
            let _ = std::fs::create_dir_all(&data);
            if let Err(error) = std::fs::write(&file, crate::user_style::template(self.language)) {
                self.report(format!("{}: {error}", file.display()));
                cx.notify();
                return;
            }
        }
        self.open_file(&file, window, cx);
    }

    /// The style was read again: the theme with it on top, the editors'
    /// size, and what the file has to mend.
    pub(super) fn style_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let choice = crate::theme::ThemeChoice::from_settings(&self.settings);
        crate::theme::apply(&choice, Some(window), cx);
        self.zoom(0., cx);
        let problems = self.log_style_problems(cx);
        let strings = self.strings();
        self.status_message = Some(if problems == 0 {
            strings.style_applied.to_owned()
        } else {
            strings.style_problems(problems)
        });
        cx.notify();
    }

    /// Writes what the style has to mend in the Output, a line each. How
    /// many lines.
    pub(super) fn log_style_problems(&mut self, cx: &mut Context<Self>) -> usize {
        let language = self.language;
        let mut lines: Vec<String> = crate::user_style::problems(cx)
            .iter()
            .map(|problem| crate::user_style::problem_text(problem, language))
            .collect();
        lines.extend(crate::user_style::font_problems(language, cx));
        let count = lines.len();
        for line in lines {
            self.log(line);
        }
        count
    }

    /// Saves a setting in the user's file and applies it to the window.
    pub(super) fn change_setting(
        &mut self,
        key: &str,
        value: Option<Value>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Err(error) = self.settings.update_user(key, value) {
            self.report(format!("{error:#}"));
            cx.notify();
            return;
        }
        self.settings_changed(&[key.to_owned()], window, cx);
    }

    /// Tells everything that reads settings about the keys that changed:
    /// the window, the language servers and the extensions.
    pub(super) fn settings_changed(
        &mut self,
        keys: &[String],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if keys.is_empty() {
            return;
        }
        for key in keys {
            self.apply_setting(key, window, cx);
        }
        if keys.iter().any(|key| key == "files.autoSave") {
            crate::menus::set_auto_save(self.auto_save_is_on(), cx);
        }
        self.language_settings_changed();
        if let Some(extensions) = &self.extensions {
            let merged = self.settings.merged();
            // A key gone is `null`: the extension falls back to its default.
            let values: serde_json::Map<String, Value> = keys
                .iter()
                .map(|key| (key.clone(), merged.get(key).cloned().unwrap_or(Value::Null)))
                .collect();
            let mut workspace = self.settings.layer(settings::Source::VsCodeProject);
            workspace.extend(self.settings.layer(settings::Source::Project));
            let _ = extensions.host.notify(
                "configuration/changed",
                json!({
                    "values": values,
                    "user": self.settings.layer(settings::Source::User),
                    "workspace": workspace,
                }),
            );
        }
        cx.notify();
    }

    /// Reads the settings files again after one was saved in an editor.
    /// A file with a mistake changes nothing and says where it is.
    pub(super) fn reload_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.settings.reload() {
            Ok(keys) => self.settings_changed(&keys, window, cx),
            Err(problems) => {
                for problem in problems {
                    self.report(problem);
                }
                cx.notify();
            }
        }
    }

    /// Opens the Settings tab on the page of an extension's settings.
    pub(super) fn open_extension_settings(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.settings_jump = (self.settings_jump.0 + 1, Some(id.to_owned()));
        if let Some(page) = self.settings_jump_page() {
            self.settings_ui.page = page;
            self.settings_ui
                .scroll
                .set_offset(gpui::point(px(0.), px(0.)));
        }
        self.open_page(PageKind::Settings, window, cx);
        cx.notify();
    }

    /// Applies a setting that changed to what the window keeps from it.
    pub(super) fn apply_setting(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        match key {
            "editor.fontSize" => self.zoom(0., cx),
            "editor.wordWrap" => {
                let wrap = self.settings.string("editor.wordWrap") == Some("on");
                self.set_word_wrap(wrap, window, cx);
            }
            "keel.language" => {
                let language = UiLanguage::from_setting(
                    self.settings.string("keel.language"),
                    UiLanguage::system_locale().as_deref(),
                );
                self.set_language(language, window, cx);
            }
            "workbench.colorTheme"
            | "window.autoDetectColorScheme"
            | "workbench.preferredDarkColorTheme"
            | "workbench.preferredLightColorTheme" => {
                let choice = crate::theme::ThemeChoice::from_settings(&self.settings);
                crate::theme::apply(&choice, Some(window), cx);
            }
            crate::user_style::ENABLED_SETTING => {
                let enabled = self
                    .settings
                    .get(crate::user_style::ENABLED_SETTING)
                    .and_then(Value::as_bool)
                    .unwrap_or(true);
                if crate::user_style::set_enabled(enabled, cx) {
                    let choice = crate::theme::ThemeChoice::from_settings(&self.settings);
                    crate::theme::apply(&choice, Some(window), cx);
                    self.zoom(0., cx);
                }
            }
            "editor.tabSize" | "editor.insertSpaces" => self.apply_tab_size(cx),
            "editor.cursorBlinking" => {
                crate::theme::apply_caret(self.settings.string("editor.cursorBlinking"), cx)
            }
            "editor.cursorSmoothCaretAnimation" => {
                let smooth = self.smooth_caret();
                for pane in &self.panes {
                    pane.editor
                        .update(cx, |editor, _| editor.set_smooth_caret(smooth));
                }
            }
            super::look::STYLE_SETTING
            | super::look::MOTION_SETTING
            | super::look::RADIUS_SETTING
            | super::look::GAP_SETTING => {
                self.look = super::look::Look::from_settings(&self.settings);
                let smooth = self.smooth_caret();
                for pane in &self.panes {
                    pane.editor
                        .update(cx, |editor, _| editor.set_smooth_caret(smooth));
                }
                // The toolbar's height changes with the style: the traffic
                // lights stay in its middle.
                window.set_traffic_light_position(self.look.traffic_lights());
                cx.notify();
            }
            "workbench.iconTheme" => self.reload_icon_theme(),
            // The tree is made again with its new look, open folders kept.
            "explorer.compactFolders"
            | "explorer.fileNesting.enabled"
            | "explorer.fileNesting.patterns"
            | "files.exclude" => {
                let open = self
                    .tree
                    .as_ref()
                    .map(files::FileTree::expanded_folders)
                    .unwrap_or_default();
                self.build_tree();
                if let Some(tree) = &mut self.tree {
                    for folder in open {
                        tree.expand(&folder);
                    }
                }
                self.tree_changed();
                cx.notify();
            }
            _ => {}
        }
    }

    /// Gives every open editor the indentation of its language again.
    fn apply_tab_size(&mut self, cx: &mut Context<Self>) {
        let editors: Vec<(Entity<EditorState>, String)> = self
            .panes
            .iter()
            .map(|pane| (pane.editor.clone(), pane.uri.clone()))
            .chain(
                self.groups
                    .iter()
                    .flat_map(|group| &group.tabs)
                    .filter_map(|tab| {
                        tab.parked
                            .as_ref()
                            .map(|pane| (pane.editor.clone(), pane.uri.clone()))
                    }),
            )
            .collect();
        for (editor, uri) in editors {
            let tab_size = self.indent_of(&uri);
            editor.update(cx, |editor, cx| editor.set_tab_size(tab_size, cx));
        }
    }

    /// The running extensions that declare settings, by name: their id,
    /// their name and their settings.
    pub(super) fn extension_setting_pages(
        &self,
    ) -> Vec<(String, String, Vec<configuration::SettingSection>)> {
        let mut pages: Vec<(String, String, Vec<configuration::SettingSection>)> = self
            .installed
            .iter()
            .filter(|extension| self.extension_enabled(&extension.id()))
            .filter_map(|extension| {
                let sections = configuration::settings(extension);
                (!sections.is_empty()).then(|| {
                    (
                        extension.id(),
                        super::extensions_view::display_name(extension),
                        sections,
                    )
                })
            })
            .collect();
        pages.sort_by_key(|(_, name, _)| name.to_lowercase());
        pages
    }

    /// The page of the extension the Settings tab was last opened for:
    /// after Keel's own pages, in the order of [`Self::extension_setting_pages`].
    pub(super) fn settings_jump_page(&self) -> Option<usize> {
        let id = self.settings_jump.1.as_deref()?;
        let own = super::settings_page::KEEL_PAGES.len();
        self.extension_setting_pages()
            .iter()
            .position(|(page, _, _)| page.eq_ignore_ascii_case(id))
            .map(|index| own + index)
    }

    /// Whether `id` is running and declares settings.
    pub(super) fn extension_has_settings(&self, id: &str) -> bool {
        self.extension_enabled(id)
            && self
                .installed
                .iter()
                .find(|extension| extension.id().eq_ignore_ascii_case(id))
                .is_some_and(|extension| !configuration::settings(extension).is_empty())
    }
}

/// One setting as the page draws it: Keel's own, or one an extension
/// declares in its `package.json`.
pub(super) struct Field {
    pub(super) key: String,
    pub(super) title: String,
    pub(super) description: String,
    pub(super) kind: FieldKind,
    pub(super) default: Value,
}

pub(super) enum FieldKind {
    Switch,
    Number {
        min: f64,
        max: f64,
        step: f64,
    },
    /// The values and what the menu calls them.
    Choice(Vec<(SharedString, SharedString)>),
    Text,
    Json,
}

impl Field {
    pub(super) fn from_entry(entry: &Entry, italian: bool) -> Self {
        let pick = |pair: (&'static str, &'static str)| if italian { pair.0 } else { pair.1 };
        Field {
            key: entry.key.to_owned(),
            title: pick(entry.title).to_owned(),
            description: pick(entry.description).to_owned(),
            kind: match entry.kind {
                Kind::Switch => FieldKind::Switch,
                Kind::Number { min, max } => FieldKind::Number { min, max, step: 1. },
                Kind::Choice(options) => FieldKind::Choice(
                    options
                        .iter()
                        .map(|(value, it, en)| {
                            ((*value).into(), (if italian { *it } else { *en }).into())
                        })
                        .collect(),
                ),
                Kind::Text => FieldKind::Text,
                Kind::Json => FieldKind::Json,
            },
            default: serde_json::from_str(entry.default).unwrap_or(Value::Null),
        }
    }

    /// A setting an extension declares. With a list of choices, the
    /// description of the one chosen now follows the setting's own.
    pub(super) fn from_extension(
        setting: &configuration::Setting,
        current: Option<&Value>,
    ) -> Self {
        let mut description = setting.description.clone();
        let kind = match &setting.kind {
            SettingKind::Boolean => FieldKind::Switch,
            SettingKind::Number {
                integer,
                minimum,
                maximum,
            } => {
                let whole = *integer
                    || setting
                        .default
                        .as_f64()
                        .is_none_or(|value| value.fract() == 0.);
                FieldKind::Number {
                    min: minimum.unwrap_or(-1e9),
                    max: maximum.unwrap_or(1e9),
                    step: if whole { 1. } else { 0.1 },
                }
            }
            SettingKind::Choice(choices) => {
                let chosen = current.unwrap_or(&setting.default).as_str();
                if let Some(choice) = choices
                    .iter()
                    .find(|choice| Some(choice.value.as_str()) == chosen)
                    .filter(|choice| !choice.description.is_empty())
                {
                    if !description.is_empty() {
                        description.push('\n');
                    }
                    description.push_str(&format!("{}: {}", choice.label, choice.description));
                }
                FieldKind::Choice(
                    choices
                        .iter()
                        .map(|choice| (choice.value.clone().into(), choice.label.clone().into()))
                        .collect(),
                )
            }
            SettingKind::Text => FieldKind::Text,
            SettingKind::Other => FieldKind::Json,
        };
        Field {
            key: setting.key.clone(),
            title: setting.title.clone(),
            description,
            kind,
            default: setting.default.clone(),
        }
    }
}

/// What a control calls with a new value.
pub(super) type Write = std::rc::Rc<dyn Fn(Value, &mut App)>;

/// The [`Write`] of a setting. Controls call it while the window is
/// handling the click or the key, and a window can't be entered again
/// from inside itself: the change waits until the window is done.
pub(super) fn writer(
    workbench: &WeakEntity<Workbench>,
    handle: AnyWindowHandle,
    key: SharedString,
) -> Write {
    let workbench = workbench.clone();
    std::rc::Rc::new(move |value: Value, cx: &mut App| {
        let workbench = workbench.clone();
        let key = key.clone();
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                workbench
                    .update(cx, |workbench, cx| {
                        workbench.change_setting(&key, Some(value), window, cx)
                    })
                    .ok();
            });
        });
    })
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, VisualTestContext};

    use super::*;

    fn window(
        cx: &mut TestAppContext,
    ) -> (
        tempfile::TempDir,
        PathBuf,
        Entity<Workbench>,
        &mut VisualTestContext,
    ) {
        cx.update(|cx| {
            gpui_component::init(cx);
            language::register_grammars();
            crate::workbench_window::init(cx);
        });
        let folder = tempfile::tempdir().unwrap();
        let data = std::fs::canonicalize(folder.path()).unwrap();
        let root = data.join("progetto");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("app.ts"), "uno();\n").unwrap();
        let settings_file = crate::paths::user_settings_file(&data);
        std::fs::write(
            &settings_file,
            "{\n    // mio\n    \"keel.language\": \"it\"\n}\n",
        )
        .unwrap();
        let settings = Settings::load(&settings_file, Some(&root));
        let opening = Opening::new(Some(root.clone()), None).with_data_dir(data.clone());
        let (view, cx) =
            cx.add_window_view(|window, cx| Workbench::new(opening, settings, None, window, cx));
        (folder, data, view, cx)
    }

    #[gpui::test]
    fn a_setting_changed_in_the_page_is_saved_and_applied(cx: &mut TestAppContext) {
        let (_folder, data, view, cx) = window(cx);
        cx.simulate_keystrokes("cmd-,");
        let open = view.read_with(cx, |view, _| {
            view.documents.contains_key(PageKind::Settings.uri())
        });
        assert!(open, "Cmd+, opens the Settings tab");
        cx.run_until_parked();
        view.update_in(cx, |view, window, cx| {
            view.change_setting("editor.fontSize", Some(json!(18)), window, cx)
        });
        assert_eq!(view.read_with(cx, |view, _| view.font_size), 18.);
        let text = std::fs::read_to_string(crate::paths::user_settings_file(&data)).unwrap();
        assert_eq!(
            text,
            "{\n    // mio\n    \"keel.language\": \"it\",\n    \"editor.fontSize\": 18\n}\n"
        );
    }

    #[gpui::test]
    fn the_third_party_licences_open_once_in_a_read_only_tab(cx: &mut TestAppContext) {
        let (_folder, _data, view, cx) = window(cx);
        for _ in 0..2 {
            view.update_in(cx, |view, window, cx| view.open_licenses(window, cx));
            cx.run_until_parked();
        }
        view.read_with(cx, |view, cx| {
            let document = &view.documents[crate::licenses::URI];
            assert!(
                matches!(document.backing, Backing::Library),
                "it can only be read"
            );
            assert_eq!(view.display_name(document), "Licenze di terze parti");
            let tabs = view
                .groups
                .iter()
                .flat_map(|group| &group.tabs)
                .filter(|tab| tab.uri == crate::licenses::URI)
                .count();
            assert_eq!(tabs, 1, "opening it again shows the same tab");
            let pane = view.pane_index(crate::licenses::URI).expect("in view");
            let text = view.panes[pane].editor.read(cx).value().to_string();
            assert!(text.starts_with("Third-party software in Keel"));
        });
    }

    #[gpui::test]
    fn a_new_shortcut_works_at_once_and_the_old_one_stops(cx: &mut TestAppContext) {
        let (_folder, data, view, cx) = window(cx);
        let file = view.read_with(cx, |view, _| {
            view.project.root.clone().unwrap().join("app.ts")
        });
        view.update_in(cx, |view, window, cx| view.open_file(&file, window, cx));
        let text = |view: &Entity<Workbench>, cx: &mut VisualTestContext| {
            view.read_with(cx, |view, cx| {
                view.active_editor().unwrap().read(cx).value().to_string()
            })
        };
        view.update_in(cx, |view, window, cx| {
            view.set_keybinding(
                "editor.action.commentLine",
                Some("cmd-alt-/".to_owned()),
                window,
                cx,
            )
        });
        let written = std::fs::read_to_string(crate::paths::user_keybindings_file(&data)).unwrap();
        assert!(
            written.contains("\"cmd+alt+/\"") && written.contains("-editor.action.commentLine")
        );
        view.update_in(cx, |view, window, cx| {
            view.active_editor()
                .unwrap()
                .update(cx, |editor, cx| editor.focus(window, cx))
        });
        cx.simulate_keystrokes("cmd-/");
        assert_eq!(text(&view, cx), "uno();\n", "the old key stopped");
        cx.simulate_keystrokes("cmd-alt-/");
        assert_eq!(text(&view, cx), "// uno();\n");
        // Back to the default.
        view.update_in(cx, |view, window, cx| {
            view.set_keybinding("editor.action.commentLine", None, window, cx)
        });
        cx.simulate_keystrokes("cmd-/");
        assert_eq!(text(&view, cx), "uno();\n");
    }

    /// An extension's settings: on a page of their own, opened from the
    /// extension's menu, and every change reaches the extension, from the
    /// page or from `settings.json` saved by hand.
    #[gpui::test]
    fn extension_settings_are_shown_and_reach_the_extension(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        cx.update(|cx| {
            gpui_component::init(cx);
            language::register_grammars();
            crate::workbench_window::init(cx);
        });
        let folder = tempfile::tempdir().unwrap();
        let data = std::fs::canonicalize(folder.path()).unwrap();
        let root = crate::paths::extensions_dir(&data).join("keel-tests.ghost-1.0.0");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            root.join("package.json"),
            r#"{ "name": "ghost", "displayName": "Ghost", "publisher": "keel-tests",
                 "version": "1.0.0", "main": "./extension.js", "activationEvents": ["*"],
                 "contributes": { "configuration": { "title": "Ghost", "properties": {
                    "ghost.speed": { "type": "string", "default": "human",
                        "enum": ["human", "fast", "turbo"],
                        "enumDescriptions": ["Like a person", "Quick", "Very quick"],
                        "description": "How fast it types." },
                    "ghost.seen": { "type": "string", "default": "" },
                    "ghost.askOnStart": { "type": "boolean", "default": false }
                 } } } }"#,
        )
        .unwrap();
        // It writes down every speed it is told about.
        std::fs::write(
            root.join("extension.js"),
            r#"const vscode = require("vscode");
               const ghost = () => vscode.workspace.getConfiguration("ghost");
               exports.activate = async (context) => {
                 context.subscriptions.push(vscode.workspace.onDidChangeConfiguration((event) => {
                   if (event.affectsConfiguration("ghost.speed")) {
                     ghost().update("seen", ghost().get("speed"), true);
                   }
                 }));
                 await ghost().update("seen", "ready", true);
               };"#,
        )
        .unwrap();
        let project = data.join("progetto");
        std::fs::create_dir_all(&project).unwrap();
        let settings_file = crate::paths::user_settings_file(&data);
        std::fs::write(&settings_file, "{\n    \"keel.language\": \"en\"\n}\n").unwrap();
        let settings = Settings::load(&settings_file, None);
        let mut setup = crate::windows::extension_setup(&data).unwrap();
        setup.marketplace = None;
        let opening = Opening::new(Some(project), None).with_data_dir(data.clone());
        let (view, cx) = cx.add_window_view(|window, cx| {
            Workbench::new(opening, settings, Some(setup), window, cx)
        });
        let seen = |speed: &str| {
            let wanted = format!("\"ghost.seen\": \"{speed}\"");
            let file = settings_file.clone();
            move || std::fs::read_to_string(&file).unwrap().contains(&wanted)
        };
        let wait = |cx: &mut VisualTestContext, done: &dyn Fn() -> bool, what: &str| {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            while !done() {
                assert!(std::time::Instant::now() < deadline, "timed out: {what}");
                cx.run_until_parked();
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        };
        wait(cx, &seen("ready"), "the extension starts");

        // Its page, and the way there from its menu.
        view.read_with(cx, |view, _| {
            let pages = view.extension_setting_pages();
            assert_eq!(pages.len(), 1);
            let (id, name, sections) = &pages[0];
            assert_eq!((id.as_str(), name.as_str()), ("keel-tests.ghost", "Ghost"));
            let titles: Vec<&str> = sections[0]
                .settings
                .iter()
                .map(|setting| setting.title.as_str())
                .collect();
            assert_eq!(titles, ["Ask On Start", "Seen", "Speed"]);
            let speed = Field::from_extension(&sections[0].settings[2], Some(&json!("fast")));
            assert_eq!(speed.description, "How fast it types.\nfast: Quick");
            let menu: Vec<&str> = view
                .extension_menu_items(id)
                .iter()
                .map(|(label, _)| *label)
                .collect();
            assert_eq!(
                menu,
                ["Disable", "Disable (Workspace)", "Settings", "Uninstall"]
            );
        });
        view.update_in(cx, |view, window, cx| {
            view.run_extension_menu(
                &super::super::extensions_view::ExtensionMenu {
                    id: "keel-tests.ghost".to_owned(),
                    command: super::super::extensions_view::ExtensionCommand::Settings,
                },
                window,
                cx,
            )
        });
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        view.read_with(cx, |view, _| {
            assert!(view.documents.contains_key(PageKind::Settings.uri()));
            assert_eq!(
                view.settings_jump_page(),
                Some(8),
                "after Keel's eight pages"
            );
        });

        // From the page: its controls write while the window is handling
        // the click, as here.
        let workbench = view.downgrade();
        cx.update(|window, cx| {
            let write = writer(&workbench, window.window_handle(), "ghost.speed".into());
            write(json!("fast"), cx);
        });
        wait(cx, &seen("fast"), "the change from the page");

        // From settings.json, edited and saved by hand.
        view.update_in(cx, |view, window, cx| view.open_settings_json(window, cx));
        let text = std::fs::read_to_string(&settings_file)
            .unwrap()
            .replace("\"ghost.speed\": \"fast\"", "\"ghost.speed\": \"turbo\"");
        view.update_in(cx, |view, window, cx| {
            let editor = view.active_editor().unwrap();
            editor.update(cx, |editor, cx| editor.set_value(text, window, cx));
            let uri = view.panes[view.active].uri.clone();
            view.sync_document_from(&uri, None, window, cx);
            view.save_file(&uri, None, window, cx);
        });
        wait(cx, &seen("turbo"), "the change saved by hand");
        assert_eq!(
            view.read_with(cx, |view, _| view
                .settings
                .string("ghost.speed")
                .map(str::to_owned)),
            Some("turbo".to_owned())
        );

        // Reset: out of the file, so the extension's default counts again.
        view.update_in(cx, |view, window, cx| {
            view.change_setting("ghost.speed", None, window, cx)
        });
        wait(cx, &seen("human"), "the default after a reset");
    }

    /// `style.css`: the command writes it with its examples and opens it;
    /// saved, it applies at once, with what it has to mend in the Output;
    /// "Use My Style" off brings the theme's colours back.
    #[gpui::test]
    fn my_style_opens_applies_when_saved_and_turns_off(cx: &mut TestAppContext) {
        use gpui_component::ActiveTheme as _;

        let (_folder, data, view, cx) = window(cx);
        let file = crate::paths::user_style_file(&data);
        view.update_in(cx, |view, window, cx| {
            crate::theme::init(cx);
            crate::user_style::init(file.clone(), true, false, cx);
            let choice = crate::theme::ThemeChoice::from_settings(&view.settings);
            crate::theme::apply(&choice, Some(window), cx);
        });
        let accent = view.read_with(cx, |_, cx| cx.theme().primary);

        view.update_in(cx, |view, window, cx| view.open_my_style(window, cx));
        assert!(
            std::fs::read_to_string(&file)
                .unwrap()
                .starts_with("/* Il tuo stile di Keel.")
        );
        let uri = view.read_with(cx, |view, _| view.panes[view.active].uri.clone());
        assert!(uri.ends_with("style.css"), "{uri}");

        // Saved with a colour and a mistake.
        view.update_in(cx, |view, window, cx| {
            let editor = view.active_editor().unwrap();
            editor.update(cx, |editor, cx| {
                editor.set_value(
                    ":root { --accent: #ff0000; }\n.tabz { height: 28px; }\n.editor { font-size: 18px; }\n",
                    window,
                    cx,
                )
            });
            view.sync_document_from(&uri, None, window, cx);
            view.save_file(&uri, None, window, cx);
        });
        cx.run_until_parked();
        let red: gpui::Hsla = gpui::rgb(0xff0000).into();
        view.read_with(cx, |view, cx| {
            assert_eq!(cx.theme().primary, red);
            // The editors' size too, over editor.fontSize.
            assert_eq!(view.font_size, 18.);
            assert!(
                view.output.iter().any(|(_, line)| line
                    == "style.css, riga 2: non c'è un pezzo che si chiama .tabz (forse .tabs?)"),
                "{:?}",
                view.output
            );
            assert_eq!(
                view.status_message.as_deref(),
                Some("style.css: 1 da sistemare, vedi l'Output")
            );
        });

        // "Use My Style" off: the theme's accent again; on: the file's.
        let switch = |on: bool, cx: &mut VisualTestContext| {
            view.update_in(cx, |view, window, cx| {
                view.change_setting(
                    crate::user_style::ENABLED_SETTING,
                    Some(json!(on)),
                    window,
                    cx,
                )
            });
        };
        switch(false, cx);
        view.read_with(cx, |view, cx| {
            assert_eq!(cx.theme().primary, accent);
            assert_eq!(view.font_size, 14.);
        });
        switch(true, cx);
        view.read_with(cx, |view, cx| {
            assert_eq!(cx.theme().primary, red);
            assert_eq!(view.font_size, 18.);
        });
    }
}
