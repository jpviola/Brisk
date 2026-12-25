> Bozza di traduzione: in attesa della revisione di una persona che parla la lingua.

# Brisk in un'aula di informatica scolastica

Brisk è un browser web che blocca siti per adulti e dannosi, pubblicità e tracker. In un'aula
di informatica, un file di impostazioni, `/etc/brisk/school.json`, fissa le regole per tutti
gli studenti di quel computer. Gli studenti non possono modificarlo. Con il PIN dell'aula, un
insegnante può sbloccare un sito su un computer fino a mezzanotte.

## 1. Installare Brisk

Brisk funziona su Ubuntu 22.04 e 24.04, Debian 12 e Linux Mint 21 e 22, su PC a 64 bit.

    sudo apt install ./brisk_VERSION_amd64.deb

Per ricevere gli aggiornamenti tramite apt, aggiungi una volta la sorgente di Brisk su ogni
computer:

    wget https://jpviola.github.io/Brisk/brisk-archive-keyring.gpg
    sudo install -m 0644 brisk-archive-keyring.gpg /usr/share/keyrings/
    echo "deb [arch=amd64 signed-by=/usr/share/keyrings/brisk-archive-keyring.gpg] https://jpviola.github.io/Brisk stable main" \
      | sudo tee /etc/apt/sources.list.d/brisk.list

Da quel momento, `sudo apt update && sudo apt upgrade` aggiorna Brisk insieme al resto del
sistema.

## 2. Creare il file dell'aula

Su un qualsiasi computer con Brisk:

    brisk --make-school-file school.json

Chiede la fascia d'età degli studenti (`child`, `teen` o `adult`) e il PIN dell'aula, due
volte. Un PIN d'aula ha da 8 a 12 cifre. Il file conserva solo un hash del PIN, mai il PIN.

Per consentire o bloccare sempre alcuni siti, aggiungili al file con un editor di testo:

    "allowed": ["school.example"],
    "blocked": ["games.example"]

## 3. Copiare il file su ogni computer

    sudo install -m 0644 -o root school.json /etc/brisk/

Il file appartiene a root: gli studenti possono leggerlo ma non modificarlo. Brisk lo legge a
ogni avvio. Se il file è danneggiato, Brisk usa le impostazioni più rigide: la fascia d'età
`child`, nessun sito consentito e nessun PIN dell'insegnante, finché il file non viene
corretto.

Per cambiare le regole, crea un nuovo file e copialo di nuovo. Togliere il file riporta Brisk
all'uso domestico normale. Rimuovere o eliminare del tutto (purge) il pacchetto conserva
`/etc/brisk/school.json`: è il file della scuola, non del pacchetto.

## 4. In aula

- Una pagina bloccata dice "Chiedi a un insegnante". L'insegnante digita il PIN e sceglie
  "Sblocca per oggi": quel sito si apre su quel computer fino a mezzanotte o fino al riavvio di
  Brisk.
- La pagina Impostazioni famiglia mostra le impostazioni dell'aula, e nessuno può modificarle in
  Brisk.

## 5. Rendere Brisk l'unico browser

- Rendi Brisk il browser predefinito dell'intero computer:

      sudo update-alternatives --set x-www-browser /usr/bin/brisk

  e di ogni account studente:

      xdg-settings set default-web-browser brisk.desktop

- Rimuovi gli altri browser, per esempio `sudo apt remove firefox` (su Ubuntu anche
  `sudo snap remove firefox`).
- Dai agli studenti account standard, non da amministratore, così non possono installare un
  altro browser né modificare `/etc`.

## 6. Limiti noti

- **Il PIN si può indovinare.** Gli studenti possono leggere il file dell'aula, perché Brisk
  funziona con il loro account. Chi lo copia può provare dei PIN su un altro computer. Il blocco
  dopo troppi tentativi rallenta solo i tentativi alla tastiera, e un riavvio lo azzera. Per
  questo i PIN d'aula hanno da 8 a 12 cifre. Anche un PIN indovinato sblocca solo un sito, su un
  computer, fino a mezzanotte o al riavvio successivo. Non cambia mai le regole dell'aula.
- **Brisk protegge solo la navigazione in Brisk.** Rimuovi gli altri browser e usa account
  standard.
- **Un account studente condiviso condivide note e disegni.** Se è importante, dai a ogni
  classe o studente il proprio account.
