# Français (vous) : tous les messages de en.ftl, avec les mêmes variables. Brouillon : en attente de relecture.
# Une espace insécable (U+00A0) précède : ; ? ! et %.

## Language

lang-menu = Langue…
restart-chromium = Les menus de Chromium changent au redémarrage de Brisk.

## Shell (Rust): reminders

rust-reminder-in-past = Choisissez une heure plus tardive.
rust-reminder-empty = Écrivez ce qu'il faut vous rappeler.
rust-reminder-too-long = Le rappel doit faire moins de 200 caractères.
rust-reminder-not-found = Ce rappel a été supprimé.
rust-reminder-not-saved = Le rappel n'a pas pu être enregistré. Réessayez.
rust-toast-reminder = Rappel
rust-toast-open = Ouvrir
rust-toast-dismiss = Ignorer
rust-sandbox-missing = Brisk ne peut pas démarrer : l'isolement des pages (sandbox) n'est pas disponible sur cet ordinateur.

## Shell (Rust): kinds of site on the Family page

rust-kind-porn = Pornographie
rust-kind-drugs = Vente de drogues
rust-kind-weapons = Vente d'armes
rust-kind-terrorism = Terrorisme
rust-kind-hate = Haine
rust-kind-dating = Rencontres
rust-kind-strangers = Discussion avec des inconnus
rust-kind-cults = Sectes et groupes fanatiques
rust-kind-esoteric = Ésotérisme et New Age
rust-kind-pseudoscience = Pseudo-sciences et paranormal

## Shell (Rust): address bar, notes, shortcut

rust-search-for = Rechercher { $query }
rust-notes-export-title = Notes Brisk
rust-notes-export-file = Notes Brisk { $date }
rust-notes-unattached = Sans page associée
rust-shortcut-description = Navigateur web Brisk

## Shell (Rust): PDF tools

rust-pdf-missing-part = Les outils PDF ne peuvent pas démarrer, car une partie de Brisk manque. Réinstallez Brisk pour corriger le problème.
rust-pdf-went-wrong = Un problème est survenu avec ce PDF. Réessayez.
rust-pdf-no-downloads = Cet ordinateur n'a pas de dossier Téléchargements : il n'y a donc nulle part où enregistrer.
rust-pdf-merge-protected = { $name } est protégé. Ouvrez-le d'abord seul, puis ajoutez-y les autres PDF.
rust-pdf-dialog-open = Ouvrir un PDF
rust-pdf-dialog-add = Ajouter des PDF
rust-pdf-dialog-merge = Choisissez les PDF à fusionner, dans l'ordre
rust-pdf-dialog-pictures = Choisissez des images pour le PDF
rust-pdf-dialog-save-as = Enregistrer le PDF sous
rust-pdf-filter-pdf = Fichiers PDF
rust-pdf-filter-pictures = Images
rust-pdf-busy-making-pdf = Création du PDF…
rust-pdf-busy-merging = Fusion…
rust-pdf-busy-working = Traitement…
rust-pdf-busy-undoing = Annulation…
rust-pdf-busy-reading-form = Lecture du formulaire…
rust-pdf-busy-saving = Enregistrement…
rust-pdf-busy-splitting = Découpage…
rust-pdf-busy-making-pictures = Création des images…
rust-pdf-busy-protecting = Protection…
rust-pdf-busy-compressing = Compression…
rust-pdf-busy-opening = Ouverture…
rust-pdf-name-document = Document
rust-pdf-name-edited = modifié
rust-pdf-name-protected = protégé
rust-pdf-name-compressed = compressé
rust-pdf-name-images = images
rust-pdf-name-page = page { $page }
rust-pdf-name-pages = pages { $first }-{ $last }
rust-pdf-name-no-pages = aucune page
rust-pdf-too-large = Ce PDF dépasse 500 Mo, plus que ce que Brisk peut ouvrir.
rust-pdf-too-many-pages = Ce PDF a plus de 2 000 pages, plus que ce que Brisk peut ouvrir.
rust-pdf-locked = Ce PDF est verrouillé. Saisissez son mot de passe pour l'ouvrir.
rust-pdf-not-pdf = Ce fichier n'est pas un PDF.
rust-pdf-damaged = Ce PDF est endommagé : Brisk ne peut pas l'ouvrir.
rust-pdf-not-open = Cette page ou ce document n'est plus ouvert.
rust-pdf-io = Brisk n'a pas pu lire ni enregistrer ce fichier.
rust-pdf-last-page = Un PDF doit avoir au moins une page : Brisk ne peut pas toutes les supprimer.
rust-pdf-bad-image = Utilisez une image PNG, JPEG ou WebP de 20 Mo maximum.
rust-pdf-bad-command = Brisk n'a pas pu faire cette modification. Vérifiez ce que vous avez saisi et réessayez.
rust-pdf-range-not-a-range = « { $part } » n'est ni une page ni une plage comme 2-5.
rust-pdf-range-zero = Les numéros de page commencent à 1.
rust-pdf-range-no-such-page =
    { $count ->
        [one] Ce PDF a 1 page : il n'y a donc pas de page { $page }.
       *[other] Ce PDF a { $count } pages : il n'y a donc pas de page { $page }.
    }
