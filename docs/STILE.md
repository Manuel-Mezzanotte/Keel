# Il tuo stile

`style.css` cambia l'aspetto di Keel: colori, caratteri, misure, spazi, angoli, bordi, ombre, pezzi da nascondere, la barra laterale a destra o a sinistra, pannelli sospesi o attaccati al bordo.

- **Dove sta:** nella cartella dei dati di Keel, accanto a `settings.json`. «Preferenze: Apri il mio stile» lo apre, e la prima volta lo scrive con degli esempi nei commenti, che non cambiano niente finché non li togli. Lo stesso pulsante è in Impostazioni › Interfaccia › Il tuo stile.
- **Vince sempre:** viene dopo i valori di Keel e del tema, e un aggiornamento di Keel non lo tocca. Si applica prima che la finestra compaia, quindi non c'è mai un attimo con l'aspetto di base.
- **Si applica appena lo salvi,** in tutte le finestre. Salvato con un'altra app, si applica quando torni su Keel.
- **Un errore indica la sua riga** nell'Output (pannello in basso, canale «Keel»), e il resto del file vale lo stesso. La barra di stato dice quanti sono.
- **Mentre scrivi,** Keel suggerisce i nomi che vanno bene in quel punto: i pezzi dopo il punto, gli stati, le proprietà del pezzo, i valori, i colori dentro `var(`.
- **Per tornare indietro:** «Usa il mio stile» nelle Impostazioni lo spegne senza riavviare; avviando Keel con ⌥ premuto, Keel parte senza, finché non salvi di nuovo il file.

## Un esempio

```css
/* L'accento arancio, e la barra laterale attaccata al bordo, a destra. */
:root {
  --accent: #ff6b35;
}

.sidebar { side: right; floating: off; }
.tab { height: 28px; }
.tab.active { border-bottom: 2px solid var(--accent); }
.breadcrumbs { display: none; }
.statusbar { background: var(--accent); color: #15110d; }
.editor { font-family: "JetBrains Mono", Menlo; font-size: 14px; }
```

## Come si scrive

È CSS, ma solo la parte che serve a Keel: Keel non è un browser.

- **I pezzi** si scrivono come classi: `.tab`, `.statusbar`. Un pezzo dentro un altro si scrive dopo uno spazio: `.sidebar .row`. `>` vale come lo spazio.
- **Gli stati** vanno sull'ultimo pezzo, come classi o come pseudo-classi: `.tab.active`, `.row:hover`, `.composer:focus`. Sono `.active`, `:hover`, `.focused`, `.selected`, `.modified`, `.preview` e `.pinned`; quali valgono per un pezzo lo dice l'elenco qui sotto.
- **Più selettori insieme** si separano con la virgola: `.tab, .breadcrumbs { font-size: 12px; }`.
- **`:root`** è la finestra intera: i colori della tavolozza, il carattere dell'interfaccia e le tue variabili.
- **Chi vince,** come in CSS: una regola con più nomi vince su una con meno (`.tabs .tab` su `.tab`); a pari nomi vince quella più in basso nel file; `!important` vince su tutte.
- **Le variabili:** in `:root` scrivi `--caldo: #ffb38a;`, poi in una regola `color: var(--caldo);`. Con un valore di riserva: `var(--alto, 28px)`.
- **I commenti** si scrivono `/* così */`.

## I colori di tutta la finestra

In `:root`. Cambiano il colore ovunque Keel e i suoi controlli lo usano, anche nella palette dei comandi, nei menu, negli avvisi e nei suggerimenti. Nelle regole si usano con `var()`: `border-color: var(--accent);`.

| Variabile | Cosa colora |
|---|---|
| `--window-background` | lo sfondo della finestra, intorno ai pannelli |
| `--panel-background` | la barra laterale, Claude e il pannello in basso |
| `--editor-background` | l'editor del codice e la zona delle schede |
| `--text` | il testo, anche quello del codice che non ha un colore suo |
| `--muted-text` | il testo che conta meno, come i percorsi e i suggerimenti |
| `--border` | le linee e i bordi |
| `--accent` | i pulsanti principali, i collegamenti, l'anello del controllo attivo |
| `--selected` | la riga scelta di un elenco |
| `--hover` | una riga o un pulsante sotto il puntatore |
| `--text-selection` | il testo selezionato nell'editor |
| `--caret` | il cursore dell'editor |
| `--danger` | gli errori |
| `--warning` | gli avvisi |
| `--success` | ciò che è andato bene |
| `--info` | le informazioni |

