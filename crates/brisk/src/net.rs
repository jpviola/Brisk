//! The one HTTP client setup for Brisk's own downloads (blocklist, ratings list).

use std::time::Duration;

/// The same for every user: names the project, carries nothing about the user.
pub const USER_AGENT: &str = concat!("Brisk/", env!("CARGO_PKG_VERSION"), " (+https://github.com/jpviola/Brisk)");

/// An HTTP agent with Brisk's User-Agent and an overall timeout. No cookies are kept.
pub fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(timeout)).user_agent(USER_AGENT).build().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_agent_names_the_project_only() {
        assert!(USER_AGENT.starts_with("Brisk/"));
        assert!(USER_AGENT.ends_with(" (+https://github.com/jpviola/Brisk)"));
    }
}
