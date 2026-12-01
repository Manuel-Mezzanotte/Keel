# Keel 0.1.4 — proposta

*Scritto il 29 novembre 2026, sulla 0.1.3. Stato: **accettata il 29 novembre**, con le scelte di serie e in più lo stile personale (punto 10, in CSS); i punti 6 e 8 passano alla 0.1.5, tranne i worktree della vista Git. **Sottofasi 1 e 2 fatte il 29 novembre, la 3 il 30 novembre, la 4, la 5 e la 6 (l'uscita) il 1° dicembre**; **la 0.1.4 è uscita il 1° dicembre** (build 6, tag `v0.1.4`), su `develop`, con le prove a mano ancora da fare, che l'autore farà a versione finita (vedi «Com'è andata»); le altre partono col via dell'autore. Le voci sono anche in `CHANGELOG.md` e `docs/CHANGELOG.it.md`, segnate «da fare» o «fatto».*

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

## Com'è andata

### Sottofase 1 — Le fondamenta (29 novembre)

**Fatto**, un commit per argomento su `develop`:
- **Pulsanti oltre il bordo** (`9c1732d`, `ca114d9`). Con il pannello di Claude stretto, la scheda di una modifica e la barra delle sue schede vanno a capo invece di uscire. Nella pagina di tutte le modifiche i pulsanti passano sotto il titolo. Nel Git Graph stretto la descrizione tiene il suo spazio, mentre data, autore e hash si accorciano con i puntini.
- **L'adattatore partito da solo** (`9c1732d`). Nel codice non c'è nessun avvio automatico: l'adattatore parte solo con un clic o un tasto nel pannello. Nella misura del 27 novembre era acceso probabilmente per un clic sulla finestra in primo piano. Il test `claude_does_not_start_by_itself` lascia una finestra col pannello in vista per un minuto e controlla che non parta niente.
- **Keel che non si chiudeva:** non si è ripetuto. Con l'adattatore acceso, al segnale di chiusura Keel si chiude in meno di 3 secondi. L'adattatore finisce con lui, perché si ferma quando Keel chiude il suo ingresso.
- **GPUI Kit 0.10 e poi 0.11, su `gpui-pre` 0.3.14** (`24e4806`, `8309a78`):
  - la copia di gpui-base con le modifiche di Keel è rifatta sulla 0.11 (l'elenco è in `vendor/gpui-base/KEEL.md`);
  - le pieghe ora le fa gpui-base, e quelle di Keel sono state tolte;
  - nuovo: «Piega al livello 1…7» (⌘K ⌘1…7), come in VS Code, con il blocco del cursore che resta aperto;
  - dal motore arrivano AccessKit, l'a capo più veloce nei file grandi, le correzioni per le tastiere asiatiche, e «Riduci movimento» rispettato anche dalle animazioni di GPUI.
- **L'adattatore 0.113** (`1904341`):
  - **l'uscita di un comando** riempie la sua riga mentre gira: le ultime 6 righe, la riga aperta finché il comando non finisce, «exit N» in rosso se finisce male. Keel chiede `terminal_output` e `terminal_output_delta` in `initialize`;
  - **il prossimo messaggio suggerito** (`prompt_suggestions_update`) compare in grigio nel campo vuoto, con il tasto «Tab» accanto al modello. Tab, → o un clic sul tasto lo scrivono nel campo, e mandare un messaggio lo consuma. Si spegne in Impostazioni › File e finestre › Claude › «Prossimo messaggio suggerito» (acceso di serie), perché costa una richiesta in più a ogni turno;
  - **la matita sui tuoi messaggi** («Modifica e rimanda») riapre il messaggio nel campo, e la chat riparte da lì in una copia; quella di prima resta nell'elenco. Prende il posto di «Riprendi da qui in una chat nuova», che faceva la stessa cosa;
  - **gli errori dicono cosa è successo:** «API error: 429 Usage credits are required for this model · model not changed» invece di «Internal error (-32603)», preso da `data.details`. Un'opzione rifiutata, come Fable senza crediti, non resta scritta sul pulsante;
  - **`/plugin`** è nel menu `/` (137 comandi);
  - **i livelli di ragionamento** vengono dalle opzioni dell'adattatore, che a ogni cambio di modello le manda tutte, e Keel le sostituisce intere.

**Diverso dal piano:**
- **Modificare un messaggio nella stessa chat** non si può ancora. `_session/rewind` l'adattatore lo dà solo ai programmi che si dichiarano JetBrains AIR. Dichiararsi AIR però cambia il modo in cui arrivano strumenti, permessi e piani: per esempio sparisce `rawInput`, che Keel usa. Per ora la matita fa una copia della chat da prima del messaggio. Si potrà rivedere con la sottofase 3, se userà l'indice delle sessioni AIR.
- **I subagenti che si rivedono riaprendo la chat** (0.109.1) riguardano i programmi che mostrano i subagenti a parte. In Keel i loro passi restano righe della chat, come prima. A parte arriveranno con «Cosa gira in sottofondo».
- **I livelli di ragionamento** Keel li leggeva già dall'adattatore. Con la 0.113, sul tuo account, sono gli stessi per Opus, Sonnet e Haiku; su Sonnet e Haiku sparisce «Veloce».

**Da controllare con la versione nuova:**
- **l'ordine delle opzioni:** Keel le cerca per nome, non per posizione;
- **un abbonamento non valido** arriva come account non collegato, e Keel mostra il collegamento;
- **Remote Control:** in Keel non c'è niente da fare;
- **i server MCP rifiutati:** l'adattatore lo scrive nella chat, come riga citata;
- **il collegamento IDE** con Claude Code 2.1.329: il server di Keel offre ancora tutti gli strumenti, Claude Code ne usa solo meno. Va provato a mano (prova 7).

**Misure:** Keel pesa 146 MB 40 secondi dopo l'avvio, nelle tre prove, contro i 180 MB del 27 novembre. Gira in un processo solo, e il primo disegno arriva in 359–586 ms.

**Controlli:**
- 614 test, tutti verdi, e clippy pulito;
- le foto di `scripts/snapshots.sh` guardate: lo stile fluttuante Mezzanotte intero, con `claude-thinking-open` (l'uscita del comando) e la nuova `claude-suggestion`;
- con l'adattatore vero (il test `real_adapter`, senza mandare messaggi): `initialize`, una sessione nuova, l'elenco delle chat, i comandi con `/plugin`, il cambio di modello su tutti e cinque (Fable rifiutato per i crediti).

**Le tue prove a mano:**
1. In un file Rust lungo, ⌘K ⌘1 piega al primo livello e ⌘K ⌘2 al secondo; il blocco col cursore resta aperto. ⌘K ⌘J riapre tutto.
2. Stringi il pannello di Claude al minimo con una modifica aperta: i pulsanti vanno a capo e niente esce. Prova lo stesso col Git Graph in un gruppo stretto.
3. Chiedi a Claude di far girare un comando lungo, per esempio `cargo test`: la riga si riempie mentre gira e si chiude quando finisce.
4. A risposta finita, nel campo vuoto compare in grigio il messaggio suggerito, con «Tab» accanto al modello. Tab lo scrive, e puoi cambiarlo prima di mandarlo. Il suggerimento non arriva a ogni risposta: Claude Code lo propone quando ne ha uno.
5. Passa su un tuo messaggio e premi la matita: la chat riparte da lì con il messaggio nel campo, e la chat di prima resta nell'elenco.
6. Scegli Fable 5.2 nel modello: senza crediti l'avviso dice perché, e il pulsante resta su Opus. Se invece cambia, rimetti Opus: scegliere il modello non costa niente, i messaggi sì.
7. Nel terminale di Keel lancia `claude` e poi `/ide`: deve collegarsi a Keel, vedere la selezione dell'editor e aprire le differenze nell'editor.

### Sottofase 2 — Lo stile personale (29 novembre)

**Fatto**, in commit piccoli su `develop`:
- **Il lettore** (`b9a274b`): un crate nuovo, `style`, legge il file con `cssparser` e `cssparser-color` (MPL-2.0, nelle licenze). Prima le regole come sono scritte, con le loro righe; poi selettori, variabili e valori. Ogni problema ha la sua riga e il resto del file vale. Come in CSS, più nomi vincono su meno, l'ultima regola sulla prima, `!important` su tutte.
- **Il file, la tavolozza e i caratteri** (`9b8f834`):
  - `style.css` sta nella cartella dei dati e si legge prima della prima finestra;
  - «Preferenze: Apri il mio stile» lo scrive con degli esempi nei commenti;
  - la tavolozza di `:root` va sui colori del tema come ultimo passo di `theme::apply`, così vince su ogni tema e sul passaggio al modo scuro;
  - il carattere dell'interfaccia viene da `:root`, quello del codice e la dimensione dell'editor da `.editor`;
  - salvato in Keel si applica subito in tutte le finestre; salvato con un'altra app, quando Keel torna davanti;
  - i problemi vanno nell'Output, e la barra di stato dice quanti sono;
  - «Usa il mio stile» (Impostazioni › Interfaccia › Il tuo stile) lo spegne senza riavviare;
  - avviando con ⌥ Keel parte senza, finché il file non si salva di nuovo.
- **Le parti principali** (`dbd8696`): ogni pezzo chiede al file il suo aspetto e lo mette sopra quello di Keel con un `StyleRefinement` di GPUI, già risolto nei colori. Il file vince dove dice qualcosa, Keel resta in tutto il resto. Valgono finestra, barra del titolo, barra laterale con le sue viste, intestazioni, titoletti e righe, schede, percorso, pannello in basso, terminale, barra di stato, e il pannello di Claude con messaggi, risposte, ragionamento, strumenti e campo. `--editor-background` arriva anche all'editor del codice, che disegna il suo sfondo.
- **Da nascondere** (`3400458`): `display: none` su barra di stato, riga delle viste, barra delle schede, percorso e minimappa; l'editor non si nasconde mai.
- **Le posizioni** (`34de294`): `side` mette la barra laterale a destra e Claude a sinistra, con le maniglie e il trascinamento specchiati. `floating: off` attacca la barra laterale o Claude al bordo della finestra.
- **I suggerimenti** (`b547644`): in `style.css` l'editor propone i nomi giusti per il punto del cursore, e il file non va più al language server CSS, che segnava come errori le proprietà di Keel.
- **I numeri di riga e la casella di ricerca** (`b87d5af`): `.gutter` e `.file-search`. Tolti i nomi dei pezzi che Keel non applica ancora, perché i suggerimenti non propongano niente che non fa niente.
- **La pagina con tutti i nomi** (`fb9f9c1`): [`STILE.md`](STILE.md), tenuta completa da un test.
- **Due correzioni trovate in chiusura:**
  - con un pannello attaccato al bordo, il trascinamento che lo allarga toglieva uno spazio che non c'era più (`b335c53`);
  - `font-family: system-ui` faceva elencare a GPUI Kit tutti i caratteri del Mac, e il primo disegno arrivava 130 ms dopo. Ora vale il carattere dell'interfaccia di prima, che è quello del Mac, e l'elenco si legge solo per un carattere con un nome (`047260e`).

**Diverso dal piano:**
- **Palette dei comandi, menu, avvisi, suggerimenti, Impostazioni, Output e Problemi** non hanno un nome loro: sono controlli di gpui-component, e seguono i colori della tavolozza. Si potranno aggiungere senza rompere niente.
- **`.row`** vale per le righe dell'albero dei file; le righe di Git e della ricerca restano come sono.
- **La barra del titolo** non cambia altezza né spazio a sinistra: sono quelli dei pallini della finestra.
- **`font-size` su `:root`** non c'è: Keel scrive le misure dei testi pezzo per pezzo, quindi la dimensione va data ai pezzi.
- **Solo caratteri installati:** GPUI si ferma se disegna con un carattere che il Mac non ha, quindi Keel usa il primo della lista che c'è, e l'Output dice quando non ce n'è nessuno.
- **`floating: off`** vale nello stile «Pannelli sospesi», per la barra laterale e Claude; nello stile piatto i pannelli sono già attaccati.
- **Il carattere del terminale** vale per i terminali aperti dopo.

**Controlli:**
- 638 test, tutti verdi (17 di `style`); clippy pulito;
- le foto di `scripts/snapshots.sh` con lo stile di prova `fixtures/style/far-from-keel.css` (`KEEL_SNAPSHOTS_STYLE`), e senza stile, per vedere che l'aspetto di serie non sia cambiato;
- una foto con la barra laterale a destra e attaccata, la barra di stato e le schede nascoste.

**Misure,** con `Keel.app` in versione finale e lo script della sottofase 1 (40 secondi dopo l'avvio, tre avvii):

| | Senza stile | Con lo stile di prova |
|---|---|---|
| memoria | 71–76 MB | 73–77 MB |
| primo disegno | 321–368 ms | 324–365 ms |
| CPU da fermo, in 10 secondi | 0,00 s | 0,01 s |

Lo stile non pesa: stessa memoria, stessi tempi, un processo solo. Queste misure sono state prese a Mac fermo da quasi tre ore, con lo schermo spento: vanno confrontate tra loro, non con i 146 MB della sottofase 1, presi a schermo acceso.

**Le tue prove a mano** (a versione finita):
1. «Preferenze: Apri il mio stile»: si apre `style.css` con gli esempi. Togli i commenti al blocco `:root`, cambia `--accent` e salva: cambia subito, in tutte le finestre.
2. Scrivi `.tabz { height: 28px; }` e salva: nell'Output c'è la riga con «forse .tabs?», e la barra di stato dice quanti problemi ci sono.
3. Copia nel file `fixtures/style/far-from-keel.css` e salva: cambiano schede, righe dell'albero, barra di stato, pannelli e Claude.
4. `.sidebar { side: right; floating: off; }`: la barra laterale va a destra, attaccata al bordo, e Claude a sinistra. Allargali tutti e due trascinando il bordo.
5. `.statusbar { display: none; }` e `.tabs { display: none; }`: spariscono; togli le righe e tornano.
6. Scrivi `.ta` o `border-b` o `var(--acc` nel file: compaiono i suggerimenti giusti.
7. Impostazioni › Interfaccia › Il tuo stile: spegni e riaccendi «Usa il mio stile».
8. Chiudi Keel e riaprilo tenendo premuto ⌥: parte senza stile, e la barra di stato lo dice. Salva `style.css` e torna.
9. Cambia `style.css` con un'altra app, come TextEdit, e torna su Keel: si applica.

### Sottofase 3 — Più chat insieme e i worktree (30 novembre)

**Fatto**, in commit piccoli su `develop`:
- **Più chat insieme** (`c0ab56f`):
  - quello che una chat ha di suo (messaggi, permessi in attesa, messaggi in coda, punti a cui riportare il codice, modifiche da rivedere, testo nel campo) è uno stato per ogni chat. Il pannello disegna quella in vista; le altre continuano a ricevere i loro messaggi dall'adattatore, smistati per `sessionId`;
  - sopra la chat, quando ce n'è più di una, c'è la fila delle chat aperte, ognuna col suo stato: il cerchio che gira (lavora), il punto arancione (aspetta te: un permesso o il piano da approvare), il quadratino grigio (ferma), il punto blu (finita da leggere). Le schede si dividono la riga e, quando non ci stanno, vanno a capo: ogni chat e il suo stato si vedono sempre;
  - un clic porta in vista, la X chiude. Passare da una chat all'altra non ferma niente, e quello che hai scritto nel campo resta alla sua chat;
  - fuori vista il piano da approvare non apre la sua scheda: si apre quando la chat torna in vista;
  - gli avvisi dicono quale chat, come «Claude ha finito in “Il README in tre righe”», e Mostra la porta in vista.
- **Il Dock** (`dda018c`) conta le chat che aspettano te; il numero va via quando torni su Keel.
- **I worktree nel crate `git`** (`bc18eb8`, `11d4a86`, `0ea67bf`):
  - elenco, creazione su un ramo nuovo, rimozione;
  - cosa contiene un worktree rispetto a dove è partito, compresi i file nuovi e le modifiche non in un commit;
  - un commit di tutto;
  - la copia dei file che git non porta: quelli di `.worktreeinclude`, con la sintassi di `.gitignore`, e `.claude/settings.local.json`.
- **Un worktree per chat** (`c4e165c`):
  - l'interruttore «In un worktree» sta sotto il campo di una chat nuova, spento di serie;
  - col primo messaggio Keel crea il worktree in `.claude/worktrees/<nome>`, con un nome di due parole come `calm-tide`, mai usato da una cartella o da un ramo;
  - il ramo è `<prefisso>/<nome>`: il prefisso sta in Impostazioni › Git › Worktree, `claude` di serie;
  - Keel copia i file, poi apre lì la sessione di Claude; intanto il messaggio aspetta;
  - la fascia sopra la chat dice dove lavora Claude e offre Differenze, Pull request, Porta qui, Apri e Chiudi;
  - una chat che lavorava in `.claude/worktrees`, riaperta dall'elenco, ritrova la sua fascia.
- **I worktree nella vista Git** (`dc5241e`):
  - una sezione «Worktree» sotto le modifiche, che compare quando c'è più della cartella di questa finestra;
  - ogni worktree ha il suo ramo: «qui» segna questa finestra, la stellina il worktree dove lavora una chat, il barrato quello la cui cartella non c'è più;
  - «+», il menu «…» e «Git: Nuovo worktree…» nella palette ne creano uno, col nome già proposto;
  - un clic lo apre in una finestra sua;
  - il cestino lo toglie chiedendo prima: il ramo resta, e una chat che ci lavora si ferma. Se la cartella non c'è più, lo dimentica.
- **Lo stato «ferma» e tre correzioni trovate in chiusura:**
  - il quadratino grigio di una chat fermata, o finita con un errore (`5aef999`);
  - la fila delle chat, che con quattro chat usciva dal pannello: ora va a capo (`5aef999`); la fascia del worktree, che in un pannello stretto andava a capo a metà, ora ha due righe (`6fa1f88`);
  - le foto, che con la feature `snapshots` non compilavano più dal primo commit delle chat multiple (`105793d`);
  - l'agente finto dei test, che mentre aspettava un permesso non rispondeva alle altre sessioni: una chat nuova restava senza sessione. L'adattatore vero le tiene insieme, e ora anche quello finto (`875b134`).

**Diverso dal piano:**
- **Pull request e Porta qui:** le modifiche non ancora in un commit vanno prima in un commit col titolo della chat. Senza quel commit né la pull request né il merge le porterebbero.
- **La pull request** usa `gh pr create --fill`, verso il ramo di partenza: titolo e descrizione vengono dai commit, e il ramo va sul remoto da solo. Non passa dal modulo delle pull request di Keel, che chiede titolo e descrizione.
- **La fila delle chat** non sta in cima al pannello ma sopra la chat, sotto l'intestazione, e compare solo con più di una chat aperta.
- **«Ferma»** vale per un turno fermato o finito con un errore.
- **La sezione dei worktree** non si vede finché c'è solo la cartella del progetto. Per creare il primo ci sono il menu «…» della vista Git e la palette.
- **Una chat non sceglie un worktree già fatto:** ne crea sempre uno nuovo. Per lavorare in uno esistente lo si apre in una finestra sua, e lì si apre una chat.

**Controlli:**
- 646 test, tutti verdi; clippy pulito, anche con la feature delle foto;
- i test nuovi:
  - due chat che lavorano insieme;
  - un permesso in una chat fuori vista, che la segna «aspetta te», mentre una chat nuova si apre e risponde;
  - una chat fermata che lo mostra nella fila;
  - una chat in un worktree vero, in un repository di prova: Claude lavora lì con `.env` copiato, il merge riporta la modifica, la chiusura toglie il worktree e lascia il ramo;
  - la vista Git che crea, elenca, toglie e dimentica i worktree;
- le foto di `scripts/snapshots.sh`: `claude-chats-two`, `claude-chats-three`, `claude-chats-states` (lavora, aspetta te, finita da leggere, con l'avviso che nomina la chat), `claude-chats-stopped`, `claude-worktree` (la fascia) e `scm-worktrees` (la sezione della vista Git). Le foto non creano worktree nel progetto: i dati sono finti.

**Le tue prove a mano** (a versione finita):
1. Chiedi a Claude una cosa lunga, per esempio «fai girare tutti i test», poi premi + e chiedi un'altra cosa: lavorano tutte e due, e nella fila il cerchio gira su entrambe.
2. Quando una chat fuori vista chiede un permesso diventa arancione: l'avviso dice il suo nome, Mostra la porta in vista e il Dock mostra il numero.
3. Scrivi qualcosa nel campo, passa a un'altra chat e torna: il testo c'è ancora.
4. Ferma una chat col quadrato: nella fila diventa un quadratino grigio.
5. In un progetto git, meglio di prova, apri una chat nuova, accendi «In un worktree» e manda un messaggio. Compare la fascia «Lavora nel worktree “…” · ramo claude/…», e Claude lavora in `.claude/worktrees/…`: chiedigli `pwd`. Se `.worktreeinclude` elenca `.env`, il file è copiato.
6. Prova la fascia: Differenze apre le modifiche; Porta qui chiede e fa il merge nel ramo della finestra; Apri apre il worktree in una finestra sua; Chiudi chiede e toglie la cartella, mentre il ramo resta.
7. Su un repository di prova con GitHub, Pull request porta il ramo sul remoto e apre la richiesta: l'avviso ha il link.
8. Nella vista Git, sezione Worktree: il worktree della chat c'è, con la stellina. «+» ne crea un altro col nome proposto; il cestino lo toglie chiedendo prima.
9. In Impostazioni › Git cambia «Prefisso dei rami dei worktree»: il worktree dopo usa il prefisso nuovo.

### Sottofase 4 — Rivedere e le piccole cose (1° dicembre)

**Fatto**, in commit piccoli su `develop`:
- **Accetta e Rifiuta per blocco** (`bfa4e79`): accanto al 💬 di ogni blocco, nella scheda di una modifica di Claude. Rifiutare rimette nel file solo le righe del blocco; i commenti di quelle righe vanno via e quelli sotto si spostano con le righe. Accettare tiene il blocco, come se il file fosse sempre stato così. Quando non resta niente da guardare, il file esce dall'elenco. Una scheda disegnata prima che Claude cambiasse ancora il file si ridisegna, senza fare niente.
- **«Visto» e le modifiche di ogni turno** (`e352eb2`):
  - ogni file delle modifiche di Claude ha la casella «Visto», nell'elenco e nella sua scheda; un file visto ha il nome più chiaro, e torna da vedere quando Claude lo cambia ancora;
  - sotto la risposta di ogni turno finito c'è una riga con i file che quel turno ha cambiato e le loro righe +/−. Un clic apre quello che il turno ha fatto al file: il testo di prima del turno contro quello che ha trovato il turno dopo, o il file di adesso.
- **Ignora spazi** (`fd573da`) nella scheda di una modifica di Claude, come nelle altre differenze.
- **«Fai rivedere a Claude»** (`0ff8ccb`):
  - un pulsante nell'elenco delle modifiche e due comandi nella palette: le modifiche di Claude, o tutto il ramo rispetto alla sua base;
  - Claude elenca i problemi in un blocco ```` ```keel-review ````, una riga per problema (`percorso:riga | peso | cosa non va`), e non corregge niente;
  - Keel legge il blocco a fine turno: ogni problema compare sotto la sua riga nella scheda della modifica, con il suo peso (importante, c'era già, dettaglio), e in un riquadro sopra il campo con «Correggi» e «Correggi tutto», che mandano i problemi a Claude.
- **Cercare nelle chat** (`fbbb5f6`): il campo dell'elenco trova una chat anche da quello che ci è stato detto, e le parole trovate compaiono sotto il titolo. Le chat sono grandi (le 27 di un progetto fanno 933 MB, quasi tutti uscite degli strumenti) e le loro parole no (3,1 MB, lette in 0,57 s): Keel le toglie una volta, le tiene nella cartella dei dati (`chat-text/`) finché la chat non va avanti, e cerca lì, in sottofondo.
- **La domanda a lato** (`285594c`): ⌘; o `/btw`, anche nel menu `/`. Claude risponde dalla chat in un riquadro sopra il campo, con Copia e ✕, e la chat resta com'era.
- **Cosa gira in sottofondo** (`5547955`), in un riquadro sopra il campo:
  - i subagenti di Claude, ognuno col passo a cui è e lo stop;
  - i comandi mandati in sottofondo, finché il loro terminale non si chiude; il loro stop chiede a Claude di fermarli.
- **Personalizza Claude** (`89ded72`), in una scheda, dal menu dell'account del pannello o dalla palette: i server MCP col loro stato, con Riconnetti, Accendi e Spegni; le regole dei permessi dei tre file delle impostazioni di Claude Code, da aggiungere e togliere; i `CLAUDE.md`, da aprire o cominciare; gli hook, ognuno col suo file.
- **«Aggiungi a Claude» dalla vista Git** (`5e5971b`), col tasto destro su un file cambiato.
- **La chat in una scheda** (`57efb21`): il pulsante accanto all'intestazione del pannello, o la palette, sposta la chat in una scheda dell'editor. La chat sta in un posto alla volta: il pannello, se lo riapri, dice dov'è, e «Riporta qui» chiude la scheda.
- **Due correzioni trovate guardando le foto:** mentre la prima ricerca legge le parole delle chat, l'elenco ora dice che sta cercando invece di «nessuna chat» (`d294368`); la nota dei server MCP va a capo in un gruppo stretto (`6085a70`).

**Diverso dal piano:**
- **La domanda a lato non è quella di Claude Code.** L'adattatore non la offre: non chiede mai a Claude Code la sua `side_question`, e `/btw` non è tra i suoi comandi. Keel fa la domanda in una copia della chat (`session/fork`), cancellata appena risponde, come `/usage` gira in una sessione sua. La copia legge ma non scrive, e i suoi permessi sono rifiutati. Costa come un messaggio con tutta la chat.
- **I subagenti adesso stanno a parte.** Keel dice all'adattatore che li sa tenere in sessioni loro (`subagents` in `initialize`). L'adattatore annuncia ogni subagente sulla sua chat con `subagent_update`, con il suo stato, e lo stop è un `session/cancel` sulla sua sessione. I passi del subagente non sono più righe della chat: il riquadro mostra quello a cui è. Un permesso che chiede compare nella chat per cui lavora.
- **I comandi in sottofondo li ferma solo Claude.** Per i programmi che non sono AIR di JetBrains, l'adattatore non dà lo stop dei comandi in sottofondo, e neppure il ciclo delle attività programmate di Claude Code. Così «Ferma» chiede a Claude di fermare il comando, e le attività programmate restano righe della chat.
- **«Fai rivedere a Claude» usa un formato chiesto da Keel,** il blocco ```` ```keel-review ````, perché Claude non ne ha uno suo che Keel sappia leggere. Senza quel blocco la revisione è solo la risposta nella chat. «Correggi» manda un messaggio, non corregge da solo.
- **Personalizza:** lo stato dei server MCP si legge con `/mcp` in una sessione a parte nella cartella del progetto, che vede anche i server del progetto e poi si cancella, senza spendere token. Riconnetti, Accendi e Spegni girano invece nella chat aperta, dove i server lavorano, e si vedono nella chat come se li avessi scritti tu. Gli hook si leggono; per cambiarli si apre il loro file.

**Controlli:**
- 662 test, tutti verdi; clippy pulito, anche con la feature delle foto;
- i test nuovi:
  - un blocco rifiutato e uno accettato, con il commento sotto che si sposta;
  - le righe dei turni e «Visto» che si toglie quando Claude cambia di nuovo il file;
  - «Ignora spazi»;
  - la revisione dall'inizio alla fine, con l'agente finto che risponde con due problemi;
  - la lettura e la cache delle parole delle chat;
  - la domanda a lato che lascia la chat com'era, cancella la copia e rifiuta una modifica chiesta di lato;
  - un subagente fermato e un comando in sottofondo fino alla sua fine;
  - la pagina «Personalizza Claude», con una cartella di Claude Code di prova al posto di `~/.claude`;
  - la chat in una scheda e di nuovo nel pannello;
- l'agente finto ora sa fare subagenti, comandi in sottofondo, revisioni e `/mcp`;
- le foto di `scripts/snapshots.sh` (`da9f29f`): `claude-chats-search` e `-found`, `claude-turn-changes` e `-allowed`, `claude-findings`, `claude-side-question`, `claude-background`, `claude-customize`, `claude-tab`. Lo script preme Esc prima di ogni foto, e col campo di Claude attivo Esc ferma il turno: la modifica da permettere si chiede con l'editor davanti.

**Le tue prove a mano** (a versione finita):
1. Chiedi a Claude di cambiare due punti lontani dello stesso file. Nella scheda della modifica, «Rifiuta» su un blocco rimette solo quelle righe; «Accetta» sull'altro, e il file esce dall'elenco.
2. Spunta «Visto» su un file e chiedi a Claude di cambiarlo ancora: la spunta va via.
3. Sotto ogni risposta c'è la riga dei file cambiati in quel turno; un clic su un file apre le differenze di quel turno.
4. In una modifica che cambia anche gli spazi, «Ignora spazi» toglie i blocchi di soli spazi.
5. Premi il pulsante della revisione nell'elenco delle modifiche, o «Claude Code: Fai rivedere il ramo a Claude» nella palette: i problemi arrivano nel riquadro e sotto le righe, e «Correggi» ne manda uno a Claude.
6. Cerca nell'elenco delle chat una parola che c'è nel testo di una chat ma non nel suo titolo: la chat compare, con le parole sotto il titolo.
7. ⌘; scrive `/btw ` nel campo: fai una domanda. La risposta arriva nel riquadro, e la chat non cambia.
8. Chiedi a Claude di usare un subagente: il riquadro «In sottofondo» lo mostra col suo passo, e lo stop lo ferma. Chiedigli di avviare un server di sviluppo in sottofondo: il comando resta nel riquadro finché gira.
9. Menu dell'account › «Personalizza Claude…»: i server MCP col loro stato; aggiungi la regola `Bash(npm run test:*)` locale e controlla `.claude/settings.local.json`; toglila; apri `CLAUDE.md`.
10. Nella vista Git, col tasto destro su un file cambiato, «Aggiungi a Claude».
11. Il pulsante accanto all'intestazione del pannello sposta la chat in una scheda; riapri il pannello: dice dov'è la chat, e «Riporta qui» la riporta.

### Sottofase 5 — La pagina del progetto (1° dicembre)

**Fatto**, in commit piccoli su `develop`:
- **Lo script di Keel nella pagina** (`dc8ce65`): Keel mette nella pagina, prima dei suoi script e solo nella cornice principale, un piccolo script (`crates/web/src/page.js`) che gli parla con i messaggi di WebKit. Non serve nessuna estensione.
- **La console della pagina** (`275826f`), in fondo alla scheda:
  - chiusa, la sua testata conta errori e avvisi;
  - aperta, mostra le ultime 500 righe, gli errori in rosso con il punto da cui vengono;
  - «Mostra a Claude» su ogni errore lo scrive nel campo di Claude, con l'indirizzo della pagina;
  - prende anche gli errori che la pagina non ha preso e le promesse rifiutate.
- **Scegli un elemento** (`2a719ba`), con ⌘⇧S (nella pagina, o con la scheda della pagina davanti) o con il pulsante nella barra:
  - un riquadro arancione segue il mouse;
  - il clic manda nel campo di Claude il selettore, l'HTML (fino a 3000 caratteri) e il CSS che conta, e tra gli allegati un'immagine solo di quell'elemento;
  - con Maiusc se ne scelgono altri, Esc smette.
- **I server di sviluppo** (`c0eeafa`), dal menu «Server» nella barra della pagina o dal comando «Anteprima: Avvia o ferma un server di sviluppo»:
  - Keel legge `.claude/launch.json`: nome, `runtimeExecutable`, `runtimeArgs`, `port`, `url`, `cwd`, `env`;
  - ogni server parte in un terminale suo, col suo nome, al prompt della shell dell'utente, così trova `pnpm` nel suo PATH;
  - Keel bussa alla porta, su IPv4 e su IPv6 (Vite a volte ascolta solo `::1`), e quando risponde apre la pagina nella scheda da cui è partito, o in una nuova;
  - «Ferma» chiude il terminale, e con la shell se ne va il server;
  - un server che si ferma da solo (porta occupata, un errore) lo dice nella barra di stato con il suo codice di uscita e tiene il suo terminale, dove riparte;
  - uno che risponde già apre solo la pagina, e una voce con solo `url` apre la pagina.
- **Una correzione trovata con le foto** (`12101b7`): l'apertura del menu arrivava a Keel dentro l'evento che lo apriva, mentre la finestra poteva essere già occupata; ora arriva subito dopo.

**Diverso dal piano:**
- **La pagina si fa da parte per il menu.** La pagina è una vista di macOS sopra la finestra di Keel, e un menu disegnato da Keel sotto la barra finirebbe dietro di lei. Mentre il menu «Server» è aperto la pagina si nasconde, come già faceva con i dialoghi.
- **⌘⇧S è anche «Salva con nome».** Su una scheda di pagina, che non è un file, fa partire la scelta; dentro la pagina lo prende lo script, prima della pagina.
- **Il CSS «che ha davvero»** è quello calcolato dal browser, ma solo le proprietà che dicono qualcosa (una trentina: misure, spazi, colori, caratteri, flex e grid) e senza i valori di serie. Tutto il CSS calcolato di un elemento sono centinaia di righe.
- **In più:** il server che si ferma da solo riparte nel suo terminale, invece di aprirne un altro.

**Controlli:**
- 671 test, tutti verdi; clippy pulito, anche con la feature delle foto;
- i test nuovi:
  - i messaggi della pagina letti da `crates/web`;
  - la console che tiene le sue righe e manda un errore a Claude;
  - gli elementi scelti che entrano nel messaggio;
  - `.claude/launch.json` letto, la riga di comando con le virgolette giuste, la porta che risponde;
  - un server vero (`python3 -m http.server`) avviato da `launch.json`: il terminale col suo nome, la pagina che si apre quando la porta risponde, «Ferma» che chiude anche il server;
  - un server che si ferma da solo e riparte nello stesso terminale;
  - il menu «Server» che fa nascondere la pagina finché è aperto;
- la prova con WebKit vero, a parte (`KEEL_WEBKIT_TEST=1 cargo test -p web --test webkit`): la console, un errore con il suo messaggio, un elemento scelto con il suo CSS, la sua foto, ⌘⇧S, Maiusc ed Esc;
- le foto di `scripts/snapshots.sh` (`0c3cae2`): `web-page` (la barra col pulsante «Server», la console aperta con un errore e un avviso) e `web-servers` (il menu aperto). WebKit non entra nelle foto: lo spazio della pagina resta vuoto.

**Le tue prove a mano** (a versione finita):
1. Accendi il sito e apri la sua pagina (palette › «Anteprima: Apri la pagina del progetto»). Premi ⌘⇧S e passa sopra la pagina: il riquadro arancione segue il mouse. Un clic su un pulsante: nel campo di Claude arrivano selettore, HTML e CSS, e tra gli allegati l'immagine del pulsante.
2. Di nuovo, con Maiusc: scegli tre elementi, poi Esc.
3. Fai scrivere un errore alla pagina (per esempio `console.error("prova")` dalla finestra di ispezione): la testata «Console» lo conta; aprila e premi «Mostra a Claude».
4. Su Keel stesso, menu «Server» della barra › «Avvia site»: si apre il terminale «site» con `pnpm -C ../KeelSite dev`, e la pagina va su `localhost:5199` quando risponde. Mentre il menu è aperto la pagina sparisce, e torna quando si chiude.
5. «Ferma site»: il terminale si chiude, e ricaricando la pagina il sito non risponde più.
6. Dalla palette, «Anteprima: Avvia o ferma un server di sviluppo» › «site» lo avvia; di nuovo, lo ferma.
7. Con il sito già acceso a mano sulla 5199, «Avvia site» apre solo la pagina, senza un terminale nuovo.
8. Passa sopra i pulsanti della barra della pagina: i loro suggerimenti si devono leggere, anche dove scendono sopra la pagina.

### Sottofase 6 — L'uscita (1° dicembre)

**Il confronto rimisurato**, perché il motore è cambiato. Stesso metodo del 27 novembre: stesso Mac, progetto Keel con `layout.rs` aperto, profilo vuoto, nessuna estensione, language server spenti, media di tre avvii. Keel è la versione release di `develop`:

| | Keel 0.1.4 | VS Code 1.125.1 | Cursor 3.32.10 |
|---|---|---|---|
| Memoria di tutti i processi, dopo 40 s | 149 MB (150, 144, 153) | 1.168 MB (1.195, 1.242, 1.066) | 1.596 MB (1.653, 1.505, 1.631) |
| Avvio | 417 ms | 1.103 ms | 1.700 ms |
| App su disco | 147 MB | 1.096 MB | 1.435 MB |
| Processi | 1 | 8 | 16 |

Il 27 novembre erano 180, 748 e 1.344 MB. Keel scende con il motore nuovo; VS Code, con la stessa versione, cambia molto da un giorno all'altro (1.014 MB il 22 novembre, 748 il 27, 1.168 oggi). Le cifre nuove sono nei due README, nel grafico `assets/readme/comparison.svg` e nel sito. Nel grafico la profondità delle barche segue la memoria: con la scala di prima la barca di Cursor sarebbe scesa sulla sua scritta, e la scala è un po' più piccola.

**Le misure di `IDEE.md`**, sulla stessa versione release:
- **20 schede e due progetti:** 224 MB aperti a mano; riaperti dalla sessione, la prima schermata arriva in 483 ms (504, 479, 465) con 249 MB. Da fermo la CPU resta fra 0 e 1,5%.
- **Un progetto di 100.000 file** (100 cartelle da 1.000 file, in git): prima schermata in 359 ms, 158 MB, CPU da fermo 0%. L'elenco dei file in 114 ms, una ricerca per nome in 73 ms, la ricerca nel testo di tutti i file in 1,1 s.
- **Un file JSON da 49 MB** (sotto i 50 MB, oltre i quali Keel chiede prima di aprirlo): prima schermata in 538 ms, ma Keel arriva a 2–2,9 GB. È da sistemare: VS Code, sopra i 20 MB, spegne colori e pieghe.
- **La CPU mentre Claude lavora:** con il pannello fermo 0–0,8% di un core; mentre Claude lavora 30–32%, e 100 MB in più; mentre aspetta un permesso 14–32%. La causa sono le animazioni che si ripetono (il segno di Claude che respira, le rotelline): GPUI ridisegna tutta la finestra a ogni fotogramma dello schermo. È lo stesso problema che Zed ha corretto nella 1.31. Per misurarlo senza Claude vero, la build delle foto ha `KEEL_MEASURE_CLAUDE` (`9ecf491`): apre il pannello con l'agente finto in una finestra vera e gli manda `wait` (un turno che non finisce), `edit` (un permesso chiesto) o niente.

**La CPU mentre Claude lavora, corretta prima dell'uscita** (`3814145`, chiesto dall'autore). GPUI 0.3.14 ha già un tetto ai fotogrammi delle animazioni (`Animation::with_max_fps`): le quattro animazioni che si ripetono ora ridisegnano la finestra 12 volte al secondo (`REPEAT_FPS` in `motion_bits.rs`), la barra di avanzamento del terminale, che scorre, 24. Un test conta i ridisegni chiesti da una rotellina in un secondo. Rimisurato nella stessa finestra vera:

| | Prima | Dopo |
|---|---|---|
| Pannello di Claude fermo | 0–0,8% | 0% |
| Claude al lavoro | 30–32% | 5,3–5,4% |
| Claude che aspetta un permesso | 14–32% | 0,7–4,4% |

Con lo schermo spento la misura non vale: macOS non disegna le finestre, e Keel resta a 0% con 68 MB. Resta in `IDEE.md`, per la 0.1.5, il file grande.

**I difetti delle prove a mano della 0.1.3:** non ne sono arrivati, e la voce è uscita dai changelog.

**Fatto anche:**
- `CHANGELOG.md` e `docs/CHANGELOG.it.md` con la data, senza gli stati;
- i due README: le novità (più chat, revisione, la pagina con Claude, lo stile personale, il crate `style`), il confronto, i test e la tabella di marcia;
- `HANDOFF.md` e `IDEE.md`;
- le note del rilascio in `target/release-notes-0.1.4.md`;
- nel sito, la pagina delle novità con la 0.1.4 e i numeri nuovi, anche nel film.

**Le tue prove a mano** (a versione finita):
1. Mentre Claude lavora, il segno che respira e le rotelline si muovono a 12 fotogrammi al secondo: devono sembrare fluidi, o quasi.
2. In Monitoraggio Attività, mentre Claude lavora, Keel resta intorno al 5% di CPU.

**Il rilascio** (`947de1d`, tag `v0.1.4`): Keel 0.1.4, build 6, è su keel.mezzalab.eu dal 1° dicembre alle 15:56, con il DMG e lo `.zip` dell'aggiornamento (40 MB), che lo script ha riscaricato e controllato come fa Keel; la 0.1.3 resta come versione precedente. Il primo tentativo non ha raggiunto il mini PC (connessione scaduta) e lo script si è fermato senza cambiare niente; il secondo è andato.

**Resta**, quando lo chiede l'autore: il push di `develop` e del tag, e di KeelSite su `main`, che pubblica la pagina delle novità e i numeri nuovi; il film del README (`film/out/keel-film-*-github.mp4` di KeelSite) da ricaricare su GitHub.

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
