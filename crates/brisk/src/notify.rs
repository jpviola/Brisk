//! Reminder toasts, scheduled with Windows so they fire while Brisk is closed. Clicking
//! one launches `brisk-app:reminder/<id>` (see `identity` and `app`).
//!
//! All Windows calls run in order on one worker thread, off the UI thread: the identity
//! first, then the resync, then each schedule or unschedule as the user makes changes.
//! Failures are logged; a reminder that couldn't be scheduled still shows in the panel.

use crate::identity::APP_ID;
use brisk_core::storage::Store;
use brisk_core::tools::reminders::Reminder;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Sender};
use std::sync::OnceLock;
use windows::core::HSTRING;
use windows::Data::Xml::Dom::XmlDocument;
use windows::Foundation::DateTime;
use windows::UI::Notifications::{ScheduledToastNotification, ToastNotificationManager, ToastNotifier};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

/// Most toasts scheduled at once; later reminders are scheduled at a later start.
const MAX_SCHEDULED: usize = 500;

enum Job {
    Identity(PathBuf),
    DesktopShortcut(PathBuf),
    Schedule(Reminder),
    Unschedule(i64),
    Resync(Vec<Reminder>),
}

static JOBS: OnceLock<Sender<Job>> = OnceLock::new();

/// Starts the worker and has it write Brisk's identity for `exe`. Call once at startup.
pub fn start(exe: PathBuf) {
    let (tx, rx) = channel::<Job>();
    if JOBS.set(tx).is_err() {
        return;
    }
    let spawned = std::thread::Builder::new().name("brisk-notify".into()).spawn(move || {
        // SAFETY: initializes COM for this thread only; it lives until the process ends.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        for job in rx {
            run(job);
        }
    });
    if let Err(e) = spawned {
        crate::log(&format!("notify: can't start the worker: {e}"));
        return;
    }
    send(Job::Identity(exe));
}

fn send(job: Job) {
    if let Some(tx) = JOBS.get() {
        let _ = tx.send(job);
    }
}

/// Puts a Brisk shortcut on the desktop (COM work, so it runs on the worker).
pub fn add_desktop_shortcut(exe: PathBuf) {
    send(Job::DesktopShortcut(exe));
}

/// Schedules `r`'s toast for its due time.
pub fn schedule(r: &Reminder) {
    send(Job::Schedule(r.clone()));
}

/// Removes any scheduled toast for reminder `id`.
pub fn unschedule(id: i64) {
    send(Job::Unschedule(id));
}

/// Replaces every toast Brisk scheduled with the upcoming reminders (keeps Windows in step
/// after a crash, a moved bundle or a restored database). Only with the real database.
pub fn resync(store: &Store, now_ms: u64) {
    send(Job::Resync(store.upcoming(now_ms)));
}

