# Deutsch (du): alle Meldungen aus en.ftl, mit denselben Variablen. Entwurf: wartet auf die Prüfung.
# „Parent“ heißt hier immer „verantwortliche erwachsene Person“; ihre PIN heißt kurz „Erwachsenen-PIN“.

## Language

lang-menu = Sprache…
restart-chromium = Die Menüs von Chromium ändern sich, wenn Brisk neu startet.

## Shell (Rust): reminders

rust-reminder-in-past = Wähle eine Zeit, die nach jetzt liegt.
rust-reminder-empty = Schreib, woran du erinnert werden möchtest.
rust-reminder-too-long = Die Erinnerung darf höchstens 200 Zeichen lang sein.
rust-reminder-not-found = Diese Erinnerung wurde gelöscht.
rust-reminder-not-saved = Die Erinnerung konnte nicht gespeichert werden. Versuch es noch einmal.
rust-toast-reminder = Erinnerung
rust-toast-open = Öffnen
rust-toast-dismiss = Ausblenden
rust-sandbox-missing = Brisk kann nicht starten: Die Sandbox für Webseiten ist auf diesem Computer nicht verfügbar.

## Shell (Rust): kinds of site on the Family page

rust-kind-porn = Pornografie
rust-kind-drugs = Drogenhandel
rust-kind-weapons = Waffenhandel
rust-kind-terrorism = Terrorismus
rust-kind-hate = Hass
rust-kind-dating = Dating
rust-kind-strangers = Chat mit Fremden
rust-kind-cults = Sekten und fanatische Gruppen
rust-kind-esoteric = Esoterik und New Age
rust-kind-pseudoscience = Pseudowissenschaft und Paranormales

## Shell (Rust): address bar, notes, shortcut

rust-search-for = Nach { $query } suchen
rust-notes-export-title = Brisk-Notizen
rust-notes-export-file = Brisk-Notizen { $date }
rust-notes-unattached = Keiner Seite zugeordnet
rust-shortcut-description = Brisk-Webbrowser

## Shell (Rust): PDF tools

rust-pdf-missing-part = Die PDF-Werkzeuge können nicht starten, weil ein Teil von Brisk fehlt. Installiere Brisk neu, dann klappt es wieder.
rust-pdf-went-wrong = Bei diesem PDF ist etwas schiefgegangen. Versuch es noch einmal.
rust-pdf-no-downloads = Dieser Computer hat keinen Ordner „Downloads“, deshalb kann nichts gespeichert werden.
rust-pdf-merge-protected = { $name } ist geschützt. Öffne es zuerst allein und füge dann die anderen PDFs hinzu.
rust-pdf-dialog-open = PDF öffnen
rust-pdf-dialog-add = PDFs hinzufügen
rust-pdf-dialog-merge = Wähle die PDFs zum Zusammenfügen, in der gewünschten Reihenfolge
rust-pdf-dialog-pictures = Wähle Bilder für das PDF
rust-pdf-dialog-save-as = PDF speichern unter
rust-pdf-filter-pdf = PDF-Dateien
rust-pdf-filter-pictures = Bilder
rust-pdf-busy-making-pdf = PDF wird erstellt…
rust-pdf-busy-merging = Wird zusammengefügt…
rust-pdf-busy-working = Wird bearbeitet…
rust-pdf-busy-undoing = Wird rückgängig gemacht…
rust-pdf-busy-reading-form = Formular wird gelesen…
rust-pdf-busy-saving = Wird gespeichert…
rust-pdf-busy-splitting = Wird aufgeteilt…
rust-pdf-busy-making-pictures = Bilder werden erstellt…
rust-pdf-busy-protecting = Wird geschützt…
rust-pdf-busy-compressing = Wird komprimiert…
rust-pdf-busy-opening = Wird geöffnet…
rust-pdf-name-document = Dokument
rust-pdf-name-edited = bearbeitet
rust-pdf-name-protected = geschützt
rust-pdf-name-compressed = komprimiert
rust-pdf-name-images = Bilder
rust-pdf-name-page = Seite { $page }
rust-pdf-name-pages = Seiten { $first }-{ $last }
rust-pdf-name-no-pages = keine Seiten
rust-pdf-too-large = Dieses PDF ist größer als 500 MB, mehr als Brisk öffnen kann.
rust-pdf-too-many-pages = Dieses PDF hat mehr als 2.000 Seiten, mehr als Brisk öffnen kann.
rust-pdf-locked = Dieses PDF ist gesperrt. Gib sein Passwort ein, um es zu öffnen.
rust-pdf-not-pdf = Diese Datei ist kein PDF.
rust-pdf-damaged = Dieses PDF ist beschädigt, deshalb kann Brisk es nicht öffnen.
rust-pdf-not-open = Diese Seite oder dieses Dokument ist nicht mehr geöffnet.
rust-pdf-io = Brisk konnte diese Datei nicht lesen oder speichern.
rust-pdf-last-page = Ein PDF braucht mindestens eine Seite, deshalb kann Brisk nicht alle löschen.
rust-pdf-bad-image = Verwende ein PNG-, JPEG- oder WebP-Bild mit höchstens 20 MB.
rust-pdf-bad-command = Brisk konnte diese Änderung nicht vornehmen. Prüfe deine Eingabe und versuch es noch einmal.
rust-pdf-range-not-a-range = „{ $part }“ ist weder eine Seite noch ein Bereich wie 2-5.
rust-pdf-range-zero = Seitenzahlen beginnen bei 1.
rust-pdf-range-no-such-page =
    { $count ->
        [one] Dieses PDF hat 1 Seite, es gibt also keine Seite { $page }.
       *[other] Dieses PDF hat { $count } Seiten, es gibt also keine Seite { $page }.
    }
