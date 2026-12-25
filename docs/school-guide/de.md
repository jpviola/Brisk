> Übersetzungsentwurf: wartet auf die Durchsicht durch eine Person, die die Sprache spricht.

# Brisk im Computerraum einer Schule

Brisk ist ein Webbrowser, der Seiten für Erwachsene und schädliche Seiten, Werbung und Tracker
blockiert. In einem Computerraum legt eine Einstellungsdatei, `/etc/brisk/school.json`, die
Regeln für alle Schülerinnen und Schüler an diesem Computer fest. Sie können sie nicht ändern.
Mit der PIN des Raums kann eine Lehrkraft eine blockierte Seite an einem Computer bis
Mitternacht freigeben.

## 1. Brisk installieren

Brisk läuft unter Ubuntu 22.04 und 24.04, Debian 12 und Linux Mint 21 und 22 auf 64-Bit-PCs.

    sudo apt install ./brisk_VERSION_amd64.deb

Für Updates über apt fügen Sie die Paketquelle von Brisk einmal auf jedem Computer hinzu:

    wget https://jpviola.github.io/Brisk/brisk-archive-keyring.gpg
    sudo install -m 0644 brisk-archive-keyring.gpg /usr/share/keyrings/
    echo "deb [arch=amd64 signed-by=/usr/share/keyrings/brisk-archive-keyring.gpg] https://jpviola.github.io/Brisk stable main" \
      | sudo tee /etc/apt/sources.list.d/brisk.list

Danach aktualisiert `sudo apt update && sudo apt upgrade` Brisk zusammen mit dem übrigen System.

## 2. Die Raumdatei erstellen

Auf einem beliebigen Computer mit Brisk:

    brisk --make-school-file school.json

Das Programm fragt nach der Altersgruppe der Schülerinnen und Schüler (`child`, `teen` oder
`adult`) und zweimal nach der PIN des Raums. Eine Raum-PIN hat 8 bis 12 Ziffern. Die Datei
speichert nur einen Hash der PIN, nie die PIN selbst.

Um bestimmte Seiten immer zu erlauben oder immer zu blockieren, tragen Sie sie mit einem
Texteditor in die Datei ein:

    "allowed": ["school.example"],
    "blocked": ["games.example"]

## 3. Die Datei auf jeden Computer kopieren

    sudo install -m 0644 -o root school.json /etc/brisk/

Die Datei gehört root: Schülerinnen und Schüler können sie lesen, aber nicht ändern. Brisk liest
sie bei jedem Start. Ist die Datei beschädigt, gelten die strengsten Einstellungen: die
Altersgruppe `child`, keine erlaubten Seiten und keine Lehrkraft-PIN, bis die Datei repariert
ist.

Um die Regeln zu ändern, erstellen Sie eine neue Datei und kopieren sie erneut. Ohne die Datei
arbeitet Brisk wieder wie zu Hause. Beim Entfernen oder vollständigen Löschen (purge) des Pakets
bleibt `/etc/brisk/school.json` erhalten: Sie gehört der Schule, nicht dem Paket.

## 4. Im Raum

- Eine blockierte Seite zeigt „Frag eine Lehrkraft“. Die Lehrkraft gibt die PIN ein und wählt
  „Heute freigeben“: Die Seite öffnet sich an diesem Computer bis Mitternacht oder bis Brisk neu
  startet.
- Die Seite Familieneinstellungen zeigt die Einstellungen des Raums, und niemand kann sie in
  Brisk ändern.

## 5. Brisk zum einzigen Browser machen

- Machen Sie Brisk zum Standardbrowser des ganzen Computers:

      sudo update-alternatives --set x-www-browser /usr/bin/brisk

  und für jedes Schülerkonto:

      xdg-settings set default-web-browser brisk.desktop

- Entfernen Sie die anderen Browser, zum Beispiel `sudo apt remove firefox` (unter Ubuntu auch
  `sudo snap remove firefox`).
- Geben Sie Schülerinnen und Schülern Standardkonten, keine Administratorkonten, damit sie
  keinen anderen Browser installieren und `/etc` nicht ändern können.

## 6. Bekannte Grenzen

- **Die PIN kann erraten werden.** Schülerinnen und Schüler können die Raumdatei lesen, weil
  Brisk unter ihrem Konto läuft. Wer sie kopiert, kann an einem anderen Computer PINs
  ausprobieren. Die Sperre nach Fehlversuchen bremst nur das Raten an der Tastatur, und ein
  Neustart hebt sie auf. Deshalb haben Raum-PINs 8 bis 12 Ziffern. Selbst eine erratene PIN gibt
  nur eine Seite frei, an einem Computer, bis Mitternacht oder zum nächsten Neustart. Die Regeln
  des Raums ändert sie nie.
- **Brisk schützt nur das Surfen in Brisk.** Entfernen Sie andere Browser und verwenden Sie
  Standardkonten.
- **Ein gemeinsames Schülerkonto teilt Notizen und Zeichnungen.** Wenn das wichtig ist, geben Sie
  jeder Klasse oder jedem Kind ein eigenes Konto.