Il carattere dell'interfaccia si sceglie in `:root` con `font-family`.

## I pezzi

Le proprietà sono raccolte in gruppi, spiegati dopo la tabella.

| Pezzo | Cos'è | Stati | Proprietà |
|---|---|---|---|
| `:root` | la finestra intera | | `font-family` e i colori della tavolozza |
| `.window` | lo sfondo della finestra, intorno ai pannelli | | `background`, `color` |
| `.titlebar` | la barra in alto, con il nome del progetto | | `color`, `background`, `border-color`, `border-bottom`, `font-family`, `font-size`, `font-weight` |
| `.file-search` | la casella «Cerca file» nella barra in alto | `:hover` | testo e scatola |
| `.sidebar` | il pannello laterale | | pannello di lato |
| `.activity-bar` | la riga delle icone delle viste, in cima alla barra laterale | | barra, `display: none` |
| `.view-header` | la riga del titolo di una vista | | intestazione |
| `.heading` | il titoletto di una sezione, come «CHAT RECENTI» | | titoletto |
| `.explorer` | la vista dei file | | pannello |
| `.search` | la vista della ricerca | | pannello |
| `.git` | la vista di Git | | pannello |
| `.debug` | la vista del debug | | pannello |
| `.extensions` | la vista delle estensioni | | pannello |
| `.row` | una riga dell'albero dei file | `.selected`, `.focused`, `:hover` | testo e scatola |
| `.tabs` | la barra delle schede di un gruppo | `.focused` | barra, `display: none` |
| `.tab` | una scheda | `.active`, `.focused`, `.modified`, `.preview`, `.pinned`, `:hover` | testo e scatola |
| `.breadcrumbs` | il percorso del file sotto le schede | | percorso, `display: none` |
| `.editor` | l'editor del codice | | `font-family`, `font-size` |
| `.gutter` | i numeri di riga; con `.active`, quello della riga del cursore | `.active` | `color`, `background` |
| `.minimap` | la minimappa | | `display: none` |
| `.bottom-panel` | il pannello in basso | | pannello |
| `.terminal` | il terminale | | `font-family`, `font-size` |
| `.statusbar` | la barra di stato | | testo e scatola, `display: none` |
| `.claude` | il pannello di Claude | | pannello di lato |
| `.message` | un tuo messaggio a Claude | | testo e scatola |
| `.answer` | una risposta di Claude | | testo e scatola |
| `.thinking` | il ragionamento di Claude, quando è aperto | | testo e scatola |
| `.tool` | la riga di uno strumento che Claude usa; `.active` quando è aperta | `.active`, `:hover` | testo e scatola |
| `.composer` | il campo dove scrivi a Claude; `.focused` mentre ci scrivi | `.focused` | testo e scatola |

Il carattere di `.editor` è anche quello del codice altrove, come nelle differenze. La dimensione di `.editor` vince su `editor.fontSize`, e i tasti dello zoom partono da lei. Quelli di `.terminal` valgono per i terminali aperti dopo.

**I gruppi di proprietà:**

- **testo e scatola:** `color`, `background`, `border-color`, `border`, `border-top`, `border-right`, `border-bottom`, `border-left`, `border-width`, `border-radius`, `box-shadow`, `opacity`, `height`, `min-height`, `max-height`, `width`, `min-width`, `max-width`, `padding`, `padding-top`, `padding-right`, `padding-bottom`, `padding-left`, `gap`, `font-family`, `font-size`, `font-weight`, `font-style`, `line-height`;
- **pannello:** come testo e scatola, ma senza le altezze, le larghezze e `font-style`: la larghezza e l'altezza di un pannello sono quelle che trascini;
- **pannello di lato:** pannello, più `floating` e `side`;
- **barra:** `color`, `background`, i bordi, `border-radius`, `box-shadow`, `opacity`, `height`, i `padding`;
- **intestazione:** `color`, `background`, i bordi, `border-radius`, `opacity`, `height`, i `padding`, `font-family`, `font-size`, `font-weight`, `font-style`, `text-transform`;
- **titoletto:** `color`, `background`, i `padding`, `font-family`, `font-size`, `font-weight`, `font-style`, `line-height`, `opacity`, `text-transform`;
- **percorso:** come testo e scatola, ma senza `border-radius`, `box-shadow`, le larghezze, `min-height`, `max-height` e `line-height`.

