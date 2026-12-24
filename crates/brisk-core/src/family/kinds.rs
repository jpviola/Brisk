//! The kinds of harmful site: always blocked, or switched by a parent per age group.

use crate::family::ages::AgeGroup;
use crate::family::matcher::DomainSet;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;

/// A kind of harmful site; its id names the `?reason=` of the block screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Porn,
    Drugs,
    Weapons,
    Terrorism,
    Hate,
    Dating,
    Strangers,
    Cults,
    Esoteric,
    Pseudoscience,
}

impl Kind {
    /// Blocked for everyone (while Brisk's harmful-site lists are on).
    pub const ALWAYS: [Kind; 5] = [Kind::Porn, Kind::Drugs, Kind::Weapons, Kind::Terrorism, Kind::Hate];
    /// A parent switches these per computer; the default follows the age group.
    pub const SWITCHES: [Kind; 5] = [Kind::Dating, Kind::Strangers, Kind::Cults, Kind::Esoteric, Kind::Pseudoscience];

    pub fn id(self) -> &'static str {
        match self {
            Kind::Porn => "porn",
            Kind::Drugs => "drugs",
            Kind::Weapons => "weapons",
            Kind::Terrorism => "terrorism",
            Kind::Hate => "hate",
            Kind::Dating => "dating",
            Kind::Strangers => "strangers",
            Kind::Cults => "cults",
            Kind::Esoteric => "esoteric",
            Kind::Pseudoscience => "pseudoscience",
        }
    }

    pub fn from_id(s: &str) -> Option<Kind> {
        Kind::ALWAYS.into_iter().chain(Kind::SWITCHES).find(|k| k.id() == s)
    }

    pub fn is_switch(self) -> bool {
        Kind::SWITCHES.contains(&self)
    }

    /// The Family page's name for the kind, from the `rust-kind-<id>` message.
    pub fn label(self, words: &crate::l10n::Catalog) -> String {
        words.t(&format!("rust-kind-{}", self.id()), &[])
    }

    /// Whether the kind is allowed when no parent has chosen: switch kinds only for adults,
    /// always kinds never.
    pub fn default_on(self, age: AgeGroup) -> bool {
        self.is_switch() && age == AgeGroup::Adult
    }
}

static EMPTY: LazyLock<DomainSet> = LazyLock::new(DomainSet::default);

/// One domain set per kind.
#[derive(Debug, Clone, Default)]
pub struct KindLists {
    sets: HashMap<Kind, DomainSet>,
}

impl KindLists {
    /// The kind's domains; empty when none were loaded.
    pub fn get(&self, k: Kind) -> &DomainSet {
        self.sets.get(&k).unwrap_or(&EMPTY)
    }

    /// Adds `set` to the kind's domains.
    pub fn add(&mut self, k: Kind, set: &DomainSet) {
        self.sets.entry(k).or_default().extend(set);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::family::ages::AgeGroup;

    #[test]
    fn ids_round_trip() {
        for k in Kind::ALWAYS.into_iter().chain(Kind::SWITCHES) {
            assert_eq!(Kind::from_id(k.id()), Some(k));
        }
        assert_eq!(Kind::Pseudoscience.id(), "pseudoscience");
        assert_eq!(serde_json::to_string(&Kind::Esoteric).unwrap(), "\"esoteric\"");
        assert_eq!(Kind::from_id("adult"), None);
    }

    #[test]
    fn defaults_per_age() {
        for k in Kind::SWITCHES {
            assert!(k.is_switch());
            assert!(!k.default_on(AgeGroup::Child));
            assert!(!k.default_on(AgeGroup::Teen));
            assert!(k.default_on(AgeGroup::Adult));
        }
        for k in Kind::ALWAYS {
            assert!(!k.default_on(AgeGroup::Adult));
            assert!(!k.is_switch());
        }
    }

    #[test]
    fn labels() {
        let en = crate::l10n::Catalog::new(crate::l10n::Lang::En);
        assert_eq!(Kind::Strangers.label(&en), "Chat with strangers");
        assert_eq!(Kind::Cults.label(&en), "Cults and fanatical groups");
        assert_eq!(Kind::Esoteric.label(&en), "Esoteric and new age");
        assert_eq!(Kind::Pseudoscience.label(&en), "Pseudo-science and paranormal");
    }

    #[test]
    fn kind_labels_follow_the_language() {
        let es = crate::l10n::Catalog::new(crate::l10n::Lang::Es);
        assert_eq!(Kind::Strangers.label(&es), "Chat con desconocidos");
        assert_eq!(Kind::Porn.label(&es), "Pornografía");
        for k in Kind::ALWAYS.into_iter().chain(Kind::SWITCHES) {
            assert!(!k.label(&es).starts_with("rust-"), "{k:?} has no message");
        }
    }

    #[test]
    fn missing_kind_list_is_empty() {
        let mut k = KindLists::default();
        assert!(k.get(Kind::Drugs).is_empty());
        k.add(Kind::Drugs, &crate::family::matcher::DomainSet::parse("a.test"));
        k.add(Kind::Drugs, &crate::family::matcher::DomainSet::parse("b.test"));
        assert_eq!(k.get(Kind::Drugs).len(), 2);
    }
}