rust-pdf-range-backwards = « { $part } » est à l'envers. Écrivez d'abord la plus petite page.
rust-pdf-range-empty = Saisissez des pages ou des plages, comme 1-3, 5.

## Top bar

topbar-tabs-label = Onglets
topbar-new-tab = Nouvel onglet
topbar-new-tab-title = Nouvel onglet (Ctrl+T)
topbar-address-placeholder = Rechercher ou saisir une adresse web
topbar-address-label = Barre d'adresse et de recherche
topbar-find-placeholder = Rechercher dans la page
topbar-find-close = Fermer la barre de recherche
topbar-find-close-title = Fermer la barre de recherche (Échap)
topbar-nav-label = Navigation
topbar-back = Précédent
topbar-back-title = Précédent (Alt+Gauche)
topbar-forward = Suivant
topbar-forward-title = Suivant (Alt+Droite)
topbar-reload = Actualiser
topbar-reload-title = Actualiser (F5)
topbar-stop = Arrêter
topbar-stop-title = Arrêter (Échap)
topbar-tools-label = Outils
topbar-menu = Menu
topbar-suggestions-label = Suggestions
tab-close = Fermer l'onglet
tab-close-title = Fermer l'onglet (Ctrl+W)

## Top bar: ⋯ menu

menu-family = Paramètres familiaux
menu-desktop = Ajouter Brisk au bureau
menu-allow-ads = Le site ne fonctionne pas ? Autoriser les publicités ici…
menu-ads-allowed = Les publicités sont autorisées ici
lang-follow-windows = Comme Windows
lang-follow-system = Comme le système
lang-list-label = Langue

## Top bar: allow ads with a PIN

adspin-heading = Autoriser les publicités sur { $site } ?
adspin-line = Le code PIN d'un adulte responsable est nécessaire.
adspin-pin-label = Code PIN de l'adulte responsable

## PIN pad (shared)

pin-label = Code PIN
pin-ok = OK
pin-delete = Effacer le dernier chiffre
pin-wrong = Code PIN incorrect
pin-label-school = Code PIN de l'école
pin-room-hint = De 8 à 12 chiffres
pin-locked =
    { $minutes ->
        [one] Trop de tentatives. Réessayez dans 1 minute
       *[other] Trop de tentatives. Réessayez dans { $minutes } minutes
    }

## Top bar: Lens