rust-pdf-range-backwards = „{ $part }“ läuft rückwärts. Schreib die kleinere Seitenzahl zuerst.
rust-pdf-range-empty = Gib Seiten oder Bereiche ein, zum Beispiel 1-3, 5.

## Top bar

topbar-tabs-label = Tabs
topbar-new-tab = Neuer Tab
topbar-new-tab-title = Neuer Tab (Strg+T)
topbar-address-placeholder = Suchbegriff oder Webadresse eingeben
topbar-address-label = Adress- und Suchleiste
topbar-find-placeholder = Auf der Seite suchen
topbar-find-close = Suchleiste schließen
topbar-find-close-title = Suchleiste schließen (Esc)
topbar-nav-label = Navigation
topbar-back = Zurück
topbar-back-title = Zurück (Alt+Links)
topbar-forward = Vorwärts
topbar-forward-title = Vorwärts (Alt+Rechts)
topbar-reload = Neu laden
topbar-reload-title = Neu laden (F5)
topbar-stop = Stopp
topbar-stop-title = Stopp (Esc)
topbar-tools-label = Werkzeuge
topbar-menu = Menü
topbar-suggestions-label = Vorschläge
tab-close = Tab schließen
tab-close-title = Tab schließen (Strg+W)

## Top bar: ⋯ menu

menu-family = Familieneinstellungen
menu-desktop = Brisk zum Desktop hinzufügen
menu-allow-ads = Website funktioniert nicht? Werbung hier erlauben…
menu-ads-allowed = Werbung ist hier erlaubt
lang-follow-windows = Wie Windows
lang-follow-system = Wie das System
lang-list-label = Sprache

## Top bar: allow ads with a PIN

adspin-heading = Werbung auf { $site } erlauben?
adspin-line = Dafür ist die PIN einer verantwortlichen erwachsenen Person nötig.
adspin-pin-label = Erwachsenen-PIN

## PIN pad (shared)

pin-label = PIN
pin-ok = OK
pin-delete = Letzte Ziffer löschen
pin-wrong = Falsche PIN
pin-label-school = Schul-PIN
pin-room-hint = 8 bis 12 Ziffern
pin-locked =
    { $minutes ->
        [one] Zu viele Versuche. Versuch es in 1 Minute noch einmal
       *[other] Zu viele Versuche. Versuch es in { $minutes } Minuten noch einmal
    }

## Top bar: Lens

