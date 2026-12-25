# Brisk in a school computer room

Brisk is a web browser that blocks adult and harmful sites, ads and trackers. In a computer
room, one settings file, `/etc/brisk/school.json`, sets the rules for every student on that
computer. Students can't change it. With the room's PIN, a teacher can let one blocked site
through on one computer until midnight.

## 1. Install Brisk

Brisk runs on Ubuntu 22.04 and 24.04, Debian 12 and Linux Mint 21 and 22, on 64-bit PCs.

    sudo apt install ./brisk_VERSION_amd64.deb

To get updates through apt, add Brisk's source once on each computer:

    wget https://jpviola.github.io/Brisk/brisk-archive-keyring.gpg
    sudo install -m 0644 brisk-archive-keyring.gpg /usr/share/keyrings/
    echo "deb [arch=amd64 signed-by=/usr/share/keyrings/brisk-archive-keyring.gpg] https://jpviola.github.io/Brisk stable main" \
      | sudo tee /etc/apt/sources.list.d/brisk.list

After that, `sudo apt update && sudo apt upgrade` updates Brisk with the rest of the system.

## 2. Make the room file

On any computer with Brisk:

    brisk --make-school-file school.json

It asks for the students' age group (`child`, `teen` or `adult`) and the room's PIN, twice.
A room PIN has 8 to 12 digits. The file keeps only a hash of the PIN, never the PIN itself.

To always allow or always block some sites, add them to the file with a text editor:

    "allowed": ["school.example"],
    "blocked": ["games.example"]

## 3. Put the file on each computer

    sudo install -m 0644 -o root school.json /etc/brisk/

The file belongs to root, and students can read it but not change it. Brisk reads it each time
it starts. If the file is damaged, Brisk uses the strictest settings: the `child` age group,
no allowed sites and no teacher PIN, until the file is fixed.

To change the rules, make a new file and copy it again. Removing the file returns Brisk to
ordinary home use. Removing or purging the package keeps `/etc/brisk/school.json`: it is the
school's file, not the package's.

## 4. In the room

- A blocked page says "Ask a teacher". The teacher types the PIN and chooses "Allow today":
  that site opens on that computer until midnight, or until Brisk restarts.
- The Family settings page shows the room's settings, and no one can change them in Brisk.

## 5. Make Brisk the only browser

- Make Brisk the default for the whole computer:

      sudo update-alternatives --set x-www-browser /usr/bin/brisk

  and for each student account:

      xdg-settings set default-web-browser brisk.desktop

- Remove the other browsers, for example `sudo apt remove firefox` (on Ubuntu also
  `sudo snap remove firefox`).
- Give students standard accounts, not administrator accounts, so they can't install
  another browser or change `/etc`.

## 6. Known limits

- **The PIN can be guessed.** Students can read the room file, because Brisk runs as them.
  A student who copies it can try PINs on another computer. The lockout only slows guessing at
  the keyboard, and a restart clears it. That is why room PINs have 8 to 12 digits. Even a
  guessed PIN only lets one site through, on one computer, until midnight or the next restart.
  It never changes the room's rules.
- **Brisk protects browsing in Brisk only.** Remove other browsers and use standard accounts.
- **A shared student account shares notes and drawings.** Give each class or student its own
  account if that matters.
