# Brisk's own words in English: the source text every other file translates.
# Message ids are kebab-case, prefixed by area. Variables keep their English names.

## Language

lang-menu = Language…
restart-chromium = Chromium's menus change when Brisk restarts.

## Shell (Rust): reminders

rust-reminder-in-past = Pick a time later than now.
rust-reminder-empty = Write what to remind you about.
rust-reminder-too-long = Keep the reminder under 200 characters.
rust-reminder-not-found = That reminder was deleted.
rust-reminder-not-saved = The reminder couldn't be saved. Try again.
rust-toast-reminder = Reminder
rust-toast-open = Open
rust-toast-dismiss = Dismiss
rust-sandbox-missing = Brisk can't start: the page sandbox isn't available on this computer.

## Shell (Rust): kinds of site on the Family page

rust-kind-porn = Pornography
rust-kind-drugs = Drug sales
rust-kind-weapons = Weapons sales
rust-kind-terrorism = Terrorism
rust-kind-hate = Hate
rust-kind-dating = Dating
rust-kind-strangers = Chat with strangers
rust-kind-cults = Cults and fanatical groups
rust-kind-esoteric = Esoteric and new age
rust-kind-pseudoscience = Pseudo-science and paranormal

## Shell (Rust): address bar, notes, shortcut

rust-search-for = Search for { $query }
rust-notes-export-title = Brisk notes
rust-notes-export-file = Brisk notes { $date }
rust-notes-unattached = Not tied to a page
rust-shortcut-description = Brisk web browser

## Shell (Rust): PDF tools

rust-pdf-missing-part = The PDF tools can't start because a part of Brisk is missing. Reinstalling Brisk fixes this.
rust-pdf-went-wrong = Something went wrong with this PDF. Try again.
rust-pdf-no-downloads = This computer has no Downloads folder, so there's nowhere to save.
rust-pdf-merge-protected = { $name } is protected. Open it on its own first, then add the other PDFs to it.
rust-pdf-dialog-open = Open a PDF
rust-pdf-dialog-add = Add PDFs
rust-pdf-dialog-merge = Pick the PDFs to merge, in order
rust-pdf-dialog-pictures = Pick pictures for the PDF
rust-pdf-dialog-save-as = Save the PDF as
rust-pdf-filter-pdf = PDF files
rust-pdf-filter-pictures = Pictures
rust-pdf-busy-making-pdf = Making the PDF…
rust-pdf-busy-merging = Merging…
rust-pdf-busy-working = Working…
rust-pdf-busy-undoing = Undoing…
rust-pdf-busy-reading-form = Reading the form…
rust-pdf-busy-saving = Saving…
rust-pdf-busy-splitting = Splitting…
rust-pdf-busy-making-pictures = Making pictures…
rust-pdf-busy-protecting = Protecting…
rust-pdf-busy-compressing = Compressing…
rust-pdf-busy-opening = Opening…
rust-pdf-name-document = Document
rust-pdf-name-edited = edited
rust-pdf-name-protected = protected
rust-pdf-name-compressed = compressed
rust-pdf-name-images = images
rust-pdf-name-page = page { $page }
rust-pdf-name-pages = pages { $first }-{ $last }
rust-pdf-name-no-pages = no pages
rust-pdf-too-large = This PDF is larger than 500 MB, more than Brisk can open.
rust-pdf-too-many-pages = This PDF has more than 2,000 pages, more than Brisk can open.
rust-pdf-locked = This PDF is locked. Type its password to open it.
rust-pdf-not-pdf = This file isn't a PDF.
rust-pdf-damaged = This PDF is damaged, so Brisk can't open it.
rust-pdf-not-open = That page or document isn't open any more.
rust-pdf-io = Brisk couldn't read or save that file.
rust-pdf-last-page = A PDF needs at least one page, so Brisk can't delete them all.
rust-pdf-bad-image = Use a PNG, JPEG or WebP picture of up to 20 MB.
rust-pdf-bad-command = Brisk couldn't make that change. Check what you typed and try again.
rust-pdf-range-not-a-range = "{ $part }" isn't a page or a range like 2-5.
rust-pdf-range-zero = Page numbers start at 1.
rust-pdf-range-no-such-page =
    { $count ->
        [one] This PDF has 1 page, so there's no page { $page }.
       *[other] This PDF has { $count } pages, so there's no page { $page }.
    }
