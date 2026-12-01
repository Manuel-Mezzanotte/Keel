# Novità

Cosa cambia in ogni versione di Keel, dalla più recente. Keel si aggiorna
da solo: le novità che mostra nell'aggiornamento vengono da qui, più brevi.

*In English: [CHANGELOG.md](../CHANGELOG.md).*

## 0.1.4 — in lavorazione

*Il piano, con il perché di ogni voce, è in [PIANO-0.1.4.md](PIANO-0.1.4.md).
Ogni voce dice a che punto è: **(da fare)**, poi **(fatto)** quando è su
`develop`. All'uscita la sezione prende la data e gli stati spariscono.*

### Claude

- **Più chat di Claude insieme** (fatto): nella stessa finestra, in una
  fila sopra la chat, ognuna con il suo stato: lavora, aspetta te (un
  permesso o il piano da approvare), ferma, finita da leggere. Una chat che
  non si vede va avanti, con i suoi permessi, la sua coda, i suoi punti di
  ritorno e le sue modifiche; passare da una all'altra non ferma niente, e
  quello che hai scritto nel campo resta alla sua chat. Gli avvisi dicono
  quale chat e la mostrano, e il Dock conta le chat che aspettano te.
- **Un worktree per chat, se lo vuoi** (fatto): l'interruttore «In un
  worktree» sotto il campo di una chat nuova, spento di serie. Col primo
  messaggio Keel crea il worktree in `.claude/worktrees/<nome>`, la stessa
  cartella di Claude Code, sul ramo `claude/<nome>` (il prefisso è nelle
  Impostazioni), e ci copia i file elencati in `.worktreeinclude`, come
  `.env`, e le impostazioni locali di Claude Code. La fascia sopra la chat
  offre le differenze rispetto al punto di partenza, la pull request, le
  modifiche portate qui (un commit e un merge, chiedendo prima),
  l'apertura in una finestra sua e la chiusura (chiedendo prima; il ramo
  resta). Anche la vista Git elenca i worktree, e li crea, li apre e li
  toglie; nella palette c'è «Git: Nuovo worktree…».