lens-faith = Glaube: { $tradition }
lens-tradition-catholic = Katholisch
lens-tradition-christian = Christlich
lens-tradition-jewish = Jüdisch
lens-tradition-muslim = Muslimisch
lens-tradition-hindu = Hinduistisch
lens-tradition-buddhist = Buddhistisch
lens-tradition-sikh = Sikh
lens-tradition-bahai = Bahá'í
lens-tradition-shinto = Shintoistisch
lens-tradition-taoist = Taoistisch
lens-tradition-confucian = Konfuzianisch
lens-tradition-jain = Jainistisch
lens-tag-educational = Lehrreich
lens-tag-positive = Positiv
lens-tag-family-friendly = Familienfreundlich
lens-tag-ad-heavy = Viel Werbung
lens-tag-untrusted = Bekannt für Betrug oder Falschinformationen
lens-and = { $first } und { $second }
lens-but = { $good }, aber { $bad }
lens-rated-heading = Von Brisk bewertet
lens-rated-name = Von Brisk bewertet: { $tags }
lens-caution-heading = Vorsicht auf dieser Website
lens-mixed-heading = Die Inhalte dieser Website sind sehr unterschiedlich
lens-mixed-detail = Brisk bewertet keine Websites, deren Seiten sich so stark unterscheiden.
lens-unknown-heading = Noch nicht von Brisk bewertet
lens-unknown-detail = Das heißt nicht, dass sie gut oder schlecht ist.
lens-note = Bewertungen beschreiben die Website, nicht jede einzelne Seite.
lens-list-date = Liste von Brisk, aktualisiert am { $date }
lens-suggest = Änderung vorschlagen

## Top bar: updates

update-ready = Brisk { $version } ist bereit.
update-download = Herunterladen
update-now = Jetzt aktualisieren
update-later = Später
update-progress = Update wird heruntergeladen… { $percent } %
update-installing = Windows fragt nach der Erlaubnis eines Administrators, um es zu installieren.
update-failed = Das Update konnte nicht heruntergeladen werden. Brisk versucht es später noch einmal.
update-close = Schließen

## Top bar: tools

tools-edit-pdf = PDF bearbeiten
tools-edit-pdf-title = Dieses PDF in den PDF-Werkzeugen öffnen
tools-notes = Notizen
tools-reminders = Erinnerungen
tools-reminders-due = Erinnerungen, { $count } verpasst oder fällig
tools-draw = Zeichnen
tools-pdf = PDF

## New tab page

newtab-search = Suchbegriff oder Webadresse eingeben
newtab-most-visited = Meistbesucht
newtab-tools-hint = Notizen, Erinnerungen, Zeichnen und PDF findest du oben in der Leiste.
newtab-got-it = Verstanden

## Block screen

blocked-title = Seite nicht verfügbar
blocked-heading-social = Soziale Medien sind auf diesem Computer ausgeschaltet
blocked-heading-porn = Diese Website zeigt Pornografie
blocked-heading-drugs = Diese Website verkauft Drogen
blocked-heading-weapons = Diese Website verkauft Waffen oder erklärt, wie man sie baut
blocked-heading-terrorism = Diese Website wirbt für Terrorismus
blocked-heading-hate = Diese Website verbreitet Hass
blocked-heading-dating = Dating-Websites sind auf diesem Computer ausgeschaltet
blocked-heading-strangers = Chats mit Fremden sind auf diesem Computer ausgeschaltet
blocked-heading-cults = Websites von Sekten und fanatischen Gruppen sind auf diesem Computer ausgeschaltet
blocked-heading-esoteric = Websites über Esoterik und New Age sind auf diesem Computer ausgeschaltet
blocked-heading-pseudoscience = Websites über Pseudowissenschaft und Paranormales sind auf diesem Computer ausgeschaltet
blocked-heading-default = Diese Seite ist in Brisk nicht verfügbar
blocked-ask = Frag eine verantwortliche erwachsene Person
blocked-lead = Eine verantwortliche erwachsene Person kann diese Website mit ihrer PIN freigeben.
blocked-allow-it = Freigeben
blocked-for-hour = Für 1 Stunde
blocked-always = Immer
blocked-pin-label = Erwachsenen-PIN
blocked-ask-teacher = Frag eine Lehrkraft
blocked-lead-teacher = Eine Lehrkraft kann diese Website mit der Schul-PIN bis Mitternacht freigeben.
blocked-allow-today = Heute freigeben