rust-pdf-range-backwards = "{ $part }" runs backwards. Write the smaller page first.
rust-pdf-range-empty = Type pages or ranges, like 1-3, 5.

## Top bar

topbar-tabs-label = Tabs
topbar-new-tab = New tab
topbar-new-tab-title = New tab (Ctrl+T)
topbar-address-placeholder = Search or type a web address
topbar-address-label = Address and search bar
topbar-find-placeholder = Find in page
topbar-find-close = Close find bar
topbar-find-close-title = Close find bar (Esc)
topbar-nav-label = Navigation
topbar-back = Back
topbar-back-title = Back (Alt+Left)
topbar-forward = Forward
topbar-forward-title = Forward (Alt+Right)
topbar-reload = Reload
topbar-reload-title = Reload (F5)
topbar-stop = Stop
topbar-stop-title = Stop (Esc)
topbar-tools-label = Tools
topbar-menu = Menu
topbar-suggestions-label = Suggestions
tab-close = Close tab
tab-close-title = Close tab (Ctrl+W)

## Top bar: ⋯ menu

menu-family = Family settings
menu-desktop = Add Brisk to the desktop
menu-allow-ads = Site not working? Allow ads here…
menu-ads-allowed = Ads are allowed here
lang-follow-windows = Follow Windows
lang-follow-system = Follow the system language
lang-list-label = Language

## Top bar: allow ads with a PIN

adspin-heading = Allow ads on { $site }?
adspin-line = A parent's PIN is needed.
adspin-pin-label = Parent's PIN

## PIN pad (shared)

pin-label = PIN
pin-ok = OK
pin-delete = Delete last digit
pin-wrong = Wrong PIN
pin-label-school = School PIN
pin-room-hint = 8 to 12 digits
pin-locked =
    { $minutes ->
        [one] Too many tries. Try again in 1 minute
       *[other] Too many tries. Try again in { $minutes } minutes
    }

## Top bar: Lens

lens-faith = Faith: { $tradition }
lens-tradition-catholic = Catholic
lens-tradition-christian = Christian
lens-tradition-jewish = Jewish
lens-tradition-muslim = Muslim
lens-tradition-hindu = Hindu
lens-tradition-buddhist = Buddhist
lens-tradition-sikh = Sikh
lens-tradition-bahai = Bahá'í
lens-tradition-shinto = Shinto
lens-tradition-taoist = Taoist
lens-tradition-confucian = Confucian
lens-tradition-jain = Jain
lens-tag-educational = Educational
lens-tag-positive = Positive
lens-tag-family-friendly = Family-friendly
lens-tag-ad-heavy = Lots of ads
lens-tag-untrusted = Known for scams or false information
lens-and = { $first } and { $second }
lens-but = { $good }, but { $bad }
lens-rated-heading = Rated by Brisk
lens-rated-name = Rated by Brisk: { $tags }
lens-caution-heading = Be careful on this site
lens-mixed-heading = Content varies on this site
lens-mixed-detail = Brisk doesn't rate sites where pages differ this much.
lens-unknown-heading = Not rated by Brisk yet
lens-unknown-detail = That doesn't mean it's good or bad.
lens-note = Ratings describe the site, not every page on it.
lens-list-date = Brisk's list, updated { $date }
lens-suggest = Suggest a change

## Top bar: updates

update-ready = Brisk { $version } is ready.
update-download = Download
update-now = Update now
update-later = Later
update-progress = Downloading the update… { $percent }%
update-installing = Windows will ask for an administrator's permission to install it.
update-failed = The update couldn't be downloaded. Brisk will try again later.
update-close = Close

## Top bar: tools

tools-edit-pdf = Edit PDF
tools-edit-pdf-title = Open this PDF in the PDF tools
tools-notes = Notes
tools-reminders = Reminders
tools-reminders-due = Reminders, { $count } missed or due
tools-draw = Draw
tools-pdf = PDF

## New tab page

newtab-search = Search or type a web address
newtab-most-visited = Most visited
newtab-tools-hint = Notes, Reminders, Draw and PDF are up in the top bar.
newtab-got-it = Got it

## Block screen

