//! Which Chromium sandbox can run on this Linux computer (the preflight in
//! docs/superpowers/specs/2026-12-24-brisk-linux-schools-design.md). Pure: the facts are
//! gathered by the caller.

/// What the preflight found on this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SandboxFacts {
    /// `chrome-sandbox` next to Brisk is owned by root with the setuid bit (mode 4755).
    pub helper_setuid_root: bool,
    /// Unprivileged user namespaces are allowed (`kernel.unprivileged_userns_clone`, if present, is 1).
    pub userns_allowed: bool,
    /// AppArmor restricts unprivileged user namespaces (Ubuntu 23.10 and newer).
    pub apparmor_restricts_userns: bool,
    /// Brisk's own AppArmor profile, which allows them for Brisk, confines this process
    /// (see [`confined_by_brisk_profile`]).
    pub apparmor_profile_loaded: bool,
}

/// The sandbox Chromium will use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SandboxKind {
    /// User namespaces (Chromium's first choice).
    Namespaces,
    /// The setuid `chrome-sandbox` helper.
    SetuidHelper,
}

/// Why no sandbox can run: Brisk then refuses to start, never runs unprotected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SandboxProblem {
    NoneAvailable,
}

/// Namespaces when they are allowed and AppArmor doesn't block them for Brisk, else the
/// setuid helper, else nothing.
pub fn choose(f: &SandboxFacts) -> Result<SandboxKind, SandboxProblem> {
    if f.userns_allowed && (!f.apparmor_restricts_userns || f.apparmor_profile_loaded) {
        Ok(SandboxKind::Namespaces)
    } else if f.helper_setuid_root {
        Ok(SandboxKind::SetuidHelper)
    } else {
        Err(SandboxProblem::NoneAvailable)
    }
}

/// Whether an AppArmor label, as `/proc/self/attr/apparmor/current` gives it (for example
/// `brisk (unconfined)`), is Brisk's own profile. Ordinary users can't read the kernel's
/// list of loaded profiles, but every process can read its own label.
pub fn confined_by_brisk_profile(label: &str) -> bool {
    label.split_whitespace().next() == Some("brisk")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(helper: bool, userns: bool, restricts: bool, profile: bool) -> SandboxFacts {
        SandboxFacts { helper_setuid_root: helper, userns_allowed: userns, apparmor_restricts_userns: restricts, apparmor_profile_loaded: profile }
    }

    #[test]
    fn sandbox_choice_table() {
        use SandboxKind::*;
        // (helper, userns, restricts, profile) → choice
        type Row = ((bool, bool, bool, bool), Result<SandboxKind, SandboxProblem>);
        let table: &[Row] = &[
            ((false, true, false, false), Ok(Namespaces)),
            ((true, true, false, false), Ok(Namespaces)),
            ((false, true, true, true), Ok(Namespaces)),
            ((true, true, true, true), Ok(Namespaces)),
            // Ubuntu 24.04 without Brisk's AppArmor profile: namespaces are restricted.
            ((true, true, true, false), Ok(SetuidHelper)),
            ((false, true, true, false), Err(SandboxProblem::NoneAvailable)),
            // User namespaces turned off.
            ((true, false, false, false), Ok(SetuidHelper)),
            ((true, false, true, true), Ok(SetuidHelper)),
            ((false, false, false, false), Err(SandboxProblem::NoneAvailable)),
            ((false, false, true, true), Err(SandboxProblem::NoneAvailable)),
        ];
        for ((h, u, r, p), want) in table {
            assert_eq!(choose(&facts(*h, *u, *r, *p)), *want, "helper {h} userns {u} restricts {r} profile {p}");
        }
    }

    #[test]
    fn apparmor_label_names_the_brisk_profile() {
        assert!(confined_by_brisk_profile("brisk (unconfined)\n"));
        assert!(confined_by_brisk_profile("brisk (enforce)"));
        assert!(!confined_by_brisk_profile("unconfined\n"));
        assert!(!confined_by_brisk_profile(""));
        assert!(!confined_by_brisk_profile("brisk-other (enforce)"));
        assert!(!confined_by_brisk_profile("snap.firefox.firefox (enforce)"));
    }
}
