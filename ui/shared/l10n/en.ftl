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
rust-pdf-no-downloads = Windows has no Downloads folder, so there's nowhere to save.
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
