# Italiano (tu): tutti i messaggi di en.ftl, con le stesse variabili. Bozza: in attesa di revisione.
# "Parent" è sempre "adulto responsabile".

## Language

lang-menu = Lingua…
restart-chromium = I menu di Chromium cambiano al riavvio di Brisk.

## Shell (Rust): reminders

rust-reminder-in-past = Scegli un orario successivo a quello attuale.
rust-reminder-empty = Scrivi cosa vuoi ricordare.
rust-reminder-too-long = Il promemoria deve avere meno di 200 caratteri.
rust-reminder-not-found = Quel promemoria è stato eliminato.
rust-reminder-not-saved = Non è stato possibile salvare il promemoria. Riprova.
rust-toast-reminder = Promemoria
rust-toast-open = Apri
rust-toast-dismiss = Ignora
rust-sandbox-missing = Brisk non può avviarsi: l'isolamento delle pagine (sandbox) non è disponibile su questo computer.

## Shell (Rust): kinds of site on the Family page

rust-kind-porn = Pornografia
rust-kind-drugs = Vendita di droghe
rust-kind-weapons = Vendita di armi
rust-kind-terrorism = Terrorismo
rust-kind-hate = Odio
rust-kind-dating = Incontri
rust-kind-strangers = Chat con sconosciuti
rust-kind-cults = Sette e gruppi fanatici
rust-kind-esoteric = Esoterismo e new age
rust-kind-pseudoscience = Pseudoscienza e paranormale

## Shell (Rust): address bar, notes, shortcut

rust-search-for = Cerca { $query }
rust-notes-export-title = Note di Brisk
rust-notes-export-file = Note di Brisk { $date }
rust-notes-unattached = Non collegata a una pagina
rust-shortcut-description = Browser web Brisk

## Shell (Rust): PDF tools

rust-pdf-missing-part = Gli strumenti PDF non possono avviarsi perché manca una parte di Brisk. Reinstallare Brisk risolve il problema.
rust-pdf-went-wrong = Qualcosa è andato storto con questo PDF. Riprova.
rust-pdf-no-downloads = Questo computer non ha una cartella Download, quindi non c'è dove salvare.
rust-pdf-merge-protected = { $name } è protetto. Aprilo prima da solo, poi aggiungi gli altri PDF.
rust-pdf-dialog-open = Apri un PDF
rust-pdf-dialog-add = Aggiungi PDF
rust-pdf-dialog-merge = Scegli i PDF da unire, in ordine
rust-pdf-dialog-pictures = Scegli le immagini per il PDF
rust-pdf-dialog-save-as = Salva il PDF come
rust-pdf-filter-pdf = File PDF
rust-pdf-filter-pictures = Immagini
rust-pdf-busy-making-pdf = Creazione del PDF…
rust-pdf-busy-merging = Unione in corso…
rust-pdf-busy-working = Elaborazione in corso…
rust-pdf-busy-undoing = Annullamento in corso…
rust-pdf-busy-reading-form = Lettura del modulo…
rust-pdf-busy-saving = Salvataggio in corso…
rust-pdf-busy-splitting = Divisione in corso…
rust-pdf-busy-making-pictures = Creazione delle immagini…
rust-pdf-busy-protecting = Protezione in corso…
rust-pdf-busy-compressing = Compressione in corso…
rust-pdf-busy-opening = Apertura in corso…
rust-pdf-name-document = Documento
rust-pdf-name-edited = modificato
rust-pdf-name-protected = protetto
rust-pdf-name-compressed = compresso
rust-pdf-name-images = immagini
rust-pdf-name-page = pagina { $page }
rust-pdf-name-pages = pagine { $first }-{ $last }
rust-pdf-name-no-pages = nessuna pagina
rust-pdf-too-large = Questo PDF supera i 500 MB, più di quanto Brisk possa aprire.
rust-pdf-too-many-pages = Questo PDF ha più di 2.000 pagine, più di quante Brisk possa aprirne.
rust-pdf-locked = Questo PDF è bloccato. Digita la sua password per aprirlo.
rust-pdf-not-pdf = Questo file non è un PDF.
rust-pdf-damaged = Questo PDF è danneggiato, quindi Brisk non può aprirlo.
rust-pdf-not-open = Quella pagina o quel documento non è più aperto.
rust-pdf-io = Brisk non è riuscito a leggere o salvare quel file.
rust-pdf-last-page = Un PDF deve avere almeno una pagina, quindi Brisk non può eliminarle tutte.
rust-pdf-bad-image = Usa un'immagine PNG, JPEG o WebP fino a 20 MB.
rust-pdf-bad-command = Brisk non è riuscito ad applicare la modifica. Controlla cosa hai scritto e riprova.
rust-pdf-range-not-a-range = «{ $part }» non è una pagina né un intervallo come 2-5.
rust-pdf-range-zero = I numeri di pagina iniziano da 1.
rust-pdf-range-no-such-page =
    { $count ->
        [one] Questo PDF ha 1 pagina, quindi non esiste una pagina { $page }.
       *[other] Questo PDF ha { $count } pagine, quindi non esiste una pagina { $page }.
    }