fn tag(id: i64) -> String {
    format!("r{id}")
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            // XML 1.0 has no other control characters.
            c if (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// The toast: "Reminder", the title, and the linked page if any; clicking opens Brisk on it.
pub fn toast_xml(r: &Reminder, words: &brisk_core::l10n::Catalog) -> String {
    let link = format!("brisk-app:reminder/{}", r.id);
    let page = match (r.page_title.trim(), r.page_url.as_deref()) {
        ("", None) => String::new(),
        ("", Some(url)) => format!("<text>{}</text>", xml_escape(url)),
        (title, _) => format!("<text>{}</text>", xml_escape(title)),
    };
    format!(
        concat!(
            r#"<toast scenario="reminder" activationType="protocol" launch="{link}">"#,
            r#"<visual><binding template="ToastGeneric"><text>{heading}</text><text>{title}</text>{page}</binding></visual>"#,
            r#"<actions><action content="{open}" activationType="protocol" arguments="{link}"/>"#,
            r#"<action content="{dismiss}" activationType="system" arguments="dismiss"/></actions></toast>"#
        ),
        link = link,
        heading = xml_escape(&words.t("rust-toast-reminder", &[])),
        open = xml_escape(&words.t("rust-toast-open", &[])),
        dismiss = xml_escape(&words.t("rust-toast-dismiss", &[])),
        title = xml_escape(&r.title),
        page = page
    )
}

/// Unix ms as a WinRT DateTime (100 ns ticks since 1601).
fn date_time(unix_ms: u64) -> DateTime {
    DateTime { UniversalTime: unix_ms as i64 * 10_000 + 116_444_736_000_000_000 }
}

fn notifier() -> windows::core::Result<ToastNotifier> {
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(APP_ID))
}

fn add(notifier: &ToastNotifier, r: &Reminder) -> windows::core::Result<()> {
    let xml = XmlDocument::new()?;
    xml.LoadXml(&HSTRING::from(crate::l10n_runtime::with(|w| toast_xml(r, w))))?;
    let toast = ScheduledToastNotification::CreateScheduledToastNotification(&xml, date_time(r.due_ms))?;
    toast.SetTag(&HSTRING::from(tag(r.id)))?;
    notifier.AddToSchedule(&toast)
}

/// Removes scheduled toasts whose tag `matches`.
fn remove(notifier: &ToastNotifier, matches: impl Fn(&str) -> bool) -> windows::core::Result<()> {
    for toast in notifier.GetScheduledToastNotifications()? {
        if matches(&toast.Tag()?.to_string()) {
            notifier.RemoveFromSchedule(&toast)?;
        }
    }
    Ok(())
}

fn run(job: Job) {
    let result = match job {
        Job::Identity(exe) => {
            crate::identity::ensure_identity(&exe);
            Ok(())
        }
        Job::DesktopShortcut(exe) => {
            crate::identity::add_desktop_shortcut(&exe);
            Ok(())
        }
        Job::Schedule(r) => notifier().and_then(|n| {
            remove(&n, |t| t == tag(r.id))?;
            add(&n, &r)
        }),
        Job::Unschedule(id) => notifier().and_then(|n| remove(&n, |t| t == tag(id))),
        Job::Resync(upcoming) => notifier().and_then(|n| {
            remove(&n, |t| t.starts_with('r'))?;
            if upcoming.len() > MAX_SCHEDULED {
                crate::log(&format!("notify: {} upcoming reminders; scheduling the first {MAX_SCHEDULED}", upcoming.len()));
            }
            for r in upcoming.iter().take(MAX_SCHEDULED) {
                if let Err(e) = add(&n, r) {
                    crate::log(&format!("notify: can't schedule reminder {}: {e}", r.id));
                }
            }
            Ok(())
        }),
    };
    if let Err(e) = result {
        crate::log(&format!("notify: {e}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reminder() -> Reminder {
        Reminder { id: 7, title: "Read <ch. 3> & \"notes\"".into(), due_ms: 0, page_url: None, page_title: String::new(), done: false, created_ms: 0 }
    }

    fn en() -> brisk_core::l10n::Catalog {
        brisk_core::l10n::Catalog::new(brisk_core::l10n::Lang::En)
    }

    #[test]
    fn toast_follows_the_language() {
        let xml = toast_xml(&reminder(), &brisk_core::l10n::Catalog::new(brisk_core::l10n::Lang::EsAr));
        assert!(xml.contains("<text>Recordatorio</text>"));
        assert!(xml.contains(r#"content="Abrir""#) && xml.contains(r#"content="Descartar""#));
    }

    #[test]
    fn toast_escapes_text_and_links_the_reminder() {
        let xml = toast_xml(&reminder(), &en());
        assert!(xml.contains(r#"launch="brisk-app:reminder/7""#));
        assert!(xml.contains(r#"arguments="brisk-app:reminder/7""#));
        assert!(xml.contains("<text>Reminder</text><text>Read &lt;ch. 3&gt; &amp; &quot;notes&quot;</text></binding>"));
        assert!(xml.contains(r#"scenario="reminder""#));
    }

    #[test]
    fn toast_names_the_linked_page() {
        let r = Reminder { page_url: Some("https://a.test/x".into()), page_title: "Fractions & you".into(), ..reminder() };
        assert!(toast_xml(&r, &en()).contains("<text>Fractions &amp; you</text></binding>"));
        let r = Reminder { page_url: Some("https://a.test/x?a=1&b=2".into()), page_title: " ".into(), ..reminder() };
        assert!(toast_xml(&r, &en()).contains("<text>https://a.test/x?a=1&amp;b=2</text></binding>"));
    }

    #[test]
    fn control_characters_become_spaces() {
        assert_eq!(xml_escape("a\u{1}b\tc"), "a b\tc");
    }

    #[test]
    fn date_time_counts_from_1601() {
        assert_eq!(date_time(0).UniversalTime, 116_444_736_000_000_000);
        assert_eq!(date_time(1).UniversalTime, 116_444_736_000_010_000);
    }
}
