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