rust-pdf-range-backwards = «{ $part }» va all'indietro. Scrivi prima la pagina più bassa.
rust-pdf-range-empty = Digita pagine o intervalli, come 1-3, 5.

## Top bar

topbar-tabs-label = Schede
topbar-new-tab = Nuova scheda
topbar-new-tab-title = Nuova scheda (Ctrl+T)
topbar-address-placeholder = Cerca o digita un indirizzo web
topbar-address-label = Barra degli indirizzi e di ricerca
topbar-find-placeholder = Trova nella pagina
topbar-find-close = Chiudi la barra di ricerca
topbar-find-close-title = Chiudi la barra di ricerca (Esc)
topbar-nav-label = Navigazione
topbar-back = Indietro
topbar-back-title = Indietro (Alt+Freccia sinistra)
topbar-forward = Avanti
topbar-forward-title = Avanti (Alt+Freccia destra)
topbar-reload = Ricarica
topbar-reload-title = Ricarica (F5)
topbar-stop = Interrompi
topbar-stop-title = Interrompi (Esc)
topbar-tools-label = Strumenti
topbar-menu = Menu
topbar-suggestions-label = Suggerimenti
tab-close = Chiudi scheda
tab-close-title = Chiudi scheda (Ctrl+W)

## Top bar: ⋯ menu

menu-family = Impostazioni famiglia
menu-desktop = Aggiungi Brisk al desktop
menu-allow-ads = Il sito non funziona? Consenti la pubblicità qui…
menu-ads-allowed = La pubblicità è consentita qui
lang-follow-windows = Come Windows
lang-follow-system = Come il sistema
lang-list-label = Lingua

## Top bar: allow ads with a PIN

adspin-heading = Consentire la pubblicità su { $site }?
adspin-line = Serve il PIN di un adulto responsabile.
adspin-pin-label = PIN dell'adulto responsabile

## PIN pad (shared)

pin-label = PIN
pin-ok = OK
pin-delete = Cancella l'ultima cifra
pin-wrong = PIN errato
pin-label-school = PIN della scuola
pin-room-hint = Da 8 a 12 cifre
pin-locked =
    { $minutes ->
        [one] Troppi tentativi. Riprova tra 1 minuto
       *[other] Troppi tentativi. Riprova tra { $minutes } minuti
    }

## Top bar: Lens

lens-faith = Fede: { $tradition }
lens-tradition-catholic = Cattolica
lens-tradition-christian = Cristiana
lens-tradition-jewish = Ebraica
lens-tradition-muslim = Musulmana
lens-tradition-hindu = Induista
lens-tradition-buddhist = Buddhista
lens-tradition-sikh = Sikh
lens-tradition-bahai = Bahá'í
lens-tradition-shinto = Shintoista
lens-tradition-taoist = Taoista
lens-tradition-confucian = Confuciana
lens-tradition-jain = Giainista
lens-tag-educational = Educativo
lens-tag-positive = Positivo
lens-tag-family-friendly = Adatto alle famiglie
lens-tag-ad-heavy = Molta pubblicità
lens-tag-untrusted = Noto per truffe o informazioni false
lens-and = { $first } e { $second }
lens-but = { $good }, ma { $bad }
lens-rated-heading = Valutato da Brisk
lens-rated-name = Valutato da Brisk: { $tags }
lens-caution-heading = Fai attenzione su questo sito
lens-mixed-heading = I contenuti di questo sito sono molto vari
lens-mixed-detail = Brisk non valuta i siti in cui le pagine sono così diverse tra loro.
lens-unknown-heading = Non ancora valutato da Brisk
lens-unknown-detail = Questo non significa che sia buono o cattivo.
lens-note = Le valutazioni descrivono il sito, non ogni sua pagina.
lens-list-date = Elenco di Brisk, aggiornato il { $date }
lens-suggest = Suggerisci una modifica

