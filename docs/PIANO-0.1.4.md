# Keel 0.1.4 — proposta

*Scritto il 29 novembre 2026, sulla 0.1.3. Stato: **accettata il 29 novembre**, con le scelte di serie e in più lo stile personale (punto 10, in CSS); i punti 6 e 8 passano alla 0.1.5, tranne i worktree della vista Git. Il lavoro parte col via dell'autore. Le voci sono anche in `CHANGELOG.md` e `docs/CHANGELOG.it.md`, segnate «da fare».*

Da dove viene:
- **le ultime versioni dei concorrenti**, lette sulle loro pagine ufficiali il 29 novembre:
  - VS Code 1.147, 1.148 e 1.149 Insiders (18–26 novembre);
  - Zed dalla 1.27 alla 1.30.2 stabile e la 1.31 di prova (4–25 novembre);
  - Cursor dalla 3.5 al 6 novembre;
  - IntelliJ IDEA 2026.3 con JetBrains Air (5 novembre);
  - Xcode 27 (giugno);
  - Warp;
- **Claude Code:**
  - il suo changelog fino alla 2.1.332 (25 novembre);
  - la pagina dell'estensione per VS Code, voce per voce;
  - l'app desktop (scheda Code), che oggi è il punto di riferimento per lavorare con Claude;
- **le librerie su cui Keel è costruito**, che hanno fatto passi avanti:
  - l'adattatore di Claude (`claude-agent-acp`) è arrivato alla 0.113, Keel usa la 0.107.3;
  - gpui-component, ora «GPUI Kit», è alla 0.11, Keel usa la 0.9.1;
  - GPUI stesso (`gpui-pre` 0.3.14) porta il collegamento con VoiceOver (AccessKit);
- **cosa chiedono gli sviluppatori:**
  - la richiesta più votata di sempre su VS Code (pannelli e terminale in finestre loro);
  - le app nate quest'anno solo per rivedere il codice scritto dagli agenti (McDiff, AgentDiff, Diffsmith);
  - le discussioni su Hacker News;
- **Keel stesso:** i difetti trovati misurando la 0.1.3, le idee ancora aperte di `IDEE.md` e le prove a mano della 0.1.3, quando l'autore le avrà fatte.

I pesi sono quelli di `IDEE.md`: *piccolo* (un giorno o meno), *medio* (qualche giorno), *grande* (una o due settimane).

---

## In breve

Quest'anno tutti gli editor hanno lavorato sulla stessa cosa: **più agenti che lavorano insieme, ognuno nel suo worktree, e un modo serio di rivedere quello che hanno fatto.** Keel ha già il pannello di Claude, le modifiche file per file e da ieri i commenti sulle righe; gli manca il passo dopo. La 0.1.4 lo propone, insieme a un aggiornamento delle fondamenta (motore grafico e adattatore), alla pagina web che parla con Claude e, chiesto dall'autore il 29 novembre, a un file di stile suo che cambia tutta l'interfaccia e vince sempre.

| # | Cosa | Peso | Da dove |
|---|---|---|---|
| 1 | Più chat di Claude insieme, ognuna anche nel suo worktree | grande | app desktop di Claude Code, Cursor 3, VS Code (Inbox), JetBrains Air, Zed 1.31 |
| 2 | Rivedere meglio le modifiche di Claude | medio | estensione di Claude Code, McDiff, Warp, app desktop |
| 3 | L'adattatore nuovo e quello che porta | medio | `claude-agent-acp` 0.108–0.113, Claude Code 2.1.33x |
| 4 | Le piccole cose del pannello | piccolo ciascuna | estensione di Claude Code, Cursor, app desktop |
| 5 | Claude e la pagina del progetto | medio | Cursor (Design Mode), app desktop di Claude Code, VS Code 1.147 |
| 6 | Git e GitHub: worktree, conflitti con Claude, le azioni di GitHub — **alla 0.1.5**, tranne i worktree | medio | IntelliJ 2026.3, Claude Code 2.1.331, app desktop |
| 7 | Il motore aggiornato: GPUI Kit 0.11 e `gpui-pre` 0.3.14 | medio | GPUI Kit, GPUI |
| 8 | Diagrammi Mermaid e formule nell'anteprima Markdown — **alla 0.1.5** | medio | Markdown Preview Enhanced (lo usa l'autore in Cursor), VS Code |
| 9 | Difetti, misure, documenti e sito | piccolo ciascuna | la 0.1.3, `IDEE.md` |
| 10 | Lo stile personale: un `style.css` che cambia tutta l'interfaccia e vince sempre | grande | richiesta dell'autore, `userChrome.css` di Firefox, le mod di Zen |