## Shared buttons

common-cancel = Abbrechen
common-edit = Bearbeiten
common-delete = Löschen
common-save = Speichern
common-undo = Rückgängig
saved-to-downloads = In „Downloads“ gespeichert als { $fileName }

## Who uses this computer (setup and Family page)

age-child = Ein Kind unter 13
age-child-rest = : blockiert schädliche Websites, soziale Medien, Chats mit Fremden, Dating, Sekten, Esoterik und Pseudowissenschaft.
age-teen = Ein Teenager
age-teen-rest = : blockiert schädliche Websites, Chats mit Fremden, Dating, Sekten, Esoterik und Pseudowissenschaft.
age-adult = Erwachsene
age-adult-rest = : blockiert schädliche Websites: Pornografie, Drogen- und Waffenhandel, Terrorismus und Hass.

## Setup (first run)

setup-title = Willkommen bei Brisk
setup-lang-label = Sprache
setup-portable-note = Portable Version: für Erwachsene und Lehrkräfte. Für ein Kind installiere Brisk und nutze Microsoft Family Safety.
setup-who = Wer nutzt diesen Computer?
setup-who-lead = Brisk stellt seinen Filter darauf ein. Eine verantwortliche erwachsene Person kann das später in den Familieneinstellungen ändern.
setup-pin-choose = Wähle eine Erwachsenen-PIN
setup-pin-again = Gib die PIN noch einmal ein
setup-pin-lead = 4 bis 6 Ziffern. Du brauchst sie, um Einstellungen zu ändern oder eine gesperrte Website freizugeben.
setup-pin-again-lead = Zur Kontrolle.
setup-change-age = Ändern, wer diesen Computer nutzt
setup-pin-mismatch = Die PINs stimmen nicht überein. Versuch es noch einmal.
setup-pin-label = Erwachsenen-PIN
setup-pin-again-label = Erwachsenen-PIN wiederholen
setup-pin-not-saved = Diese PIN konnte nicht gespeichert werden. Versuch eine andere.

## Family page