lens-faith = Foi : { $tradition }
lens-tradition-catholic = Catholique
lens-tradition-christian = Chrétienne
lens-tradition-jewish = Juive
lens-tradition-muslim = Musulmane
lens-tradition-hindu = Hindoue
lens-tradition-buddhist = Bouddhiste
lens-tradition-sikh = Sikhe
lens-tradition-bahai = Bahá'íe
lens-tradition-shinto = Shintoïste
lens-tradition-taoist = Taoïste
lens-tradition-confucian = Confucéenne
lens-tradition-jain = Jaïne
lens-tag-educational = Éducatif
lens-tag-positive = Positif
lens-tag-family-friendly = Adapté aux familles
lens-tag-ad-heavy = Beaucoup de publicités
lens-tag-untrusted = Connu pour des arnaques ou de fausses informations
lens-and = { $first } et { $second }
lens-but = { $good }, mais { $bad }
lens-rated-heading = Évalué par Brisk
lens-rated-name = Évalué par Brisk : { $tags }
lens-caution-heading = Prudence sur ce site
lens-mixed-heading = Le contenu de ce site est variable
lens-mixed-detail = Brisk n'évalue pas les sites dont les pages diffèrent autant.
lens-unknown-heading = Pas encore évalué par Brisk
lens-unknown-detail = Cela ne veut dire ni qu'il est bon, ni qu'il est mauvais.
lens-note = Les évaluations décrivent le site, pas chacune de ses pages.
lens-list-date = Liste de Brisk, mise à jour le { $date }
lens-suggest = Proposer une modification

## Top bar: updates

update-ready = Brisk { $version } est prêt.
update-download = Télécharger
update-now = Mettre à jour
update-later = Plus tard
update-progress = Téléchargement de la mise à jour… { $percent } %
update-installing = Windows va demander l'autorisation d'un administrateur pour l'installer.
update-failed = La mise à jour n'a pas pu être téléchargée. Brisk réessaiera plus tard.
update-close = Fermer

## Top bar: tools

tools-edit-pdf = Modifier le PDF
tools-edit-pdf-title = Ouvrir ce PDF dans les outils PDF
tools-notes = Notes
tools-reminders = Rappels
tools-reminders-due = Rappels, { $count } manqués ou à faire
tools-draw = Dessin
tools-pdf = PDF

## New tab page

newtab-search = Rechercher ou saisir une adresse web
newtab-most-visited = Les plus visités
newtab-tools-hint = Notes, Rappels, Dessin et PDF se trouvent dans la barre du haut.
newtab-got-it = J'ai compris

## Block screen

blocked-title = Page non disponible
blocked-heading-social = Les réseaux sociaux sont désactivés sur cet ordinateur
blocked-heading-porn = Ce site montre de la pornographie
blocked-heading-drugs = Ce site vend de la drogue
blocked-heading-weapons = Ce site vend des armes ou explique comment en fabriquer
blocked-heading-terrorism = Ce site fait l'apologie du terrorisme
blocked-heading-hate = Ce site incite à la haine
blocked-heading-dating = Les sites de rencontre sont désactivés sur cet ordinateur
blocked-heading-strangers = La discussion avec des inconnus est désactivée sur cet ordinateur
blocked-heading-cults = Les sites de sectes et de groupes fanatiques sont désactivés sur cet ordinateur
blocked-heading-esoteric = Les sites d'ésotérisme et de New Age sont désactivés sur cet ordinateur
blocked-heading-pseudoscience = Les sites de pseudo-sciences et de paranormal sont désactivés sur cet ordinateur
blocked-heading-default = Cette page n'est pas disponible dans Brisk
blocked-ask = Demandez à un adulte responsable
blocked-lead = Un adulte responsable peut débloquer ce site avec son code PIN.
blocked-allow-it = Débloquer
blocked-for-hour = Pendant 1 heure
blocked-always = Toujours
blocked-pin-label = Code PIN de l'adulte responsable
blocked-ask-teacher = Demandez à un enseignant
blocked-lead-teacher = Un enseignant peut débloquer ce site jusqu'à minuit avec le code PIN de l'école.
blocked-allow-today = Débloquer aujourd'hui

## Shared buttons

