//! Age groups and the category lists they turn on (social media, chat with strangers, dating).

use crate::family::kinds::{Kind, KindLists};
use crate::family::matcher::{normalize_domain, DomainSet};
use serde::{Deserialize, Serialize};

/// Who uses the computer, chosen at first run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AgeGroup {
    Child,
    Teen,
    Adult,
}

/// One social site a parent can switch on or off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocialSite {
    /// The site's first domain; names the parent's switch.
    pub id: String,
    pub label: String,
    pub domains: Vec<String>,
}

/// One site per line: `Label: domain domain ...`. Skips comments, blank lines and lines
/// without a valid domain.
pub fn parse_social_list(text: &str) -> Vec<SocialSite> {
    text.lines()
        .filter_map(|line| {
            let line = line.split('#').next()?.trim();
            let (label, domains) = line.split_once(':')?;
            let label = label.trim();
            let domains: Vec<String> = domains.split_whitespace().filter_map(normalize_domain).collect();
            if label.is_empty() || domains.is_empty() {
                return None;
            }
            Some(SocialSite { id: domains[0].clone(), label: label.to_string(), domains })
        })
        .collect()
}

/// The social sites and the domains of every kind of site (built into brisk.dll).
#[derive(Debug, Clone, Default)]
pub struct CategoryLists {
    pub social: Vec<SocialSite>,
    pub kinds: KindLists,
}

impl CategoryLists {
    pub fn parse(social: &str, strangers: &str, dating: &str) -> CategoryLists {
        let mut kinds = KindLists::default();
        kinds.add(Kind::Strangers, &DomainSet::parse(strangers));
        kinds.add(Kind::Dating, &DomainSet::parse(dating));
        CategoryLists { social: parse_social_list(social), kinds }
    }
}

/// Whether social sites start switched on for an age group.
pub fn social_default_on(age: AgeGroup) -> bool {
    !matches!(age, AgeGroup::Child)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_social_lines() {
        let sites = parse_social_list(
            "# comment\n\nTikTok: tiktok.com tiktokv.com\nBroken line without colon\nNothing: not_a_domain\n  Instagram :  Instagram.COM  \n",
        );
        assert_eq!(sites.len(), 2);
        assert_eq!(sites[0].id, "tiktok.com");
        assert_eq!(sites[0].label, "TikTok");
        assert_eq!(sites[0].domains, vec!["tiktok.com".to_string(), "tiktokv.com".to_string()]);
        assert_eq!(sites[1].id, "instagram.com");
        assert_eq!(sites[1].label, "Instagram");
    }

    #[test]
    fn shipped_lists_parse() {
        let cats = CategoryLists::parse(
            include_str!("../../../brisk/assets/lists/social.txt"),
            include_str!("../../../brisk/assets/lists/strangers-chat.txt"),
            include_str!("../../../brisk/assets/lists/dating.txt"),
        );
        assert!(cats.social.len() >= 12, "{} social sites", cats.social.len());
        let (strangers, dating) = (cats.kinds.get(Kind::Strangers).len(), cats.kinds.get(Kind::Dating).len());
        assert!(strangers >= 15, "{strangers} stranger-chat domains");
        assert!(dating >= 15, "{dating} dating domains");
        let ids: Vec<&str> = cats.social.iter().map(|s| s.id.as_str()).collect();
        for id in ["tiktok.com", "instagram.com", "whatsapp.com", "discord.com", "reddit.com"] {
            assert!(ids.contains(&id), "{id} missing");
        }
    }

    #[test]
    fn social_defaults_per_age() {
        assert!(!social_default_on(AgeGroup::Child));
        assert!(social_default_on(AgeGroup::Teen));
        assert!(social_default_on(AgeGroup::Adult));
    }

    #[test]
    fn age_group_serializes_camel_case() {
        assert_eq!(serde_json::to_string(&AgeGroup::Child).unwrap(), "\"child\"");
        assert_eq!(serde_json::from_str::<AgeGroup>("\"teen\"").unwrap(), AgeGroup::Teen);
    }
}