- **Rivedere meglio le modifiche** (fatto): Accetta e Rifiuta su ogni
  blocco di una modifica, accanto al commento: rifiutare rimette solo le
  sue righe. Una casella «Visto» su ogni file cambiato, come su GitHub,
  che si toglie quando Claude cambia di nuovo il file. Sotto ogni
  risposta, i file cambiati in quel turno con le loro righe, a un clic da
  quello che il turno ha fatto. «Ignora spazi» nella scheda di una
  modifica. «Fai rivedere a Claude» le sue modifiche, o dalla palette
  tutto il ramo: ogni problema arriva sotto la sua riga, con il suo peso
  (importante, c'era già, dettaglio), e in un riquadro con «Correggi» e
  «Correggi tutto».
- **L'adattatore nuovo, 0.113** (fatto): l'uscita di un comando riempie la
  sua riga mentre gira; il prossimo messaggio che Claude suggerisce compare
  in grigio nel campo vuoto, e Tab o → lo scrive (un interruttore nelle
  Impostazioni lo spegne, perché costa una richiesta a ogni turno); la
  matita sul tuo messaggio lo riapre nel campo, da cambiare e rimandare da
  quel punto, in una copia della chat; un errore dice cosa è successo, come
  un modello che chiede crediti; `/plugin` è nel menu `/`. I livelli di
  ragionamento di ogni modello vengono dall'adattatore. I subagenti si vedono
  a parte, in «Cosa gira in sottofondo».
- **Cercare nelle chat** (fatto), in quello che hai scritto e che Claude
  ha risposto, non solo nei titoli: le parole trovate compaiono sotto il
  titolo. Le parole di una chat si tolgono una volta dal file di Claude
  Code e si tengono finché la chat non va avanti, così la ricerca è
  veloce anche tra centinaia di megabyte di chat.
- **Una domanda a lato** (fatto): ⌘; o `/btw`, e Claude risponde dalla
  chat in un riquadro sopra il campo; né la domanda né la risposta entrano
  nella chat.
- **Cosa gira in sottofondo** (fatto): i subagenti di Claude, ognuno con
  il passo a cui è e lo stop, e i comandi mandati in sottofondo, finché
  non finiscono, in un riquadro. Le attività programmate di Claude Code
  restano righe della chat: l'adattatore non dà a Keel il modo di
  seguirle.
- **Personalizza Claude** (fatto), in una scheda: i server MCP con il loro
  stato, Riconnetti, Accendi e Spegni; le regole dei permessi (consenti,
  chiedi, nega) delle impostazioni di Claude Code, tue, del progetto e
  locali, da aggiungere e togliere; `CLAUDE.md`, da aprire o cominciare;
  gli hook.
- **«Aggiungi a Claude» dalla vista Git** (fatto), col tasto destro su un
  file cambiato.
- **Una chat in una scheda dell'editor** (fatto), accanto al codice, e di
  nuovo nel pannello.

### La pagina del progetto

- **Scegli un elemento** (fatto): ⌘⇧S o il pulsante della barra, un clic su
  un pezzo della pagina, e nel messaggio a Claude entrano il suo selettore,
  l'HTML, il CSS che ha davvero e un'immagine solo di lui; con Maiusc più
  elementi; Esc smette.
- **La console della pagina** (fatto): log, avvisi ed errori JavaScript in
  fondo alla scheda, con errori e avvisi contati nella sua testata e
  «Mostra a Claude» su ogni errore.
- **I server di sviluppo da `.claude/launch.json`** (fatto): si avviano e si
  fermano dal menu «Server» nella barra della pagina, o dalla palette,
  ognuno in un terminale suo; la pagina si apre quando la porta risponde.
  Un server che si ferma da solo tiene il suo terminale, con quello che ha
  detto, e riparte lì; uno che risponde già apre solo la pagina.

### Lo stile personale

- **Il tuo `style.css`** (fatto): un file CSS nella cartella dei dati di
  Keel cambia tutta l'interfaccia: i colori della tavolozza, i caratteri, e
  misure, spazi, angoli, bordi e ombre dei pezzi della finestra; pezzi da
  nascondere, la barra laterale a destra, pannelli attaccati al bordo della
  finestra. «Preferenze: Apri il mio stile» lo apre, con degli esempi nei
  commenti.
  - **Il tuo file vince sempre:** viene dopo i valori di Keel e del tema, si
    applica prima che la finestra compaia, e gli aggiornamenti non lo
    toccano.
  - **I nomi dei pezzi restano stabili** tra le versioni: un pezzo
    rinominato tiene anche il nome vecchio, e se uno sparisce l'Output lo
    dice.
  - **Si applica appena salvi.** Un errore indica la sua riga nell'Output e
    il resto del file vale; «Usa il mio stile» nelle Impostazioni lo spegne;
    avviando con ⌥ Keel parte senza.
  - **Una pagina con tutti i nomi,** [STILE.md](STILE.md), e i nomi di Keel
    suggeriti mentre scrivi il file.

### Il motore

- **GPUI Kit 0.11 e GPUI 0.3.14** (fatto): le pieghe per livello («Piega
  al livello 1» fino a 7, ⌘K ⌘1…7), «Riduci movimento» di macOS anche nelle
  animazioni di GPUI, l'a capo più veloce nei file grandi, le correzioni
  della scrittura con le tastiere asiatiche, il primo passo verso VoiceOver.
  Keel pesa meno: 146 MB 40 secondi dopo l'avvio, contro i 180 MB del 27
  novembre.

### Da correggere

- **L'adattatore di Claude partito da solo** (fatto): in Keel niente lo
  avvia senza che tu lo chieda, e ora un test lascia una finestra da sola
  per un minuto e controlla.
- **Un Keel che non si chiudeva** (fatto) con il segnale di chiusura: non è
  più successo. Con l'adattatore acceso Keel si chiude in meno di tre
  secondi, e l'adattatore finisce con lui.
- **Pulsanti oltre il bordo** (fatto) con il pannello di Claude stretto,
  nella barra della scheda di una modifica, nel Git Graph e nella pagina di
  tutte le modifiche.
- **I difetti delle prove a mano della 0.1.3** (da fare), quando arrivano.

*Passano alla 0.1.5: «Risolvi con Claude» sui conflitti, le azioni di
GitHub nella barra di stato, i diagrammi Mermaid e le formule
nell'anteprima Markdown.*

## 0.1.3 — 27 novembre 2026

### Claude

- **Le chat degli altri progetti si aprono qui,** nella finestra dove
  lavori, con Claude che lavora nella loro cartella: una fascia sopra la
  chat dice dove, con «Apri il progetto». «+» torna a questo progetto.
- **Scrivere mentre Claude lavora:** il messaggio aspetta sopra il campo e
  parte appena il turno finisce; più messaggi partono insieme. Esc nel
  campo ferma Claude.
- **La chat aperta torna** quando riapri il progetto.
- **Riportare il codice a un messaggio:** da un tuo messaggio, ogni file
  cambiato da quel turno in poi torna com'era; un file creato da Claude va
  nel Cestino. Da una risposta, **continua in una chat nuova** da lì.
- **Il piano in una scheda:** quando Claude chiede «Ready to code?», il
  piano si apre nell'editor, da leggere intero, cambiare e annotare;
  «Rivedi con le mie note» glielo rimanda.
- **Commenti sulle modifiche di Claude:** nella scheda di una modifica, il
  numero di una riga o il 💬 di un blocco apre un commento; i commenti si
  vedono sotto le loro righe e partono insieme, ognuno con il suo codice.
- **La dettatura** nel campo: il microfono, o ⌘D.
- **Rinominare una chat, copiare una risposta,** e «Aggiungi a Claude» col
  tasto destro sui file dell'albero.
- **I nomi dei modelli leggibili** («Opus 5.5»), e il Mac resta sveglio
  mentre Claude lavora (Impostazioni › File e finestre).

### Le icone

- **Material Icon Theme dentro Keel:** i file secondo nome ed estensione
  (`.tsx` con l'atomo di React, `package.json`, `Dockerfile`…) e le
  cartelle aperte o chiuse, dal primo avvio, nell'albero, nelle schede, in
  Git, nella ricerca, in Apri file, in Problemi e nel pannello di Claude.
  I simboli semplici restano come «Icone semplici».
- **I progetti con la loro immagine** (la loro icona, la favicon o il logo)
  nei progetti recenti e nelle chat di Claude.

### La pagina accanto al codice

- **Una pagina web in una scheda:** la pagina del progetto
  (`localhost:3000`) si apre in Keel, da Porte o dalla palette, con avanti,
  indietro, ricarica, la larghezza di un telefono e di un tablet,
  l'Inspector di Safari, «Apri nel browser» e «Mostra a Claude», che mette
  un'immagine della pagina nel messaggio dopo. È il WebKit di macOS: i
  suoi processi esistono solo mentre una pagina è aperta.

### Git

- **Cosa cambia il ramo** rispetto a `main`, in una pagina, prima di aprire
  una pull request.
- **Il messaggio del commit in una finestra grande:** Maiusc+Esc nel
  messaggio, o ⤢ sotto; ⌘↩ fa il commit da lì.
- **I file trascinati dalla vista Git** nel terminale (il percorso),
  nell'editor (si aprono) o nella chat di Claude.

### Cose più piccole

- **Apri file (⌘P):** → nel campo vuoto, o ⌥↩, apre un file dietro
  l'elenco e lascia l'elenco aperto.
- **«Non mostrare più»** sugli avvisi che si ripetono (estensioni,
  programmi nel terminale, comandi lunghi, Claude); un comando li fa
  tornare.
- **⌘ con la rotella** ingrandisce o rimpicciolisce il testo del terminale.

### Corretto

- I test di un crate in una sottocartella di un progetto senza workspace
  Cargo non partivano.

## 0.1.2 — 25 novembre 2026

### Il pannello di Claude, rifatto

- **Accesso e uscita dal pannello.** Senza un login il pannello offre
  l'abbonamento Claude (Pro, Max, Team, Enterprise) o la Console Anthropic:
  parte il login di Claude Code in un terminale e si apre il browser; la
  chat si apre appena il login arriva. Il menu dell'account mostra piano ed
  email, ed esce.
- **Una chiave API tua,** tenuta nel Portachiavi di macOS, mai in un file,
  e data a Claude Code quando parte. Si può dimenticare.
- **Modello, ragionamento e modo in schede** sopra il messaggio: prima i
  modelli principali, i vecchi in «Altri modelli»; il ragionamento su un
  cursore da trascinare, con un nome per ogni livello e «Auto» come
  interruttore; la modalità veloce; il modo (Manuale, Accetta modifiche,
  Piano, Automatico, Senza permessi) con una riga su cosa fa ognuno.
- **`/` per comandi e skill:** all'inizio del messaggio, i comandi di Claude
  Code e le tue skill, filtrati mentre scrivi.
- **`@` per file e cartelle:** ovunque nel messaggio, la selezione, i file
  aperti e qualsiasi file o cartella del progetto, con la ricerca fuzzy.
- **Contesto e limiti del piano:** un anello nel campo di scrittura dice
  quanto è pieno il contesto della chat; la sua scheda mostra i token e i
  limiti delle 5 ore e della settimana con quando si azzerano, letti con il
  `/usage` di Claude Code senza consumare token. Con una chiave API, il
  costo della chat.
- **Chat in comune con Claude Code e con l'app Claude:** una chat
  continuata nel terminale, o altrove, si rilegge quando ci torni. Le chat
  dell'app Claude compaiono con il loro titolo, in una scheda per progetto,
  prima il progetto aperto; una chat di un altro progetto si apre nella
  finestra di quel progetto.
- **Eliminare una chat** dal cestino, con un secondo clic per conferma.
- **Aspetto nuovo:** il segno di Claude, una pagina iniziale con domande
  pronte, i tuoi messaggi in fumetti, gli strumenti come righe leggere (i
  comandi su più righe non si sovrappongono più alle righe sotto, e una
  riga aperta non sparisce più in una chat scorsa), il ragionamento su una
  riga che si apre leggibile, il piano con l'avanzamento, i permessi in un
  riquadro loro.

### I primi minuti

- **Importa da VS Code**, come da Cursor: impostazioni, scorciatoie,
  frammenti, progetti recenti ed estensioni. Niente di Keel viene
  sovrascritto.
- **«Prepara Keel»** dopo il benvenuto del primo avvio: il tema, l'import
  dagli editor trovati sul Mac, il comando `keel`.
- **Il comando `keel` nel Terminale:** `keel .` apre la cartella in Keel e
  restituisce subito il prompt, come `code .`.

### Corretto

- Keel fermo, con un file aperto, usava circa il 7% di un core e teneva la
  sua memoria grafica: ora non usa niente, e la memoria è scesa da 272 a
  157 MB. Il cursore smette di lampeggiare dopo 10 secondi senza scrivere.

## 0.1.1 — 24 novembre 2026

- **Impostazioni ridisegnate:** ogni pagina con la sua icona, una ricerca
  su tutte le impostazioni (nome, descrizione e chiave), riquadri per
  gruppo, un segno su quelle cambiate e un pulsante per tornare al valore
  di Keel.
- **Scorciatoie da tastiera** con la ricerca, i tasti disegnati come tasti e
  i pulsanti solo sulla riga sotto il puntatore.
- **Pagina di benvenuto** con il marchio di Keel, le azioni e i progetti
  recenti in due colonne e un mare calmo in fondo.
- **Un benvenuto per il primo avvio:** cielo, mare e la barca di Keel, poi
  «Sali a bordo». Aiuto › Rivedi il benvenuto lo fa rivedere.
- Gli avvisi delle licenze del software libero dentro Keel viaggiano con
  l'app, in Impostazioni › Aggiornamenti.

## 0.1.0 — 23 novembre 2026

La prima versione pubblica: editor, Git con il grafico, terminale,
debugger, test, pull request e Claude Code in un'app sola per il Mac. Da
qui in poi gli aggiornamenti arrivano da Keel stesso.