common-cancel = Annuler
common-edit = Modifier
common-delete = Supprimer
common-save = Enregistrer
common-undo = Annuler l'action
saved-to-downloads = Enregistré dans Téléchargements sous { $fileName }

## Who uses this computer (setup and Family page)

age-child = Un enfant de moins de 13 ans
age-child-rest =  : bloque les sites dangereux, les réseaux sociaux, la discussion avec des inconnus, les rencontres, les sectes, l'ésotérisme et les pseudo-sciences.
age-teen = Un adolescent
age-teen-rest =  : bloque les sites dangereux, la discussion avec des inconnus, les rencontres, les sectes, l'ésotérisme et les pseudo-sciences.
age-adult = Des adultes
age-adult-rest =  : bloque les sites dangereux : pornographie, vente de drogues et d'armes, terrorisme et haine.

## Setup (first run)

setup-title = Bienvenue dans Brisk
setup-lang-label = Langue
setup-portable-note = Copie portable : pour les adultes et les enseignants. Pour un enfant, installez Brisk et utilisez Microsoft Family Safety.
setup-who = Qui utilise cet ordinateur ?
setup-who-lead = Brisk règle son filtre en conséquence. Un adulte responsable pourra le modifier plus tard dans les Paramètres familiaux.
setup-pin-choose = Choisissez le code PIN de l'adulte responsable
setup-pin-again = Saisissez à nouveau le code PIN
setup-pin-lead = De 4 à 6 chiffres. Il vous servira à modifier les paramètres ou à débloquer un site.
setup-pin-again-lead = Pour vérifier qu'il est correct.
setup-change-age = Changer qui utilise cet ordinateur
setup-pin-mismatch = Les codes PIN ne correspondent pas. Réessayez.
setup-pin-label = Code PIN de l'adulte responsable
setup-pin-again-label = Code PIN de l'adulte responsable, à nouveau
setup-pin-not-saved = Ce code PIN n'a pas pu être enregistré. Essayez-en un autre.

## Family page

family-title = Paramètres familiaux
family-enter-pin = Saisissez le code PIN de l'adulte responsable.
family-pin-label = Code PIN de l'adulte responsable
family-enter-pin-school = Saisissez le code PIN de l'école.
family-who = Qui utilise cet ordinateur
family-age-confirm = Cela réinitialise les choix des réseaux sociaux et des types de sites. Continuer ?
family-continue = Continuer
family-social = Réseaux sociaux
family-social-lead = Activez seulement les sites que cet ordinateur peut utiliser.
family-kinds = Types de sites
family-kinds-lead = Activez seulement les types de sites que cet ordinateur peut utiliser.
family-dns = Filtre réseau (DNS)
family-dns-clean-line = Bloque la pornographie et active la recherche filtrée au niveau du réseau. Recommandé.
family-dns-cloudflare-line = Bloque la pornographie et les logiciels malveillants connus au niveau du réseau.
family-dns-off = Désactivé
family-dns-off-line = Utilise les réglages réseau habituels de cet ordinateur. La liste de Brisk s'applique toujours.
family-dns-footnote = Un changement de filtre réseau s'applique au prochain démarrage de Brisk.
family-lists = Listes de sites dangereux de Brisk
family-lists-switch = Bloquer les sites des listes de sites dangereux de Brisk
family-ads = Publicités et traqueurs
family-ads-switch = Bloquer les publicités et les traqueurs
family-ads-allowed = Sites où les publicités sont autorisées
family-ads-placeholder = Ajoutez un site, par exemple actualites.example
family-allowed = Toujours autorisés
family-allowed-placeholder = Ajoutez un site, par exemple ecole.example
family-blocked = Toujours bloqués
family-blocked-placeholder = Ajoutez un site, par exemple jeux.example
family-remove = Retirer
family-remove-site = Retirer { $site }
family-none = Aucun
family-add = Ajouter
family-change-pin = Changer le code PIN
family-new-pin-line = Saisissez un nouveau code PIN de 4 à 6 chiffres.
family-new-pin-label = Nouveau code PIN
family-pin-changed = Code PIN modifié.
family-stats = Pages bloquées ces 7 derniers jours
family-about = À propos de ces paramètres
family-set-up = Paramètres configurés le : { $date }
family-list-updated = Liste mise à jour le : { $date }
family-list-not-yet = Liste mise à jour : pas encore
family-limits = Ce que Brisk ne peut pas faire : il protège seulement la navigation dans Brisk. Un enfant qui utilise un autre navigateur le contourne ; l'associer à Microsoft Family Safety (qui peut limiter le compte Windows d'un enfant aux applications approuvées) comble cette lacune. Certains contenus dangereux sur les réseaux sociaux, les hébergeurs d'images et les sites tout récents peuvent échapper au filtrage par domaine. Les listes de sites d'abus sexuels sur mineurs ne sont fournies qu'à des organismes agréés : Brisk ne peut donc pas en inclure ; sa liste de sites pornographiques et le filtre réseau familial couvrent ces sites. Un enfant qui supprime le dossier de données de Brisk réinitialise les paramètres familiaux : le filtre revient à son niveau le plus strict, mais la prochaine personne qui ouvre Brisk choisit le code PIN. La page familiale indique la date de la dernière réinitialisation, pour qu'un adulte responsable s'en aperçoive.
family-limits-linux = Ce que Brisk ne peut pas faire : il protège seulement la navigation dans Brisk. Un élève qui utilise un autre navigateur le contourne ; supprimez donc les autres navigateurs et donnez à chaque élève un compte standard, pas un compte administrateur.
family-school-managed = Les paramètres de cet ordinateur viennent de votre école. Demandez au service informatique de l'école de les modifier.
family-school-unreadable = Les paramètres scolaires de cet ordinateur sont illisibles : les plus stricts s'appliquent. Adressez-vous au service informatique de l'école.
family-data-note = Supprimer le dossier de données de Brisk réinitialise ces paramètres et supprime les notes, les rappels et les dessins.