I punti 1 e 10 sono i più grandi. Per tenere la 0.1.4 in tempi ragionevoli, i punti 6 e 8 passano alla 0.1.5 (deciso il 29 novembre); dal punto 6 restano nella 0.1.4 solo i worktree della vista Git, che servono al punto 1.

---

## 1. Più chat di Claude insieme, ognuna anche nel suo worktree

**Oggi.** Il pannello di Claude tiene una chat alla volta. Aprire un'altra chat mentre Claude lavora lo ferma (`load_agent_conversation`). Per far fare a Claude due cose insieme bisogna aprire una seconda finestra di Keel, e le due chat lavorano nella stessa cartella, rischiando di cambiare gli stessi file.

**Cosa fanno gli altri:**
- l'app desktop di Claude Code ha una barra delle sessioni, con un worktree per sessione a richiesta, in `.claude/worktrees/`;
- Cursor ha la finestra degli agenti;
- VS Code ha la «Inbox» con lo stato di ogni sessione e un segno per quelle che aspettano te;
- JetBrains Air apre ogni sessione in un worktree temporaneo;
- Zed mostra i worktree nella barra degli agenti (1.31, in prova).

**Domani.**
- **Più chat che lavorano insieme** nella stessa finestra. In cima al pannello, una fila con le chat aperte, ognuna con il suo stato:
  - *lavora*: un cerchio che gira;
  - *aspetta te*: arancione, per un permesso, una domanda o il piano da approvare;
  - *finita, da leggere*: un punto blu;
  - *ferma*.

  Si passa da una all'altra senza fermare niente.
- **Ogni chat ha tutto il suo:** messaggi, permessi in attesa, messaggi in coda, punti a cui riportare il codice, modifiche da rivedere.
- **Gli avvisi dicono quale chat:** «Claude ha finito in “Correggi il login”», con Mostra; sul Dock il numero delle chat che aspettano te.
- **Un worktree, se lo vuoi.** Sotto il campo di una chat nuova c'è l'interruttore «In un worktree», spento di serie come nell'app desktop. Acceso:
  - Keel crea il worktree in `.claude/worktrees/<nome>`, la stessa cartella di Claude Code e della sua app, così si vedono da tutte e due le parti;
  - il ramo è `<prefisso>/<nome>`, con il prefisso nelle Impostazioni;
  - Keel copia i file elencati in `.worktreeinclude`, come `.env`;
  - Claude lavora lì.
- **La fascia del worktree** sopra la chat dice «Lavora nel worktree “nome” · ramo …» e offre:
  - *Differenze*: cosa è cambiato rispetto al ramo di partenza, nella pagina «Cosa cambia rispetto a main» della 0.1.3;
  - *Crea la pull request*, con il flusso di `gh` che Keel ha già;
  - *Porta qui le modifiche*: il merge nel ramo di questa finestra, chiedendo prima;
  - *Apri*: il worktree come progetto, in una finestra sua;
  - *Chiudi il worktree*: lo toglie, e chiede prima se ci sono modifiche non salvate in un commit.

**Come.**
- L'adattatore tiene già più sessioni sulla stessa connessione: ogni messaggio porta il suo `sessionId`.
- Il lavoro vero è in Keel. Lo stato della chat (in `AgentPanel` sono 53 campi) diventa uno stato per ogni chat. Il pannello disegna quella scelta; le altre continuano a ricevere i messaggi.
- I worktree passano dal crate `git`, che li conosce già ma non li crea.

**Prove:**
- l'agente finto dei test lavora in due chat insieme;
- un permesso in una chat che non si vede la segna «aspetta te»;
- in un repository di prova si crea un worktree, si copia `.env`, Claude scrive lì, il merge riporta la modifica e la chiusura toglie il worktree;
- le foto di `scripts/snapshots.sh` con tre chat in stati diversi.