family-title = Familieneinstellungen
family-enter-pin = Gib die Erwachsenen-PIN ein.
family-pin-label = Erwachsenen-PIN
family-enter-pin-school = Gib die Schul-PIN ein.
family-who = Wer diesen Computer nutzt
family-age-confirm = Damit werden die Schalter für soziale Websites und Arten von Websites zurückgesetzt. Fortfahren?
family-continue = Fortfahren
family-social = Soziale Websites
family-social-lead = Schalte nur die Websites ein, die dieser Computer nutzen darf.
family-kinds = Arten von Websites
family-kinds-lead = Schalte nur die Arten von Websites ein, die dieser Computer nutzen darf.
family-dns = Netzwerkfilter (DNS)
family-dns-clean-line = Blockiert Pornografie und filtert Suchergebnisse, schon auf Netzwerkebene. Empfohlen.
family-dns-cloudflare-line = Blockiert Pornografie und bekannte Schadsoftware auf Netzwerkebene.
family-dns-off = Aus
family-dns-off-line = Verwendet die üblichen Netzwerkeinstellungen dieses Computers. Die eigene Liste von Brisk gilt weiterhin.
family-dns-footnote = Eine Änderung des Netzwerkfilters gilt ab dem nächsten Start von Brisk.
family-lists = Listen schädlicher Websites von Brisk
family-lists-switch = Websites auf den Brisk-Listen schädlicher Websites blockieren
family-ads = Werbung und Tracker
family-ads-switch = Werbung und Tracker blockieren
family-ads-allowed = Websites, auf denen Werbung erlaubt ist
family-ads-placeholder = Website hinzufügen, z. B. news.example
family-allowed = Immer erlaubt
family-allowed-placeholder = Website hinzufügen, z. B. school.example
family-blocked = Immer blockiert
family-blocked-placeholder = Website hinzufügen, z. B. games.example
family-remove = Entfernen
family-remove-site = { $site } entfernen
family-none = Keine
family-add = Hinzufügen
family-change-pin = PIN ändern
family-new-pin-line = Gib eine neue PIN mit 4 bis 6 Ziffern ein.
family-new-pin-label = Neue PIN
family-pin-changed = PIN geändert.
family-stats = Blockierte Seiten, letzte 7 Tage
family-about = Über diese Einstellungen
family-set-up = Einstellungen eingerichtet: { $date }
family-list-updated = Liste aktualisiert: { $date }
family-list-not-yet = Liste aktualisiert: noch nicht
family-limits = Was Brisk nicht kann: Es schützt nur das Surfen in Brisk. Ein Kind, das einen anderen Browser nutzt, umgeht es; zusammen mit Microsoft Family Safety (das das Windows-Konto eines Kindes auf freigegebene Apps beschränken kann) schließt sich diese Lücke. Manche schädlichen Inhalte in sozialen Medien, bei Bilder-Hostern und auf ganz neuen Websites kommen an einem Domain-Filter vorbei. Listen von Websites mit Darstellungen sexuellen Kindesmissbrauchs erhalten nur geprüfte Organisationen, deshalb kann Brisk keine solche Liste enthalten; seine Pornografie-Liste und der Familien-Netzwerkfilter decken diese Websites ab. Löscht ein Kind den Datenordner von Brisk, werden die Familieneinstellungen zurückgesetzt: Der Filter ist dann wieder am strengsten, aber wer Brisk als Nächstes öffnet, legt die PIN fest. Die Familienseite zeigt das Datum, an dem die Einstellungen zuletzt zurückgesetzt wurden, damit eine verantwortliche erwachsene Person es bemerkt.
family-limits-linux = Was Brisk nicht kann: Es schützt nur das Surfen in Brisk. Wer einen anderen Browser nutzt, umgeht es. Entferne deshalb andere Browser und gib allen Schülerinnen und Schülern ein Standardkonto, kein Administratorkonto.
family-school-managed = Die Einstellungen dieses Computers kommen von deiner Schule. Bitte die IT der Schule, sie zu ändern.
family-school-unreadable = Die Schuleinstellungen dieses Computers lassen sich nicht lesen, deshalb gelten die strengsten Einstellungen. Wende dich an die IT der Schule.
family-data-note = Wenn der Datenordner von Brisk gelöscht wird, werden diese Einstellungen zurückgesetzt und Notizen, Erinnerungen und Zeichnungen gelöscht.

## Side panel: notes

panel-title = Seitenleiste
panel-notes = Notizen
panel-reminders = Erinnerungen
notes-too-long = Diese Notiz ist zu lang. Notizen dürfen bis zu 20.000 Zeichen haben.
notes-this-page = Diese Seite
notes-all = Alle Notizen
notes-box-label = Notiz
notes-new = Neue Notiz
notes-search = Notizen durchsuchen
notes-export-md = Als .md exportieren
notes-export-txt = Als .txt exportieren
notes-deleted = Notiz gelöscht.
notes-empty-page = Noch keine Notizen zu dieser Seite.
notes-this-site = Diese Website
notes-unattached = Keiner Seite zugeordnet
notes-placeholder-page = Schreib eine Notiz zu dieser Seite
notes-placeholder = Schreib eine Notiz
notes-no-match = Keine passenden Notizen.
notes-none = Noch keine Notizen.

## Side panel: reminders

reminders-due = Verpasst oder fällig
reminders-upcoming = Demnächst
reminders-done-heading = Erledigt
reminders-title-label = Erinnere mich an
reminders-when = Wann
reminders-link-page = Diese Seite verknüpfen
reminders-add = Erinnerung hinzufügen
reminders-pick-time = Wähle Datum und Uhrzeit.
reminders-not-done = Nicht erledigt
reminders-mark-done = Erledigt
reminders-none = Keine anstehenden Erinnerungen.

## Drawings

draw-title = Zeichnungen
draw-new = Neue Zeichnung
draw-open = { $name } öffnen
draw-edited = Bearbeitet am { $date }
draw-name-label = Name der Zeichnung
draw-delete-confirm = „{ $name }“ löschen? Das lässt sich nicht rückgängig machen.
draw-rename = Umbenennen
draw-empty = Noch keine Zeichnungen. Beginne eine mit „Neue Zeichnung“.
draw-default-name = Zeichnung { $date }
draw-too-big = Diese Zeichnung ist zu groß zum Speichern (über 64 MB). Entferne einige Bilder.
draw-save-failed = Speichern fehlgeschlagen. Deine letzten Änderungen gehen vielleicht verloren.
draw-saved = Gespeichert
draw-empty-export = Zeichne zuerst etwas.
draw-export-failed = Export fehlgeschlagen.
draw-export-png = Als PNG exportieren
draw-export-svg = Als SVG exportieren
draw-done = Fertig