## Side panel: notes

panel-title = Panneau latéral
panel-notes = Notes
panel-reminders = Rappels
notes-too-long = Cette note est trop longue. Une note peut contenir jusqu'à 20 000 caractères.
notes-this-page = Cette page
notes-all = Toutes les notes
notes-box-label = Note
notes-new = Nouvelle note
notes-search = Rechercher dans les notes
notes-export-md = Exporter en .md
notes-export-txt = Exporter en .txt
notes-deleted = Note supprimée.
notes-empty-page = Aucune note sur cette page pour l'instant.
notes-this-site = Ce site
notes-unattached = Sans page associée
notes-placeholder-page = Écrivez une note sur cette page
notes-placeholder = Écrivez une note
notes-no-match = Aucune note ne correspond.
notes-none = Aucune note pour l'instant.

## Side panel: reminders

reminders-due = Manqués ou à faire
reminders-upcoming = À venir
reminders-done-heading = Terminés
reminders-title-label = Me rappeler de
reminders-when = Quand
reminders-link-page = Associer cette page
reminders-add = Ajouter un rappel
reminders-pick-time = Choisissez une date et une heure.
reminders-not-done = Pas terminé
reminders-mark-done = Terminé
reminders-none = Aucun rappel à venir.

## Drawings

draw-title = Dessins
draw-new = Nouveau dessin
draw-open = Ouvrir { $name }
draw-edited = Modifié le { $date }
draw-name-label = Nom du dessin
draw-delete-confirm = Supprimer « { $name } » ? Cette action est définitive.
draw-rename = Renommer
draw-empty = Aucun dessin pour l'instant. Commencez-en un avec Nouveau dessin.
draw-default-name = Dessin { $date }
draw-too-big = Ce dessin est trop lourd pour être enregistré (plus de 64 Mo). Retirez quelques images.
draw-save-failed = Enregistrement impossible. Vos dernières modifications risquent d'être perdues.
draw-saved = Enregistré
draw-empty-export = Dessinez d'abord quelque chose.
draw-export-failed = Exportation impossible.
draw-export-png = Exporter en PNG
draw-export-svg = Exporter en SVG
draw-done = Terminé