Una proprietà che un pezzo non usa non fa niente, e l'Output lo dice.

## I valori

| Proprietà | Valori |
|---|---|
| `color`, `background`, `border-color` | un colore: `#5b8cff`, `#5b8cff80`, `rgb(91 140 255)`, `rgba(0, 0, 0, 0.5)`, `hsl(220 100% 68%)`, `hwb(…)`, un nome come `white`, `transparent`, o `var(--accent)`. `background: none` toglie lo sfondo. |
| `border`, `border-top`, `border-right`, `border-bottom`, `border-left` | una larghezza, `solid` o `none`, e un colore, in qualunque ordine: `2px solid var(--accent)`. `border: none` toglie il bordo. Un pezzo ha un solo colore di bordo per tutti i lati. |
| `border-width` | da una a quattro misure, come per `padding` |
| `border-radius` | una misura, per i quattro angoli |
| `box-shadow` | `none`, oppure spostamento orizzontale, verticale, sfocatura, allargamento e colore: `0 8px 24px rgba(0, 0, 0, 0.4)`. Più ombre si separano con la virgola. |
| `opacity` | da `0` a `1`, o una percentuale |
| `height`, `min-height`, `max-height`, `width`, `min-width`, `max-width`, `gap`, `font-size` | una misura |
| `padding` | da una a quattro misure, nell'ordine di CSS: sopra, destra, sotto, sinistra |
| `padding-top`, `padding-right`, `padding-bottom`, `padding-left` | una misura |
| `font-family` | nomi di caratteri separati dalla virgola: `"JetBrains Mono", Menlo`. Keel usa il primo che il Mac ha; `system-ui` è il carattere del Mac, `monospace` quello del codice di prima. |
| `font-weight` | `normal`, `bold`, o da `100` a `900` |
| `font-style` | `normal` o `italic` |
| `line-height` | un numero, come `1.5`, o una misura |
| `text-transform` | `none`, `uppercase` o `lowercase` |
| `display` | `none`, per nascondere il pezzo |
| `floating` | `on` o `off` |
| `side` | `left` o `right` |

Le misure sono in `px` (`pt` vale uguale); lo `0` si può scrivere senza unità.

## Le proprietà di Keel

- **`display: none`** nasconde un pezzo di cui si può fare a meno: `.statusbar`, `.activity-bar`, `.tabs`, `.breadcrumbs`, `.minimap`. L'editor non si nasconde mai, così il file si può sempre sistemare da Keel.
- **`floating: off`,** su `.sidebar` o `.claude`, nello stile «Pannelli sospesi»: il pannello si attacca al bordo della finestra, senza spazio intorno, angoli e ombra, con una linea verso l'editor.
- **`side`:** `.sidebar { side: right; }` mette la barra laterale a destra e Claude a sinistra (lo stesso fa `.claude { side: left; }`). Le maniglie per allargarli vanno con loro.
- **`text-transform`,** su `.view-header` e `.heading`, cambia le maiuscole dei titoli: con `none` restano come sono scritti.

## Cosa resta fuori

- Quello che disegna macOS: la barra dei menu, i pallini della finestra, le finestre di sistema.
- I comportamenti: nel file non c'è codice che esegue azioni.
- La palette dei comandi, i menu, gli avvisi, i suggerimenti e le Impostazioni non hanno ancora un nome loro: seguono i colori della tavolozza.
- L'altezza della barra in alto e lo spazio alla sua sinistra, che sono quelli dei pallini della finestra; la larghezza e l'altezza dei pannelli, che trascini.

## I nomi restano

I nomi di questa pagina sono una promessa. Se una versione di Keel rinomina un pezzo, il nome vecchio continua a valere. Se lo toglie, l'Output dice da quale versione non c'è più, invece di ignorare la regola in silenzio. Un pezzo nuovo ha l'aspetto di base finché il file non lo cambia.

## Se qualcosa va storto

Ogni problema ha una riga nell'Output, per esempio:

```text
style.css, riga 12: non c'è un pezzo che si chiama .tabz (forse .tabs?)
style.css, riga 14: font-size vuole una misura in px, come 28px
style.css, riga 20: .tab non usa floating
style.css: nessun carattere di .editor è su questo Mac («Fira Code»); resta quello di prima
```

Se il file ha reso Keel scomodo da usare, spegni «Usa il mio stile» nelle Impostazioni, oppure avvia Keel con ⌥ premuto: parte senza lo stile, e torna appena salvi il file.