## PDF tools: start and toolbar

pdf-title = PDF-Werkzeuge
pdf-dismiss = Ausblenden
pdf-lead = PDFs bearbeiten, unterschreiben, zusammenfügen und aufteilen. Deine Dateien bleiben auf diesem Computer.
pdf-open = PDF öffnen
pdf-open-line = Seiten bearbeiten, Text hinzufügen, Formulare ausfüllen und unterschreiben.
pdf-merge = PDFs zusammenfügen
pdf-merge-line = Mehrere PDFs zu einem verbinden, in der Reihenfolge, in der du sie wählst.
pdf-images = Bilder zu PDF
pdf-images-line = Fotos oder Scans in ein PDF umwandeln, eine Seite pro Bild.
pdf-has-password = Dieses PDF hat ein Passwort. Kopien, die du speicherst, behalten es.
pdf-rotate-left = Nach links drehen
pdf-rotate-left-title = Die ausgewählten Seiten nach links drehen
pdf-rotate-right = Nach rechts drehen
pdf-rotate-right-title = Die ausgewählten Seiten nach rechts drehen
pdf-delete-title = Die ausgewählten Seiten löschen
pdf-add = PDFs hinzufügen
pdf-add-title = Seiten aus anderen PDFs am Ende hinzufügen
pdf-split = Aufteilen
pdf-to-images = Als Bilder
pdf-to-images-title = Jede Seite als Bild in „Downloads“ speichern
pdf-numbers = Seitenzahlen
pdf-watermark = Wasserzeichen
pdf-protect = Schützen
pdf-compress = Komprimieren
pdf-compress-title = Eine kleinere Kopie in „Downloads“ speichern
pdf-save-as = Speichern unter…
pdf-save-title = Eine Kopie in „Downloads“ speichern
pdf-close = Schließen
pdf-close-unsaved = Ohne Speichern schließen?
pdf-pages-label = Seiten
pdf-selected = { $count } ausgewählt
pdf-select-hint = Klicke auf Seiten, um sie auszuwählen
pdf-password-wrong = Dieses Passwort hat nicht funktioniert. Versuch es noch einmal.
pdf-password-label = Passwort
pdf-password-line = Gib sein Passwort ein, um es zu öffnen. Brisk behält das Passwort in jeder Kopie, die du speicherst.
pdf-password-open = Öffnen
pdf-locked-title = { $name } ist gesperrt
pdf-saved-as = Gespeichert als { $fileName }.
pdf-saved-images = Die Bilder wurden in „Downloads“ im Ordner { $folder } gespeichert.
pdf-saved-files = { $count } Dateien in „Downloads“ gespeichert: { $names }.
pdf-saved-one = In „Downloads“ gespeichert als { $fileName }.
pdf-compressed = Von { $before } auf { $after } komprimiert. In „Downloads“ gespeichert als { $fileName }.
pdf-not-smaller = Dieses PDF lässt sich nicht weiter verkleinern, deshalb ist die Kopie in „Downloads“ ({ $fileName }) gleich groß.
pdf-size-bytes = { $size } Byte
pdf-size-kb = { $size } KB
pdf-size-mb = { NUMBER($size, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB

## PDF tools: forms

pdf-split-title = In einzelne PDFs aufteilen
pdf-split-pages = Seiten pro Datei
pdf-split-hint = Leer lassen, um jede Seite als eigene Datei zu speichern. Die Dateien landen in „Downloads“.
pdf-numbers-title = Seitenzahlen hinzufügen
pdf-numbers-submit = Zahlen hinzufügen
pdf-numbers-start = Beginnen bei
pdf-numbers-where = Position
pdf-pos-bottom-center = Unten, Mitte
pdf-pos-bottom-right = Unten, rechts
pdf-pos-top-right = Oben, rechts
pdf-numbers-skip = Erste Seite überspringen (Deckblatt)
pdf-numbers-bad = Gib eine ganze Zahl als Startwert ein.
pdf-watermark-title = Wasserzeichen hinzufügen
pdf-watermark-submit = Wasserzeichen hinzufügen
pdf-watermark-text = Text
pdf-watermark-strength = Stärke
pdf-strength-light = Leicht
pdf-strength-medium = Mittel
pdf-strength-strong = Stark
pdf-watermark-placeholder = ENTWURF
pdf-watermark-empty = Gib den Text für das Wasserzeichen ein.
pdf-protect-title = Mit Passwort schützen
pdf-protect-submit = Geschützte Kopie speichern
pdf-protect-again = Noch einmal eingeben
pdf-protect-hint = Eine geschützte Kopie landet in „Downloads“. Niemand kann sie ohne dieses Passwort öffnen, und Brisk kann ein vergessenes Passwort nicht wiederherstellen.
pdf-protect-empty = Gib ein Passwort ein.
pdf-protect-mismatch = Die beiden Passwörter sind verschieden.

## PDF tools: page editor and grid

pdf-tool-text = Text
pdf-tool-image = Bild
pdf-tool-highlight = Markieren
pdf-tool-draw = Zeichnen
pdf-tool-sign = Unterschreiben
pdf-tool-fields = Formularfelder
pdf-color-black = Schwarz
pdf-color-blue = Blau
pdf-color-red = Rot
pdf-all-pages = Alle Seiten
pdf-prev = Vorherige Seite
pdf-next = Nächste Seite
pdf-tools-label = Bearbeitungswerkzeuge
pdf-colour = Farbe
pdf-text-size = Textgröße
pdf-text-to-add = Text zum Einfügen
pdf-size-pt = { $size } pt
pdf-choose-picture = Bild auswählen
pdf-page-of = Seite { $page } von { $count }
pdf-hint-place-sign = Klicke dorthin, wo die Unterschrift hin soll.
pdf-hint-place-picture = Klicke dorthin, wo das Bild hin soll.
pdf-hint-text = Klicke dorthin, wo der Text beginnt, tippe und drücke dann die Eingabetaste.
pdf-hint-image = Wähle ein Bild und klicke dann dorthin, wo es hin soll.
pdf-hint-highlight = Zieh über das, was du markieren möchtest.
pdf-hint-draw = Zeichne mit der Maus oder einem Stift auf die Seite.
pdf-hint-sign = Zeichne, tippe oder wähle deine Unterschrift.
pdf-hint-fields = Füll die Felder rechts aus. Jede Änderung gilt sofort.
pdf-bad-picture = Dieses Bild konnte nicht verwendet werden. Verwende ein PNG-, JPEG- oder WebP-Bild mit höchstens 20 MB.
pdf-no-fields = Dieses PDF hat keine Formularfelder zum Ausfüllen.
pdf-sign-draw = Zeichnen
pdf-sign-type = Tippen
pdf-sign-pick = Bild wählen
pdf-sign-pad = Unterschriftenfeld
pdf-sign-clear = Leeren
pdf-sign-placeholder = Gib deinen Namen ein
pdf-sign-name = Dein Name
pdf-sign-use = Unterschrift verwenden
pdf-page-n = Seite { $page }
pdf-page-title = Klicken zum Auswählen. Ziehen zum Verschieben. Alt+Links oder Alt+Rechts verschiebt die ausgewählten Seiten.
pdf-edit-page = Seite { $page } bearbeiten

# The school file tool (brisk --make-school-file, Linux)
school-file-age = Altersgruppe (child, teen oder adult eingeben):
school-file-pin = Schul-PIN (8 bis 12 Ziffern):
school-file-pin-again = Noch einmal dieselbe PIN:
school-file-pin-mismatch = Die beiden PINs sind verschieden. Es wurde nichts geschrieben.
school-file-pin-invalid = Eine Schul-PIN hat 8 bis 12 Ziffern. Es wurde nichts geschrieben.
school-file-written = { $path } wurde geschrieben. Kopiere die Datei auf jedem Computer nach /etc/brisk/school.json.
school-file-cant-write = { $path } kann nicht geschrieben werden: { $error }