blocked-title = Page not available
blocked-heading-social = Social media is turned off on this computer
blocked-heading-porn = This site shows pornography
blocked-heading-drugs = This site sells drugs
blocked-heading-weapons = This site sells weapons or explains making them
blocked-heading-terrorism = This site promotes terrorism
blocked-heading-hate = This site promotes hate
blocked-heading-dating = Dating sites are turned off on this computer
blocked-heading-strangers = Chat with strangers is turned off on this computer
blocked-heading-cults = Sites of cults and fanatical groups are turned off on this computer
blocked-heading-esoteric = Esoteric and new age sites are turned off on this computer
blocked-heading-pseudoscience = Pseudo-science and paranormal sites are turned off on this computer
blocked-heading-default = This page isn't available in Brisk
blocked-ask = Ask a parent
blocked-lead = A parent can let this site through with their PIN.
blocked-allow-it = Allow it
blocked-for-hour = For 1 hour
blocked-always = Always
blocked-pin-label = Parent PIN
blocked-ask-teacher = Ask a teacher
blocked-lead-teacher = A teacher can let this site through until midnight with the school PIN.
blocked-allow-today = Allow today

## Shared buttons

common-cancel = Cancel
common-edit = Edit
common-delete = Delete
common-save = Save
common-undo = Undo
saved-to-downloads = Saved to Downloads as { $fileName }

## Who uses this computer (setup and Family page)

age-child = A child under 13
age-child-rest = : blocks harmful sites, social media, chat with strangers, dating, cults, esoteric and pseudo-science sites.
age-teen = A teenager
age-teen-rest = : blocks harmful sites, chat with strangers, dating, cults, esoteric and pseudo-science sites.
age-adult = Adults
age-adult-rest = : blocks harmful sites: pornography, drug and weapons sales, terrorism and hate.

## Setup (first run)

setup-title = Welcome to Brisk
setup-lang-label = Language
setup-portable-note = Portable copy: for adults and teachers. For a child, install Brisk and use Microsoft Family Safety.
setup-who = Who uses this computer?
setup-who-lead = Brisk sets its filter for them. A parent can change this later in Family settings.
setup-pin-choose = Choose a parent PIN
setup-pin-again = Enter the PIN again
setup-pin-lead = 4 to 6 digits. You'll need it to change settings or let a blocked site through.
setup-pin-again-lead = To make sure it's right.
setup-change-age = Change who uses this computer
setup-pin-mismatch = The PINs don't match. Try again.
setup-pin-label = Parent PIN
setup-pin-again-label = Parent PIN again
setup-pin-not-saved = That PIN couldn't be saved. Try another.

## Family page

family-title = Family settings
family-enter-pin = Enter the parent PIN.
family-pin-label = Parent PIN
family-enter-pin-school = Enter the school PIN.
family-who = Who uses this computer
family-age-confirm = This resets the social site and kinds of site switches. Continue?
family-continue = Continue
family-social = Social sites
family-social-lead = Turn on only the sites this computer may use.
family-kinds = Kinds of sites
family-kinds-lead = Turn on only the kinds of site this computer may use.
family-dns = Network filter (DNS)
family-dns-clean-line = Blocks pornography, and makes searches safe, at the network level. Recommended.
family-dns-cloudflare-line = Blocks pornography and known malware at the network level.
family-dns-off = Off
family-dns-off-line = Uses this computer's usual network settings. Brisk's own list still applies.
family-dns-footnote = A change of network filter applies the next time Brisk starts.
family-lists = Brisk's harmful-site lists
family-lists-switch = Block sites on Brisk's lists of harmful sites
family-ads = Ads and trackers
family-ads-switch = Block ads and trackers
family-ads-allowed = Sites where ads are allowed
family-ads-placeholder = Add a site, like news.example
family-allowed = Always allowed
family-allowed-placeholder = Add a site, like school.example
family-blocked = Always blocked
family-blocked-placeholder = Add a site, like games.example
family-remove = Remove
family-remove-site = Remove { $site }
family-none = None
family-add = Add
family-change-pin = Change PIN
family-new-pin-line = Enter a new PIN of 4 to 6 digits.
family-new-pin-label = New PIN
family-pin-changed = PIN changed.
family-stats = Blocked pages, last 7 days
family-about = About these settings
family-set-up = Settings set up: { $date }
family-list-updated = List updated: { $date }
family-list-not-yet = List updated: not yet
family-limits = What Brisk can't do: it only protects browsing inside Brisk. A child who uses another browser bypasses it; pairing it with Microsoft Family Safety (which can restrict a child's Windows account to approved apps) closes that gap. Some harmful content on social media, image hosts and brand-new sites can get past domain filtering. Lists of child sexual abuse sites are given only to vetted organisations, so Brisk can't include one; its pornography list and the family network filter cover these sites. A child who deletes Brisk's data folder resets the family settings: the filter comes back at its strictest, but the next person to open Brisk sets the PIN. The family page shows the date settings were last reset, so a parent notices.
family-limits-linux = What Brisk can't do: it only protects browsing inside Brisk. A student who uses another browser bypasses it, so remove other browsers and give each student a standard account, not an administrator one.
family-school-managed = This computer's settings come from your school. Ask the school's IT to change them.
family-school-unreadable = This computer's school settings can't be read, so the strictest settings apply. Ask the school's IT.
family-data-note = Deleting Brisk's data folder resets these settings and deletes notes, reminders and drawings.