## Top bar: updates

update-ready = Brisk { $version } è pronto.
update-download = Scarica
update-now = Aggiorna ora
update-later = Più tardi
update-progress = Download dell'aggiornamento… { $percent }%
update-installing = Windows chiederà l'autorizzazione di un amministratore per installarlo.
update-failed = Non è stato possibile scaricare l'aggiornamento. Brisk riproverà più tardi.
update-close = Chiudi

## Top bar: tools

tools-edit-pdf = Modifica PDF
tools-edit-pdf-title = Apri questo PDF negli strumenti PDF
tools-notes = Note
tools-reminders = Promemoria
tools-reminders-due = Promemoria, { $count } persi o in scadenza
tools-draw = Disegna
tools-pdf = PDF

## New tab page

newtab-search = Cerca o digita un indirizzo web
newtab-most-visited = Più visitati
newtab-tools-hint = Note, Promemoria, Disegna e PDF sono nella barra in alto.
newtab-got-it = Ho capito

## Block screen

blocked-title = Pagina non disponibile
blocked-heading-social = I social media sono disattivati su questo computer
blocked-heading-porn = Questo sito mostra pornografia
blocked-heading-drugs = Questo sito vende droghe
blocked-heading-weapons = Questo sito vende armi o spiega come costruirle
blocked-heading-terrorism = Questo sito promuove il terrorismo
blocked-heading-hate = Questo sito promuove l'odio
blocked-heading-dating = I siti di incontri sono disattivati su questo computer
blocked-heading-strangers = Le chat con sconosciuti sono disattivate su questo computer
blocked-heading-cults = I siti di sette e gruppi fanatici sono disattivati su questo computer
blocked-heading-esoteric = I siti di esoterismo e new age sono disattivati su questo computer
blocked-heading-pseudoscience = I siti di pseudoscienza e paranormale sono disattivati su questo computer
blocked-heading-default = Questa pagina non è disponibile in Brisk
blocked-ask = Chiedi a un adulto responsabile
blocked-lead = Un adulto responsabile può sbloccare questo sito con il suo PIN.
blocked-allow-it = Consenti
blocked-for-hour = Per 1 ora
blocked-always = Sempre
blocked-pin-label = PIN dell'adulto responsabile
blocked-ask-teacher = Chiedi a un insegnante
blocked-lead-teacher = Un insegnante può sbloccare questo sito fino a mezzanotte con il PIN della scuola.
blocked-allow-today = Sblocca per oggi

## Shared buttons

common-cancel = Annulla
common-edit = Modifica
common-delete = Elimina
common-save = Salva
common-undo = Annulla modifica
saved-to-downloads = Salvato in Download come { $fileName }

## Who uses this computer (setup and Family page)

age-child = Un bambino sotto i 13 anni
age-child-rest = : blocca i siti dannosi, i social media, le chat con sconosciuti, gli incontri, le sette, l'esoterismo e la pseudoscienza.
age-teen = Un adolescente
age-teen-rest = : blocca i siti dannosi, le chat con sconosciuti, gli incontri, le sette, l'esoterismo e la pseudoscienza.
age-adult = Adulti
age-adult-rest = : blocca i siti dannosi: pornografia, vendita di droghe e di armi, terrorismo e odio.

## Setup (first run)

setup-title = Ti diamo il benvenuto in Brisk
setup-lang-label = Lingua
setup-portable-note = Copia portatile: per adulti e insegnanti. Per un bambino, installa Brisk e usa Microsoft Family Safety.
setup-who = Chi usa questo computer?
setup-who-lead = Brisk imposta il filtro in base a chi lo usa. Un adulto responsabile può cambiarlo più tardi nelle Impostazioni famiglia.
setup-pin-choose = Scegli il PIN dell'adulto responsabile
setup-pin-again = Inserisci di nuovo il PIN
setup-pin-lead = Da 4 a 6 cifre. Ti servirà per cambiare le impostazioni o sbloccare un sito bloccato.
setup-pin-again-lead = Per controllare che sia giusto.
setup-change-age = Cambia chi usa questo computer
setup-pin-mismatch = I PIN non corrispondono. Riprova.
setup-pin-label = PIN dell'adulto responsabile
setup-pin-again-label = Ripeti il PIN dell'adulto responsabile
setup-pin-not-saved = Non è stato possibile salvare quel PIN. Provane un altro.

