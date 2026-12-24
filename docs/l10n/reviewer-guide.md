# Reviewing a Brisk translation

Thank you for reading Brisk in your language. This page tells you what Brisk is, who reads it, and
how your review reaches a release.

## What Brisk is, and who reads it

Brisk is a web browser for families and schools on Windows. It blocks harmful sites, rates sites
with a badge called Lens, blocks ads (Shield), and has notes, reminders, PDF tools and a drawing
board built in.

Three kinds of people read its words:

- **parents and teachers**, who set it up and hold its PIN;
- **children from about 6 to 14**, who use it every day;
- **school IT staff**, who install it.

The words must be plain, warm and short. A child should understand a blocked page; an adult should
trust what the Family page says. When a sentence can be shorter, make it shorter.

## The tone in your language

Claude, an AI model by Anthropic, wrote the drafts with these choices. Each one is yours to change.
If you change it, change it everywhere.

| Language | Form of address in the draft |
|---|---|
| Português (Brasil) | *você* |
| Português (Portugal) | no pronoun, imperative or infinitive; Portugal's words (ecrã, ficheiro, transferir) |
| Français | *vous* |
| Deutsch | *du* |
| Italiano | *tu* |

## Fixed terms

| English | What it means | Draft term |
|---|---|---|
| adult in charge | whoever holds the PIN: a parent, a teacher, a carer. Never "parent", so teachers and carers are included | pt: adulto responsável · fr: adulte responsable · de: verantwortliche erwachsene Person · it: adulto responsabile |
| PIN | the adult's code | PIN (unchanged) |
| Family page | the settings page behind the PIN | your language's words for "family page" |
| Lens | the badge that rates a site | Lens (a name, unchanged) |
| Shield | the ad blocker | Shield (a name, unchanged) |
| blocked page | what a child sees on a harmful site | your language's usual word |
| Brisk | the browser's name | Brisk (unchanged) |

**Never "safe".** The Lens badge must never call a site safe. Brisk can rate a site, but it can't
promise one. Don't use your language's word for safe in any Lens text: pt *seguro/segura*, fr
*sûr/sans danger*, de *sicher*, it *sicuro/sicura*. An automatic test checks this.

## How to read a draft

- **In context.** A test build of Brisk lists your language in the language menu with "(draft)"
  after its name. Choose it and walk through the setup, the Family page, a blocked page, the side
  panel, the PDF tools and the drawing board. Look for words that are wrong, unclear or cut off.
- **In the files.** Each language has three files:
  - `ui/shared/l10n/<code>.ftl`: every interface message. Each line is `id = text`. Keep the id
    and anything in `{ }` exactly as it is. Plurals are written as `{ $n -> [one] … *[other] … }`;
    adjust the forms your language needs.
  - `installer/brisk-<code>.isl`: two installer lines.
  - `installer/README-portable-<code>.txt`: the readme that comes with the portable copy.

  The Portugal file (`pt-PT.ftl`) holds only what Portugal says differently from Brazil. Anything
  it leaves out comes from `pt-BR.ftl`, so the Portugal reviewer reads both.

## Sending your review

Send your corrections however suits you: an edited file, a list of "id: new text", or comments on
the pull request. Once they are in, the owner marks each file as reviewed by you:

```
python -I scripts/l10n_review.py ui/shared/l10n/fr.ftl --reviewer <your handle>
```

Your handle is a short name or your initials. It is stored in the public repository, so don't use
an email address or anything you'd rather keep private.

A language reaches families only when all of its files carry your mark. If the English changes
later, the mark on that file goes stale and the language drops out of releases until you have read
the change. The script shows you exactly what changed.