## Side panel: notes

panel-title = Side panel
panel-notes = Notes
panel-reminders = Reminders
notes-too-long = This note is too long. Notes can have up to 20,000 characters.
notes-this-page = This page
notes-all = All notes
notes-box-label = Note
notes-new = New note
notes-search = Search notes
notes-export-md = Export as .md
notes-export-txt = Export as .txt
notes-deleted = Note deleted.
notes-empty-page = No notes on this page yet.
notes-this-site = This site
notes-unattached = Not tied to a page
notes-placeholder-page = Write a note about this page
notes-placeholder = Write a note
notes-no-match = No notes match.
notes-none = No notes yet.

## Side panel: reminders

reminders-due = Missed or due
reminders-upcoming = Upcoming
reminders-done-heading = Done
reminders-title-label = Remind me to
reminders-when = When
reminders-link-page = Link this page
reminders-add = Add reminder
reminders-pick-time = Pick a date and time.
reminders-not-done = Not done
reminders-mark-done = Done
reminders-none = No reminders coming up.

## Drawings

draw-title = Drawings
draw-new = New drawing
draw-open = Open { $name }
draw-edited = Edited { $date }
draw-name-label = Drawing name
draw-delete-confirm = Delete “{ $name }”? This can't be undone.
draw-rename = Rename
draw-empty = No drawings yet. Start one with New drawing.
draw-default-name = Drawing { $date }
draw-too-big = This drawing is too big to save (over 64 MB). Remove some pictures.
draw-save-failed = Couldn't save. Your last changes may be lost.
draw-saved = Saved
draw-empty-export = Draw something first.
draw-export-failed = Couldn't export.
draw-export-png = Export PNG
draw-export-svg = Export SVG
draw-done = Done

## PDF tools: start and toolbar