## Family page

family-title = Impostazioni famiglia
family-enter-pin = Inserisci il PIN dell'adulto responsabile.
family-pin-label = PIN dell'adulto responsabile
family-enter-pin-school = Inserisci il PIN della scuola.
family-who = Chi usa questo computer
family-age-confirm = Gli interruttori dei siti social e dei tipi di sito verranno reimpostati. Continuare?
family-continue = Continua
family-social = Siti social
family-social-lead = Attiva solo i siti che questo computer può usare.
family-kinds = Tipi di sito
family-kinds-lead = Attiva solo i tipi di sito che questo computer può usare.
family-dns = Filtro di rete (DNS)
family-dns-clean-line = Blocca la pornografia e filtra i risultati di ricerca, a livello di rete. Consigliato.
family-dns-cloudflare-line = Blocca la pornografia e i malware noti a livello di rete.
family-dns-off = Disattivato
family-dns-off-line = Usa le normali impostazioni di rete di questo computer. L'elenco di Brisk resta attivo.
family-dns-footnote = Una modifica del filtro di rete si applica al prossimo avvio di Brisk.
family-lists = Elenchi di siti dannosi di Brisk
family-lists-switch = Blocca i siti presenti negli elenchi di siti dannosi di Brisk
family-ads = Pubblicità e tracker
family-ads-switch = Blocca pubblicità e tracker
family-ads-allowed = Siti in cui la pubblicità è consentita
family-ads-placeholder = Aggiungi un sito, come news.example
family-allowed = Sempre consentiti
family-allowed-placeholder = Aggiungi un sito, come school.example
family-blocked = Sempre bloccati
family-blocked-placeholder = Aggiungi un sito, come games.example
family-remove = Rimuovi
family-remove-site = Rimuovi { $site }
family-none = Nessuno
family-add = Aggiungi
family-change-pin = Cambia PIN
family-new-pin-line = Inserisci un nuovo PIN da 4 a 6 cifre.
family-new-pin-label = Nuovo PIN
family-pin-changed = PIN cambiato.
family-stats = Pagine bloccate, ultimi 7 giorni
family-about = Informazioni su queste impostazioni
family-set-up = Impostazioni configurate: { $date }
family-list-updated = Elenco aggiornato: { $date }
family-list-not-yet = Elenco aggiornato: non ancora
family-limits = Cosa Brisk non può fare: protegge solo la navigazione all'interno di Brisk. Un bambino che usa un altro browser lo aggira; abbinarlo a Microsoft Family Safety (che può limitare l'account Windows di un bambino alle app approvate) chiude questa falla. Alcuni contenuti dannosi sui social media, sui servizi di hosting di immagini e sui siti appena creati possono sfuggire al filtro per dominio. Gli elenchi dei siti di abusi sessuali su minori vengono forniti solo a organizzazioni verificate, quindi Brisk non può includerne uno; il suo elenco di pornografia e il filtro di rete per la famiglia coprono questi siti. Un bambino che elimina la cartella dei dati di Brisk reimposta le impostazioni famiglia: il filtro torna al livello più rigido, ma la prossima persona che apre Brisk sceglie il PIN. La pagina famiglia mostra la data dell'ultimo ripristino delle impostazioni, così un adulto responsabile se ne accorge.
family-limits-linux = Cosa Brisk non può fare: protegge solo la navigazione all'interno di Brisk. Uno studente che usa un altro browser lo aggira, quindi rimuovi gli altri browser e dai a ogni studente un account standard, non da amministratore.
family-school-managed = Le impostazioni di questo computer vengono dalla tua scuola. Chiedi al servizio informatico della scuola di modificarle.
family-school-unreadable = Le impostazioni scolastiche di questo computer non si possono leggere, quindi valgono quelle più rigide. Rivolgiti al servizio informatico della scuola.
family-data-note = Eliminare la cartella dei dati di Brisk reimposta queste impostazioni ed elimina note, promemoria e disegni.

## Side panel: notes