## PDF tools: start and toolbar

pdf-title = Outils PDF
pdf-dismiss = Ignorer
pdf-lead = Modifiez, signez, fusionnez et découpez des PDF. Vos fichiers restent sur cet ordinateur.
pdf-open = Ouvrir un PDF
pdf-open-line = Modifiez les pages, ajoutez du texte, remplissez des formulaires et signez.
pdf-merge = Fusionner des PDF
pdf-merge-line = Réunissez plusieurs PDF en un seul, dans l'ordre choisi.
pdf-images = Images en PDF
pdf-images-line = Transformez des photos ou des numérisations en un seul PDF, une par page.
pdf-has-password = Ce PDF a un mot de passe. Les copies que vous enregistrez le gardent.
pdf-rotate-left = Pivoter à gauche
pdf-rotate-left-title = Faire pivoter les pages sélectionnées vers la gauche
pdf-rotate-right = Pivoter à droite
pdf-rotate-right-title = Faire pivoter les pages sélectionnées vers la droite
pdf-delete-title = Supprimer les pages sélectionnées
pdf-add = Ajouter des PDF
pdf-add-title = Ajouter à la fin des pages d'autres PDF
pdf-split = Découper
pdf-to-images = En images
pdf-to-images-title = Enregistrer chaque page en image dans Téléchargements
pdf-numbers = Numéros de page
pdf-watermark = Filigrane
pdf-protect = Protéger
pdf-compress = Compresser
pdf-compress-title = Enregistrer une copie plus légère dans Téléchargements
pdf-save-as = Enregistrer sous…
pdf-save-title = Enregistrer une copie dans Téléchargements
pdf-close = Fermer
pdf-close-unsaved = Fermer sans enregistrer ?
pdf-pages-label = Pages
pdf-selected =
    { $count ->
        [one] { $count } sélectionnée
       *[other] { $count } sélectionnées
    }
pdf-select-hint = Cliquez sur des pages pour les sélectionner
pdf-password-wrong = Ce mot de passe n'a pas fonctionné. Réessayez.
pdf-password-label = Mot de passe
pdf-password-line = Saisissez son mot de passe pour l'ouvrir. Brisk conserve le mot de passe sur chaque copie que vous enregistrez.
pdf-password-open = Ouvrir
pdf-locked-title = { $name } est verrouillé
pdf-saved-as = Enregistré sous { $fileName }.
pdf-saved-images = Les images sont enregistrées dans Téléchargements, dans le dossier { $folder }.
pdf-saved-files = { $count } fichiers enregistrés dans Téléchargements : { $names }.
pdf-saved-one = Enregistré dans Téléchargements sous { $fileName }.
pdf-compressed = Compressé de { $before } à { $after }. Enregistré dans Téléchargements sous { $fileName }.
pdf-not-smaller = Ce PDF ne peut pas être plus léger : la copie dans Téléchargements ({ $fileName }) est identique.
pdf-size-bytes = { $size } octets
pdf-size-kb = { $size } Ko
pdf-size-mb = { NUMBER($size, minimumFractionDigits: 1, maximumFractionDigits: 1) } Mo

## PDF tools: forms

