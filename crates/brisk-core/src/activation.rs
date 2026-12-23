//! `brisk-app:` links: how Windows (a reminder toast) asks Brisk to open something.

/// What a `brisk-app:` link asks Brisk to open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activation {
    /// Open the reminders panel on this reminder.
    Reminder(i64),
}

/// Exactly `brisk-app:reminder/<positive id>` (the scheme in any case); anything else is `None`.
pub fn parse_activation(arg: &str) -> Option<Activation> {
    let (scheme, rest) = arg.split_once(':')?;
    if !scheme.eq_ignore_ascii_case("brisk-app") {
        return None;
    }
    let digits = rest.strip_prefix("reminder/")?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse::<i64>().ok().filter(|id| *id > 0).map(Activation::Reminder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_reminder_link() {
        assert_eq!(parse_activation("brisk-app:reminder/1"), Some(Activation::Reminder(1)));
        assert_eq!(parse_activation("BRISK-APP:reminder/42"), Some(Activation::Reminder(42)));
        assert_eq!(parse_activation("Brisk-App:reminder/9223372036854775807"), Some(Activation::Reminder(i64::MAX)));
    }

    #[test]
    fn rejects_other_forms() {
        for bad in [
            "brisk-app:reminder/0",
            "brisk-app:reminder/-1",
            "brisk-app:reminder/1/x",
            "brisk-app:reminder/+1",
            "brisk-app:reminder/1 ",
            "brisk-app:reminder/",
            "brisk-app:evil",
            "brisk-app://reminder/1",
            "https://x",
            "brisk-app:reminder/99999999999999999999",
            "--type=renderer",
            "",
        ] {
            assert_eq!(parse_activation(bad), None, "{bad:?}");
        }
    }
}