panel-title = Pannello laterale
panel-notes = Note
panel-reminders = Promemoria
notes-too-long = Questa nota è troppo lunga. Le note possono avere fino a 20.000 caratteri.
notes-this-page = Questa pagina
notes-all = Tutte le note
notes-box-label = Nota
notes-new = Nuova nota
notes-search = Cerca nelle note
notes-export-md = Esporta come .md
notes-export-txt = Esporta come .txt
notes-deleted = Nota eliminata.
notes-empty-page = Ancora nessuna nota su questa pagina.
notes-this-site = Questo sito
notes-unattached = Non collegata a una pagina
notes-placeholder-page = Scrivi una nota su questa pagina
notes-placeholder = Scrivi una nota
notes-no-match = Nessuna nota corrisponde.
notes-none = Ancora nessuna nota.

## Side panel: reminders

reminders-due = Persi o in scadenza
reminders-upcoming = In arrivo
reminders-done-heading = Completati
reminders-title-label = Ricordami di
reminders-when = Quando
reminders-link-page = Collega questa pagina
reminders-add = Aggiungi promemoria
reminders-pick-time = Scegli data e ora.
reminders-not-done = Da fare
reminders-mark-done = Fatto
reminders-none = Nessun promemoria in arrivo.

## Drawings

draw-title = Disegni
draw-new = Nuovo disegno
draw-open = Apri { $name }
draw-edited = Modificato il { $date }
draw-name-label = Nome del disegno
draw-delete-confirm = Eliminare «{ $name }»? L'operazione non si può annullare.
draw-rename = Rinomina
draw-empty = Ancora nessun disegno. Inizia con Nuovo disegno.
draw-default-name = Disegno { $date }
draw-too-big = Questo disegno è troppo grande per essere salvato (oltre 64 MB). Rimuovi alcune immagini.
draw-save-failed = Impossibile salvare. Le ultime modifiche potrebbero andare perse.
draw-saved = Salvato
draw-empty-export = Prima disegna qualcosa.
draw-export-failed = Impossibile esportare.
draw-export-png = Esporta PNG
draw-export-svg = Esporta SVG
draw-done = Fine

## PDF tools: start and toolbar

pdf-title = Strumenti PDF
pdf-dismiss = Ignora
pdf-lead = Modifica, firma, unisci e dividi i PDF. I tuoi file restano su questo computer.
pdf-open = Apri PDF
pdf-open-line = Modifica le pagine, aggiungi testo, compila moduli e firma.
pdf-merge = Unisci PDF
pdf-merge-line = Unisci più PDF in uno solo, nell'ordine in cui li scegli.
pdf-images = Da immagini a PDF
pdf-images-line = Trasforma foto o scansioni in un unico PDF, una pagina ciascuna.
pdf-has-password = Questo PDF ha una password. Le copie che salvi la mantengono.
pdf-rotate-left = Ruota a sinistra
pdf-rotate-left-title = Ruota a sinistra le pagine selezionate
pdf-rotate-right = Ruota a destra
pdf-rotate-right-title = Ruota a destra le pagine selezionate
pdf-delete-title = Elimina le pagine selezionate
pdf-add = Aggiungi PDF
pdf-add-title = Aggiungi in fondo le pagine di altri PDF
pdf-split = Dividi
pdf-to-images = In immagini
pdf-to-images-title = Salva ogni pagina come immagine in Download
pdf-numbers = Numeri di pagina
pdf-watermark = Filigrana
pdf-protect = Proteggi
pdf-compress = Comprimi
pdf-compress-title = Salva una copia più leggera in Download
pdf-save-as = Salva con nome…
pdf-save-title = Salva una copia in Download
pdf-close = Chiudi
pdf-close-unsaved = Chiudere senza salvare?
pdf-pages-label = Pagine
pdf-selected =
    { $count ->
        [one] { $count } selezionata
       *[other] { $count } selezionate
    }