## 2. Rivedere meglio le modifiche di Claude

**Oggi.** Le modifiche di Claude si accettano o si rifiutano un file alla volta. Da ieri si commentano le righe e i blocchi.

**Domani.**
- **Accetta e rifiuta per blocco**, nella scheda della modifica, accanto al 💬. L'estensione per VS Code lo ha dalla 2.1.275 («Accept this change», «Reject this change»). Rifiutare un blocco rimette solo quelle righe.
- **«Visto», come su GitHub:** un segno su ogni file dell'elenco delle modifiche. Torna «da vedere» se Claude cambia di nuovo quel file, come in McDiff.
- **Le modifiche di ogni turno** in una riga sotto la risposta di Claude: i file toccati in quel turno con le righe +/−, e un clic apre le differenze. Lo fanno l'app desktop e l'estensione; Keel tiene già le copie di ogni turno.
- **Nascondere gli spazi** nelle differenze, con un interruttore nella scheda.
- **«Fai rivedere a Claude»:**
  - Claude rilegge le sue modifiche, o tutto il ramo, come il suo `/code-review`;
  - ogni problema trovato compare come nota sotto la sua riga, nella stessa forma dei commenti, con il suo peso (importante, già c'era, dettaglio);
  - «Correggi questo» e «Correggi tutto» mandano i problemi a Claude.

  È quello che fanno la revisione di JetBrains Air e la scheda `/code-review` dell'app desktop. 🔸 Se Claude non scrive i problemi in una forma che Keel sa leggere, questa voce si riduce a far partire la revisione e a leggerne il testo.

## 3. L'adattatore nuovo e quello che porta

**Oggi.** Keel usa `@agentclientprotocol/claude-agent-acp` 0.107.3, del 16 novembre. Dal 17 al 26 novembre ne sono uscite nove versioni.

**Domani**, con la versione più nuova all'inizio della sottofase:
- **l'uscita dei comandi mentre gira:** la riga di un comando lungo si riempie man mano (0.108);
- **il prossimo messaggio suggerito:** in grigio nel campo, Tab o → lo accetta. È nell'estensione per VS Code e nell'app desktop (0.109);
- **i livelli di ragionamento di ogni modello**, letti dall'adattatore invece che scritti in Keel (0.110);
- **modificare un messaggio già mandato:** la matita sul tuo fumetto lo riapre nel campo e la chat torna a quel punto (0.112);
- **i subagenti che lavorano** si rivedono dopo aver riaperto la chat (0.109.1);
- **il comando `/plugin`** nel menu `/` (0.113).

**Da controllare passando alla versione nuova:**
- l'ordine delle opzioni è cambiato (Keel non deve contare sulla posizione);
- gli errori arrivano come testo semplice;
- un abbonamento non valido ora risulta «non collegato»;
- l'adattatore può far partire Remote Control da solo, se Claude Code lo chiede;
- i server MCP rifiutati da Claude Code non bloccano più la chat: Keel deve dire quali sono attivi.

**Il collegamento IDE.** Claude Code 2.1.327 ha tolto alcuni strumenti del collegamento con l'editor (`openFile`, `getOpenEditors`…). Va provato che `claude` nel terminale di Keel veda ancora selezione, diagnostica e differenze.

**Il protocollo nuovo (ACP v2)** è ancora in prova: si guarda, non si adotta. L'adattatore lo parla già, ma accanto al primo, quindi Keel non deve cambiare adesso.

## 4. Le piccole cose del pannello

| Cosa | Chi ce l'ha | Oggi |
|---|---|---|
| **Cercare nelle chat**, nel testo e non solo nei titoli | Cursor 3.11 (⌘K), `IDEE.md` | si cercano solo i titoli |
| **Una domanda a lato** (⌘; o `/btw`): legge la chat ma la risposta non ci entra | app desktop, estensione, Cursor | manca |
| **Cosa gira in sottofondo:** subagenti, comandi lunghi e attività programmate in un elenco, con lo stop | estensione (`/tasks`, mappa degli agenti), app desktop | si vedono solo nelle righe degli strumenti |
| **Personalizza:** i server MCP con il loro stato e «Riconnetti», le regole dei permessi (consenti, chiedi, nega), `CLAUDE.md`, gli hook | menu Customize dell'estensione | si fa a mano nei file |
| **«Aggiungi a Claude» dalla vista Git**, col tasto destro su un file cambiato | Claude Code 2.1.331 | c'è solo nell'albero dei file |
| **Una chat in una scheda dell'editor**, da affiancare al codice | Xcode 27, estensione («Open in New Tab») | solo nel pannello di destra |

## 5. Claude e la pagina del progetto

**Oggi.** La pagina del progetto si apre in una scheda di Keel (0.1.3), e «Mostra a Claude» manda un'immagine di tutta la pagina.

**Domani.**
- **«Scegli un elemento»** (⌘⇧S, come nell'app desktop):
  - si clicca un pezzo della pagina, e nel messaggio a Claude entra quel pezzo: il suo selettore, il suo HTML, il CSS che ha davvero e un'immagine solo di lui;
  - con Maiusc si scelgono più elementi.

  È il Design Mode di Cursor (dalla 3.0, multiselezione dalla 3.7).
- **La console della pagina** in fondo alla scheda: `console.log`, avvisi ed errori JavaScript, con «Mostra a Claude» sull'errore.
- **I server di sviluppo da `.claude/launch.json`**, lo stesso file che usa l'app desktop di Claude Code (questo progetto ne ha già uno):
  - un menu «Server» nella barra della pagina li avvia e li ferma;
  - la pagina si apre da sola quando la porta risponde.
- **Come:** tutto passa da WebKit, che Keel usa già (`crates/web`). La scelta dell'elemento e la console sono un piccolo script messo nella pagina, che parla con Keel attraverso i messaggi di WebKit. Non serve nessuna estensione.
- 🔸 **Claude che usa la pagina da solo** (la apre, clicca, legge la console, fa le foto) attraverso gli strumenti del collegamento IDE di Keel. È quello che fanno «Browser Use» di VS Code e gli strumenti del browser dell'app desktop. È grande: la proposta è la 0.1.5.

## 6. Git e GitHub

*Passa alla 0.1.5 (29 novembre), tranne i worktree della vista Git, che restano nella 0.1.4 con il punto 1.*

- **I worktree nella vista Git:** una sezione con l'elenco, e crea, apri, togli. Copia la configurazione locale del progetto nel worktree nuovo, come IntelliJ 2026.3. Serve anche al punto 1.
- **«Risolvi con Claude»** nella scheda dei conflitti: Claude riceve i file in conflitto e li risolve, e tu rivedi il risultato prima di salvare. L'estensione lo ha dalla 2.1.331, JetBrains Air ha un flusso uguale. 🔸 L'editor dei conflitti a tre colonne (`IDEE.md`, punto 8) resta per dopo.
- **Le azioni di GitHub:**
  - lo stato dei controlli del ramo nella barra di stato (✓, ✗, in corso);
  - un avviso quando finisce l'azione partita dopo un push: per l'autore sono i deploy sul mini PC;
  - il registro del passo fallito, e «Chiedi a Claude di sistemare», come Auto-fix nell'app desktop.

  Passa da `gh`, che Keel usa già per le pull request.

## 7. Il motore aggiornato: GPUI Kit 0.11 e `gpui-pre` 0.3.14

**Oggi.** Keel usa gpui-component 0.9.1 su `gpui-pre` 0.3.12, con una copia modificata dell'editor (`vendor/gpui-base`, modifiche elencate in `vendor/gpui-base/KEEL.md`).

**Cosa porta la 0.11** (16 e 23 novembre):
- **l'editor:**
  - le pieghe da codice (`fold_all`, `fold_at_level`), quindi i comandi «Piega al livello 1, 2, 3…» di VS Code e «piega al rientro» di Zed;
  - lo stile del margine dei numeri;
  - l'a capo automatico più veloce nei file grandi;
  - correzioni dell'inserimento con le tastiere asiatiche (IME) e di ⌥⌫;
- **le differenze:** le parole trovate evidenziate, e la testata che resta in vista scorrendo di lato;
- **gli avvisi sopra le finestre di dialogo;**
- **«Riduci movimento» di macOS** come preferenza esplicita;
- **l'accessibilità:**
  - campi di testo, etichette e testo Markdown leggibili dagli strumenti per chi non vede;
  - il collegamento AccessKit di GPUI (`gpui-pre` 0.3.14 dipende da `accesskit`).

  È il primo passo verso VoiceOver, che oggi Keel non ha.
- **l'energia:** va misurato se la 0.3.14 cambia il consumo da fermo; le note di GPUI non lo dicono.

**Quanto costa:**
- qualche cambio di API: `TextareaExtras`, `text_origin_offset`, `impl IntoElement` da togliere, `Path` non più generico, `WindowBounds::centered`;
- soprattutto, rifare le modifiche di `vendor/gpui-base` sulla versione nuova.

L'ordine sicuro è in due passi: prima la 0.10 (stesso `gpui-pre`), poi la 0.11 con `gpui-pre` 0.3.14. Ogni passo si chiude con tutti i test, le foto e la memoria rimisurata: Keel non deve pesare di più.

## 8. Diagrammi Mermaid e formule nell'anteprima Markdown

*Passa alla 0.1.5 (29 novembre). La strada scelta per quando arriverà è la proposta qui sotto.*

**Oggi.** L'anteprima Markdown di Keel è disegnata da Keel e non sa disegnare i diagrammi ` ```mermaid ` né le formule `$…$`. In Cursor l'autore usa Markdown Preview Enhanced proprio per questo.

**Domani:** i diagrammi e le formule compaiono nell'anteprima, con lo zoom sul diagramma. Lo fanno VS Code dalla 1.146 e Zed dalla 1.16.

**Come, la proposta:**
- l'anteprima resta quella di Keel, veloce e senza processi in più;
- solo i diagrammi e le formule passano da WebKit, in una pagina nascosta. Mermaid (con le etichette in SVG semplice) e MathJax restituiscono immagini SVG, che Keel mostra come immagini;
- WebKit parte solo se il documento ha un diagramma o una formula;
- le due librerie (MIT e Apache) stanno dentro Keel, senza rete, e vanno negli avvisi delle licenze.

🔸 L'alternativa è disegnare tutta l'anteprima con WebKit, come fa VS Code. È più simile a Markdown Preview Enhanced, ma tiene acceso WebKit e rifà lo scorrimento sincronizzato.

## 9. Difetti, misure, documenti e sito

- **Difetti trovati misurando la 0.1.3 (27 novembre):**
  - in uno dei sette avvii misurati Keel ha fatto partire da solo l'adattatore di Claude, 33 secondi dopo l'avvio (896 MB in tutto invece di 175). Va capito cosa lo avvia: deve partire solo quando si usa Claude;
  - quel Keel non si è chiuso con il segnale di chiusura (SIGTERM) mentre l'adattatore era acceso;
  - con il pannello di Claude stretto, «Accetta tutte» esce dal riquadro delle modifiche, e nella scheda di una modifica la barra va oltre il bordo.
- **Le prove a mano della 0.1.3:** i difetti che troverà l'autore entrano qui, per primi.
- **Le cose mai provate davvero:** il debug di Node e TypeScript (vuole `js-debug`, 1,2 MB da GitHub, solo col sì dell'autore) e le azioni di GitHub che scrivono.
- **Le misure di `IDEE.md`:**
  - l'avvio con 20 schede e due progetti;
  - un file da 50 MB e un progetto da 100.000 file;
  - la CPU mentre Claude risponde o aspetta, che Zed ha abbassato nella 1.31.
- **I documenti e il sito**, come per la 0.1.3: `CHANGELOG.md`, `docs/CHANGELOG.it.md`, i README, `HANDOFF.md`, la pagina delle novità, il confronto rimisurato se cambia il motore.

---

## 10. Lo stile personale

**La richiesta dell'autore (29 novembre).** Un file suo che cambia a piacere tutta l'interfaccia di Keel, e che vince sempre: anche quando una versione nuova di Keel cambia i pezzi che il file tocca, resta l'aspetto scelto dall'utente. Il progetto era già in `HANDOFF.md`; qui diventa un punto della 0.1.4.

**Il file:** `style.css`, nella cartella dei dati di Keel accanto a `settings.json`, aperto con il comando «Apri il mio stile».

**Perché CSS e non JSON** (scelto il 29 novembre):
- ha gli stati (`.tab.active`, `:hover`), che in JSON diventerebbero una chiave in più ciascuno;
- è corto, si commenta, e lo conosce chi lavora sul web: le mod di Zen, il browser dell'autore, sono CSS;
- il JSON resta per i soli colori, come `workbench.colorCustomizations` di VS Code, che Keel legge già. Il CSS vince anche su quello.

**Un CSS scelto, non quello di un browser.** Keel non è un browser: legge un insieme di regole documentato, e lo suggerisce mentre si scrive.
- *Selettori:* i nomi dei pezzi di Keel (`.sidebar`, `.tab`, `.statusbar`, `.claude .message`…), con gli stati (`.active`, `:hover`, `.focused`) e i discendenti.
- *Proprietà:* colori, caratteri, dimensioni, spazi, angoli, bordi, ombre, trasparenze, `display: none` per i pezzi non essenziali, più qualcuna di Keel, come `floating` e la posizione della barra laterale.
- *Un esempio:*

  ```css
  .sidebar { floating: off; border-radius: 0; box-shadow: none; }
  .tab { height: 28px; }
  .tab.active { border-bottom: 2px solid #5b8cff; }
  .breadcrumbs { display: none; }
  ```

**Il file vince sempre:**
- l'ordine è: valori di Keel, poi tema, poi `style.css`. Si applica prima che la finestra compaia, quindi non c'è mai un attimo con l'aspetto di base;
- gli aggiornamenti non lo toccano: sta nella cartella dei dati, non dentro `Keel.app`;
- i nomi dei pezzi sono stabili. Se una versione rinomina un pezzo, il nome vecchio continua a valere; se lo toglie, l'Output lo dice invece di ignorare la regola in silenzio. È l'unico limite: una regola non può valere su un pezzo che non esiste più;
- un pezzo nuovo ha l'aspetto di base finché il file non lo cambia.

**Per non chiudersi fuori:**
- si applica appena si salva il file, come `settings.json`;
- un errore indica la riga, e il resto del file continua a valere;
- l'interruttore «Usa il mio stile» nelle Impostazioni lo spegne senza riavviare;
- avviando con ⌥ premuto Keel parte senza lo stile;
- editor, Impostazioni e palette non si possono nascondere.

**Cosa resta fuori:**
- quello che disegna macOS: barra dei menu, pallini della finestra, finestre di sistema;
- i comportamenti: nel file non c'è codice che esegue azioni;
- l'interno di alcuni controlli di gpui-component, dove si arriva solo a colori, misure e angoli.

**Il lavoro vero:** circa 176 misure oggi sono scritte direttamente nel codice. Ogni pezzo diventa qualcosa con un nome, che prende le sue misure e i suoi colori da una tabella; il file cambia la tabella. Il CSS si legge con `cssparser`, la libreria di Firefox.

**Tre fasi:**
1. **il file:** lettura, precedenza, ricarica al salvataggio, errori con la riga, interruttore, avvio con ⌥; colori e caratteri;
2. **le parti principali:** barra laterale, schede, barra di stato, pannello in basso, barra del titolo, editor, pannello di Claude;
3. **il resto:** posizioni, pezzi da nascondere, una pagina in `docs` con tutti i nomi, i suggerimenti dei nomi mentre si scrive il file.

**Prove:**
- test con file di stile veri: giusti, con errori, con nomi vecchi e con nomi che non esistono;
- le foto di `scripts/snapshots.sh` con uno stile di prova molto diverso da quello di serie;
- la memoria e la CPU da fermo, che non devono salire.

---

## L'ordine

Una sottofase alla volta, ognuna chiusa da test automatici, foto di `scripts/snapshots.sh`, le prove a mano per l'autore e un commit su `develop`. A ogni sottofase finita, le sue voci passano da «da fare» a «fatto» nei due changelog.

1. **Le fondamenta:** i difetti della 0.1.3 (9), il motore aggiornato (7), l'adattatore nuovo (3). Vengono prima perché tutto il resto ci sta sopra.
2. **Lo stile personale** (10), nelle sue tre fasi. Subito dopo il motore, perché tocca gli stessi pezzi; e così quello che arriva dopo, le chat insieme e la revisione, nasce già con i suoi nomi.
3. **Più chat insieme e i worktree** (1, e i worktree della vista Git del punto 6).
4. **Rivedere e le piccole cose** (2, 4).
5. **La pagina del progetto** (5).
6. **L'uscita:** misure, documenti, sito, `CHANGELOG.md` e `docs/CHANGELOG.it.md` con la data, poi il rilascio con `scripts/release.sh` (VPN accesa, il codice di verifica lo scrive l'autore), il push di `develop` e del tag quando lo chiede l'autore, e la pagina delle novità del sito.

## Decisioni

Prese il 29 novembre, con il sì dell'autore alle scelte proposte:
- **lo stile personale entra nella 0.1.4,** in CSS, con tutte e tre le fasi;
- **i punti 6 e 8 passano alla 0.1.5,** tranne i worktree della vista Git;
- **i worktree** sono spenti di serie per le chat nuove, con l'interruttore sotto il campo, nella cartella `.claude/worktrees` condivisa con Claude Code;
- **Claude che usa la pagina da solo:** nella 0.1.5;
- **l'editor dei conflitti a tre colonne:** dopo;
- **Mermaid e formule,** quando arriveranno: l'anteprima resta di Keel, e solo i diagrammi e le formule passano da WebKit.

## Nella 0.1.5

- **dal punto 6:** «Risolvi con Claude» nella scheda dei conflitti, e le azioni di GitHub (lo stato dei controlli, l'avviso a fine deploy, «Chiedi a Claude di sistemare»);
- **il punto 8:** i diagrammi Mermaid e le formule nell'anteprima Markdown;
- **Claude che usa la pagina da solo** (punto 5).

## Dopo

Restano in `IDEE.md`, e alcuni sono diventati più facili:
- **i pannelli web delle estensioni** (webview): con WebKit dentro Keel dalla 0.1.3 si possono fare, e farebbero funzionare molte estensioni che oggi si fermano. È grande;
- **pannelli e terminale in finestre loro:** la richiesta più votata di sempre su VS Code;
- **VoiceOver**, dopo il motore nuovo (7);
- **l'editor dei conflitti a tre colonne;**
- **Go e Swift**, i colori dal language server, il rebase interattivo, la copertura dei test nel margine.

## Fonti

- [VS Code 1.147](https://code.visualstudio.com/updates/v1_147), [1.148](https://code.visualstudio.com/updates/v1_148) e [1.149 Insiders](https://code.visualstudio.com/updates/v1_149)
- [Zed, versioni stabili](https://zed.dev/releases/stable) e [di prova](https://zed.dev/releases/preview)
- [Cursor, changelog](https://cursor.com/changelog) e [Design Mode](https://cursor.com/docs/agent/design-mode)
- [Claude Code, changelog](https://code.claude.com/docs/en/changelog), [estensione per VS Code](https://code.claude.com/docs/en/vs-code), [app desktop](https://code.claude.com/docs/en/desktop) e [worktree](https://code.claude.com/docs/en/worktrees)
- [claude-agent-acp, versioni](https://github.com/agentclientprotocol/claude-agent-acp/releases) e [ACP v2](https://agentclientprotocol.com/protocol/v2/overview)
- [GPUI Kit, versioni](https://github.com/longbridge/gpui-kit/releases) e [gpui-pre](https://lib.rs/crates/gpui-pre)
- [IntelliJ IDEA 2026.3](https://www.jetbrains.com/idea/whatsnew/2026-3/) e [JetBrains Air, revisione delle modifiche](https://www.jetbrains.com/help/air/review-changes.html)
- [Xcode 27](https://developer.apple.com/wwdc26/guides/xcode/)
- [Warp, revisione del codice](https://docs.warp.dev/code/code-review/interactive-code-review)
- App per rivedere il codice degli agenti: [McDiff](https://github.com/Nek-12/mcdiff), [AgentDiff](https://github.com/psd-coder/agentdiff)
- [VS Code, roadmap](https://github.com/microsoft/vscode/wiki/Roadmap) (le parti staccabili come richiesta più votata)
- [Zed, accessibilità di GPUI](https://github.com/zed-industries/zed/issues/66690)
