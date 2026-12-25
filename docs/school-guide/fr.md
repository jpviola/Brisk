> Brouillon de traduction : en attente de relecture par une personne qui parle la langue.

# Brisk dans une salle informatique scolaire

Brisk est un navigateur web qui bloque les sites pour adultes et dangereux, les publicités et
les traceurs. Dans une salle informatique, un fichier de réglages, `/etc/brisk/school.json`,
fixe les règles pour tous les élèves de cet ordinateur. Les élèves ne peuvent pas le modifier.
Avec le code PIN de la salle, un enseignant peut débloquer un site sur un ordinateur jusqu'à
minuit.

## 1. Installer Brisk

Brisk fonctionne sous Ubuntu 22.04 et 24.04, Debian 12 et Linux Mint 21 et 22, sur PC 64 bits.

    sudo apt install ./brisk_VERSION_amd64.deb

Pour recevoir les mises à jour par apt, ajoutez une fois la source de Brisk sur chaque
ordinateur :

    wget https://jpviola.github.io/Brisk/brisk-archive-keyring.gpg
    sudo install -m 0644 brisk-archive-keyring.gpg /usr/share/keyrings/
    echo "deb [arch=amd64 signed-by=/usr/share/keyrings/brisk-archive-keyring.gpg] https://jpviola.github.io/Brisk stable main" \
      | sudo tee /etc/apt/sources.list.d/brisk.list

Ensuite, `sudo apt update && sudo apt upgrade` met Brisk à jour avec le reste du système.

## 2. Créer le fichier de la salle

Sur n'importe quel ordinateur où Brisk est installé :

    brisk --make-school-file school.json

Il demande la tranche d'âge des élèves (`child`, `teen` ou `adult`) et le code PIN de la salle,
deux fois. Un code PIN de salle compte de 8 à 12 chiffres. Le fichier ne garde qu'une empreinte
(hash) du code, jamais le code lui-même.

Pour toujours autoriser ou toujours bloquer certains sites, ajoutez-les au fichier avec un
éditeur de texte :

    "allowed": ["school.example"],
    "blocked": ["games.example"]

## 3. Copier le fichier sur chaque ordinateur

    sudo install -m 0644 -o root school.json /etc/brisk/

Le fichier appartient à root : les élèves peuvent le lire, mais pas le modifier. Brisk le lit à
chaque démarrage. Si le fichier est endommagé, Brisk applique les réglages les plus stricts : la
tranche d'âge `child`, aucun site autorisé et aucun code enseignant, jusqu'à ce que le fichier
soit corrigé.

Pour changer les règles, créez un nouveau fichier et copiez-le à nouveau. Supprimer le fichier
ramène Brisk à un usage familial ordinaire. Désinstaller ou purger le paquet conserve
`/etc/brisk/school.json` : c'est le fichier de l'école, pas celui du paquet.

## 4. Dans la salle

- Une page bloquée affiche « Demandez à un enseignant ». L'enseignant tape le code PIN et
  choisit « Débloquer aujourd'hui » : ce site s'ouvre sur cet ordinateur jusqu'à minuit, ou
  jusqu'au redémarrage de Brisk.
- La page Paramètres familiaux montre les réglages de la salle, et personne ne peut les modifier
  dans Brisk.

## 5. Faire de Brisk le seul navigateur

- Faites de Brisk le navigateur par défaut de tout l'ordinateur :

      sudo update-alternatives --set x-www-browser /usr/bin/brisk

  et de chaque compte élève :

      xdg-settings set default-web-browser brisk.desktop

- Supprimez les autres navigateurs, par exemple `sudo apt remove firefox` (sous Ubuntu, aussi
  `sudo snap remove firefox`).
- Donnez aux élèves des comptes standard, pas administrateur, pour qu'ils ne puissent ni
  installer un autre navigateur ni modifier `/etc`.

## 6. Limites connues

- **Le code PIN peut être deviné.** Les élèves peuvent lire le fichier de la salle, car Brisk
  tourne avec leur compte. Un élève qui le copie peut essayer des codes sur un autre ordinateur.
  Le blocage après plusieurs essais ne ralentit que les essais au clavier, et un redémarrage
  l'efface. C'est pourquoi les codes de salle comptent de 8 à 12 chiffres. Même deviné, un code
  ne débloque qu'un site, sur un ordinateur, jusqu'à minuit ou au prochain redémarrage. Il ne
  change jamais les règles de la salle.
- **Brisk protège uniquement la navigation dans Brisk.** Supprimez les autres navigateurs et
  utilisez des comptes standard.
- **Un compte élève partagé partage les notes et les dessins.** Si cela compte, donnez à chaque
  classe ou élève son propre compte.