pdf-select-hint = Fai clic sulle pagine per selezionarle
pdf-password-wrong = Quella password non ha funzionato. Riprova.
pdf-password-label = Password
pdf-password-line = Digita la sua password per aprirlo. Brisk mantiene la password in ogni copia che salvi.
pdf-password-open = Apri
pdf-locked-title = { $name } è bloccato
pdf-saved-as = Salvato come { $fileName }.
pdf-saved-images = Immagini salvate in Download, nella cartella { $folder }.
pdf-saved-files = { $count } file salvati in Download: { $names }.
pdf-saved-one = Salvato in Download come { $fileName }.
pdf-compressed = Compresso da { $before } a { $after }. Salvato in Download come { $fileName }.
pdf-not-smaller = Questo PDF non può diventare più piccolo, quindi la copia in Download ({ $fileName }) è uguale.
pdf-size-bytes = { $size } byte
pdf-size-kb = { $size } KB
pdf-size-mb = { NUMBER($size, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB

## PDF tools: forms

pdf-split-title = Dividi in PDF separati
pdf-split-pages = Pagine per ogni file
pdf-split-hint = Lascia vuoto per salvare ogni pagina come file a sé. I file vanno in Download.
pdf-numbers-title = Aggiungi i numeri di pagina
pdf-numbers-submit = Aggiungi numeri
pdf-numbers-start = Inizia da
pdf-numbers-where = Posizione
pdf-pos-bottom-center = In basso, al centro
pdf-pos-bottom-right = In basso, a destra
pdf-pos-top-right = In alto, a destra
pdf-numbers-skip = Salta la prima pagina (copertina)
pdf-numbers-bad = Digita un numero intero da cui iniziare.
pdf-watermark-title = Aggiungi una filigrana
pdf-watermark-submit = Aggiungi filigrana
pdf-watermark-text = Testo
pdf-watermark-strength = Intensità
pdf-strength-light = Leggera
pdf-strength-medium = Media
pdf-strength-strong = Forte
pdf-watermark-placeholder = BOZZA
pdf-watermark-empty = Digita il testo della filigrana.
pdf-protect-title = Proteggi con una password
pdf-protect-submit = Salva copia protetta
pdf-protect-again = Digitala di nuovo
pdf-protect-hint = Una copia protetta va in Download. Nessuno può aprirla senza questa password, e Brisk non può recuperarne una dimenticata.
pdf-protect-empty = Digita una password.
pdf-protect-mismatch = Le due password sono diverse.

## PDF tools: page editor and grid

pdf-tool-text = Testo
pdf-tool-image = Immagine
pdf-tool-highlight = Evidenzia
pdf-tool-draw = Disegna
pdf-tool-sign = Firma
pdf-tool-fields = Campi modulo
pdf-color-black = Nero
pdf-color-blue = Blu
pdf-color-red = Rosso
pdf-all-pages = Tutte le pagine
pdf-prev = Pagina precedente
pdf-next = Pagina successiva
pdf-tools-label = Strumenti di modifica
pdf-colour = Colore
pdf-text-size = Dimensione del testo
pdf-text-to-add = Testo da aggiungere
pdf-size-pt = { $size } pt
pdf-choose-picture = Scegli un'immagine
pdf-page-of = Pagina { $page } di { $count }
pdf-hint-place-sign = Fai clic dove va la firma.
pdf-hint-place-picture = Fai clic dove va l'immagine.
pdf-hint-text = Fai clic dove inizia il testo, scrivi, poi premi Invio.
pdf-hint-image = Scegli un'immagine, poi fai clic dove va.
pdf-hint-highlight = Trascina su ciò che vuoi evidenziare.
pdf-hint-draw = Disegna sulla pagina con il mouse o una penna.
pdf-hint-sign = Disegna, digita o scegli la tua firma.
pdf-hint-fields = Compila i campi a destra. Ogni modifica si applica subito.
pdf-bad-picture = Non è stato possibile usare quell'immagine. Usa un'immagine PNG, JPEG o WebP fino a 20 MB.
pdf-no-fields = Questo PDF non ha campi modulo da compilare.
pdf-sign-draw = Disegna
pdf-sign-type = Digita
pdf-sign-pick = Scegli un'immagine
pdf-sign-pad = Riquadro della firma
pdf-sign-clear = Cancella
pdf-sign-placeholder = Scrivi il tuo nome
pdf-sign-name = Il tuo nome
pdf-sign-use = Usa la firma
pdf-page-n = Pagina { $page }
pdf-page-title = Fai clic per selezionare. Trascina per spostare. Alt+Freccia sinistra o Alt+Freccia destra sposta le pagine selezionate.
pdf-edit-page = Modifica pagina { $page }

# The school file tool (brisk --make-school-file, Linux)
school-file-age = Fascia d'età (scrivi child, teen o adult):
school-file-pin = PIN della scuola (da 8 a 12 cifre):
school-file-pin-again = Lo stesso PIN di nuovo:
school-file-pin-mismatch = I due PIN sono diversi. Non è stato scritto nulla.
school-file-pin-invalid = Un PIN della scuola ha da 8 a 12 cifre. Non è stato scritto nulla.
school-file-written = Scritto { $path }. Copialo in /etc/brisk/school.json su ogni computer.
school-file-cant-write = Impossibile scrivere { $path }: { $error }