pdf-title = PDF tools
pdf-dismiss = Dismiss
pdf-lead = Edit, sign, merge and split PDFs. Your files stay on this computer.
pdf-open = Open PDF
pdf-open-line = Edit pages, add text, fill in forms and sign.
pdf-merge = Merge PDFs
pdf-merge-line = Join several PDFs into one, in the order you pick them.
pdf-images = Images to PDF
pdf-images-line = Turn photos or scans into one PDF, a page each.
pdf-has-password = This PDF has a password. Copies you save keep it.
pdf-rotate-left = Rotate left
pdf-rotate-left-title = Turn the selected pages left
pdf-rotate-right = Rotate right
pdf-rotate-right-title = Turn the selected pages right
pdf-delete-title = Delete the selected pages
pdf-add = Add PDFs
pdf-add-title = Add pages from other PDFs at the end
pdf-split = Split
pdf-to-images = To images
pdf-to-images-title = Save every page as a picture in Downloads
pdf-numbers = Page numbers
pdf-watermark = Watermark
pdf-protect = Protect
pdf-compress = Compress
pdf-compress-title = Save a smaller copy in Downloads
pdf-save-as = Save as…
pdf-save-title = Save a copy in Downloads
pdf-close = Close
pdf-close-unsaved = Close without saving?
pdf-pages-label = Pages
pdf-selected = { $count } selected
pdf-select-hint = Click pages to select them
pdf-password-wrong = That password didn't work. Try again.
pdf-password-label = Password
pdf-password-line = Type its password to open it. Brisk keeps the password on every copy you save.
pdf-password-open = Open
pdf-locked-title = { $name } is locked
pdf-saved-as = Saved as { $fileName }.
pdf-saved-images = Saved the pictures in Downloads, in the folder { $folder }.
pdf-saved-files = Saved { $count } files to Downloads: { $names }.
pdf-saved-one = Saved to Downloads as { $fileName }.
pdf-compressed = Compressed from { $before } to { $after }. Saved to Downloads as { $fileName }.
pdf-not-smaller = This PDF can't get any smaller, so the copy in Downloads ({ $fileName }) is the same.
pdf-size-bytes = { $size } bytes
pdf-size-kb = { $size } KB
pdf-size-mb = { NUMBER($size, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB

## PDF tools: forms

pdf-split-title = Split into separate PDFs
pdf-split-pages = Pages for each file
pdf-split-hint = Leave it empty to save every page as its own file. The files go to Downloads.
pdf-numbers-title = Add page numbers
pdf-numbers-submit = Add numbers
pdf-numbers-start = Start at
pdf-numbers-where = Where
pdf-pos-bottom-center = Bottom, centre
pdf-pos-bottom-right = Bottom, right
pdf-pos-top-right = Top, right
pdf-numbers-skip = Skip the first page (a cover)
pdf-numbers-bad = Type a whole number to start from.
pdf-watermark-title = Add a watermark
pdf-watermark-submit = Add watermark
pdf-watermark-text = Text
pdf-watermark-strength = Strength
pdf-strength-light = Light
pdf-strength-medium = Medium
pdf-strength-strong = Strong
pdf-watermark-placeholder = DRAFT
pdf-watermark-empty = Type the watermark text.
pdf-protect-title = Protect with a password
pdf-protect-submit = Save protected copy
pdf-protect-again = Type it again
pdf-protect-hint = A protected copy goes to Downloads. Nobody can open it without this password, and Brisk can't recover a forgotten one.
pdf-protect-empty = Type a password.
pdf-protect-mismatch = The two passwords are different.

## PDF tools: page editor and grid

pdf-tool-text = Text
pdf-tool-image = Image
pdf-tool-highlight = Highlight
pdf-tool-draw = Draw
pdf-tool-sign = Sign
pdf-tool-fields = Form fields
pdf-color-black = Black
pdf-color-blue = Blue
pdf-color-red = Red
pdf-all-pages = All pages
pdf-prev = Previous page
pdf-next = Next page
pdf-tools-label = Editing tools
pdf-colour = Colour
pdf-text-size = Text size
pdf-text-to-add = Text to add
pdf-size-pt = { $size } pt
pdf-choose-picture = Choose a picture
pdf-page-of = Page { $page } of { $count }
pdf-hint-place-sign = Click where the signature goes.
pdf-hint-place-picture = Click where the picture goes.
pdf-hint-text = Click where the text starts, type, then press Enter.
pdf-hint-image = Choose a picture, then click where it goes.
pdf-hint-highlight = Drag across what you want to highlight.
pdf-hint-draw = Draw on the page with the mouse or a pen.
pdf-hint-sign = Draw, type or pick your signature.
pdf-hint-fields = Fill in the fields on the right. Each change applies at once.
pdf-bad-picture = That picture couldn't be used. Use a PNG, JPEG or WebP picture of up to 20 MB.
pdf-no-fields = This PDF has no form fields to fill in.
pdf-sign-draw = Draw
pdf-sign-type = Type
pdf-sign-pick = Pick a picture
pdf-sign-pad = Signature pad
pdf-sign-clear = Clear
pdf-sign-placeholder = Type your name
pdf-sign-name = Your name
pdf-sign-use = Use signature
pdf-page-n = Page { $page }
pdf-page-title = Click to select. Drag to move. Alt+Left or Alt+Right moves the selected pages.
pdf-edit-page = Edit page { $page }

# The school file tool (brisk --make-school-file, Linux)
school-file-age = Age group (child, teen, adult):
school-file-pin = School PIN (8 to 12 digits):
school-file-pin-again = The same PIN again:
school-file-pin-mismatch = The two PINs differ. Nothing was written.
school-file-pin-invalid = A school PIN has 8 to 12 digits. Nothing was written.
school-file-written = Wrote { $path }. Copy it to /etc/brisk/school.json on each computer.
school-file-cant-write = Can't write { $path }: { $error }