pdf-split-title = Découper en PDF séparés
pdf-split-pages = Pages de chaque fichier
pdf-split-hint = Laissez vide pour enregistrer chaque page dans son propre fichier. Les fichiers vont dans Téléchargements.
pdf-numbers-title = Ajouter des numéros de page
pdf-numbers-submit = Ajouter les numéros
pdf-numbers-start = Commencer à
pdf-numbers-where = Emplacement
pdf-pos-bottom-center = En bas, au centre
pdf-pos-bottom-right = En bas, à droite
pdf-pos-top-right = En haut, à droite
pdf-numbers-skip = Ignorer la première page (une couverture)
pdf-numbers-bad = Saisissez un nombre entier de départ.
pdf-watermark-title = Ajouter un filigrane
pdf-watermark-submit = Ajouter le filigrane
pdf-watermark-text = Texte
pdf-watermark-strength = Intensité
pdf-strength-light = Légère
pdf-strength-medium = Moyenne
pdf-strength-strong = Forte
pdf-watermark-placeholder = BROUILLON
pdf-watermark-empty = Saisissez le texte du filigrane.
pdf-protect-title = Protéger par mot de passe
pdf-protect-submit = Enregistrer une copie protégée
pdf-protect-again = Saisissez-le à nouveau
pdf-protect-hint = Une copie protégée va dans Téléchargements. Personne ne peut l'ouvrir sans ce mot de passe, et Brisk ne peut pas retrouver un mot de passe oublié.
pdf-protect-empty = Saisissez un mot de passe.
pdf-protect-mismatch = Les deux mots de passe sont différents.

## PDF tools: page editor and grid

pdf-tool-text = Texte
pdf-tool-image = Image
pdf-tool-highlight = Surligner
pdf-tool-draw = Dessiner
pdf-tool-sign = Signer
pdf-tool-fields = Champs de formulaire
pdf-color-black = Noir
pdf-color-blue = Bleu
pdf-color-red = Rouge
pdf-all-pages = Toutes les pages
pdf-prev = Page précédente
pdf-next = Page suivante
pdf-tools-label = Outils de modification
pdf-colour = Couleur
pdf-text-size = Taille du texte
pdf-text-to-add = Texte à ajouter
pdf-size-pt = { $size } pt
pdf-choose-picture = Choisir une image
pdf-page-of = Page { $page } sur { $count }
pdf-hint-place-sign = Cliquez à l'endroit où placer la signature.
pdf-hint-place-picture = Cliquez à l'endroit où placer l'image.
pdf-hint-text = Cliquez là où le texte commence, tapez, puis appuyez sur Entrée.
pdf-hint-image = Choisissez une image, puis cliquez à l'endroit où la placer.
pdf-hint-highlight = Faites glisser sur ce que vous voulez surligner.
pdf-hint-draw = Dessinez sur la page avec la souris ou un stylet.
pdf-hint-sign = Dessinez, tapez ou choisissez votre signature.
pdf-hint-fields = Remplissez les champs à droite. Chaque modification s'applique aussitôt.
pdf-bad-picture = Cette image n'a pas pu être utilisée. Utilisez une image PNG, JPEG ou WebP de 20 Mo maximum.
pdf-no-fields = Ce PDF n'a aucun champ de formulaire à remplir.
pdf-sign-draw = Dessiner
pdf-sign-type = Taper
pdf-sign-pick = Choisir une image
pdf-sign-pad = Zone de signature
pdf-sign-clear = Effacer
pdf-sign-placeholder = Tapez votre nom
pdf-sign-name = Votre nom
pdf-sign-use = Utiliser la signature
pdf-page-n = Page { $page }
pdf-page-title = Cliquez pour sélectionner. Faites glisser pour déplacer. Alt+Gauche ou Alt+Droite déplace les pages sélectionnées.
pdf-edit-page = Modifier la page { $page }

# The school file tool (brisk --make-school-file, Linux)
school-file-age = Tranche d'âge (tapez child, teen ou adult) :
school-file-pin = Code PIN de l'école (8 à 12 chiffres) :
school-file-pin-again = Le même code PIN encore une fois :
school-file-pin-mismatch = Les deux codes PIN sont différents. Rien n'a été écrit.
school-file-pin-invalid = Un code PIN d'école compte 8 à 12 chiffres. Rien n'a été écrit.
school-file-written = { $path } a été écrit. Copiez-le dans /etc/brisk/school.json sur chaque ordinateur.
school-file-cant-write = Impossible d'écrire { $path } : { $error }
