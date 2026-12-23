//! Rating tags and faith traditions.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tradition {
    Catholic,
    Christian,
    Jewish,
    Muslim,
    Hindu,
    Buddhist,
    Sikh,
    Bahai,
    Shinto,
    Taoist,
    Confucian,
    Jain,
}

pub const TRADITIONS: [Tradition; 12] = [
    Tradition::Catholic,
    Tradition::Christian,
    Tradition::Jewish,
    Tradition::Muslim,
    Tradition::Hindu,
    Tradition::Buddhist,
    Tradition::Sikh,
    Tradition::Bahai,
    Tradition::Shinto,
    Tradition::Taoist,
    Tradition::Confucian,
    Tradition::Jain,
];

impl Tradition {
    pub fn as_str(&self) -> &'static str {
        match self {
            Tradition::Catholic => "catholic",
            Tradition::Christian => "christian",
            Tradition::Jewish => "jewish",
            Tradition::Muslim => "muslim",
            Tradition::Hindu => "hindu",
            Tradition::Buddhist => "buddhist",
            Tradition::Sikh => "sikh",
            Tradition::Bahai => "bahai",
            Tradition::Shinto => "shinto",
            Tradition::Taoist => "taoist",
            Tradition::Confucian => "confucian",
            Tradition::Jain => "jain",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Tradition::Catholic => "Catholic",
            Tradition::Christian => "Christian",
            Tradition::Jewish => "Jewish",
            Tradition::Muslim => "Muslim",
            Tradition::Hindu => "Hindu",
            Tradition::Buddhist => "Buddhist",
            Tradition::Sikh => "Sikh",
            Tradition::Bahai => "Bahá'í",
            Tradition::Shinto => "Shinto",
            Tradition::Taoist => "Taoist",
            Tradition::Confucian => "Confucian",
            Tradition::Jain => "Jain",
        }
    }

    fn parse(s: &str) -> Option<Tradition> {
        TRADITIONS.into_iter().find(|t| t.as_str() == s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tag {
    Educational,
    Positive,
    FamilyFriendly,
    Faith(Tradition),
    AdHeavy,
    Untrusted,
    Mixed,
}

impl Tag {
    pub fn parse(s: &str) -> Option<Tag> {
        Some(match s {
            "educational" => Tag::Educational,
            "positive" => Tag::Positive,
            "family-friendly" => Tag::FamilyFriendly,
            "ad-heavy" => Tag::AdHeavy,
            "untrusted" => Tag::Untrusted,
            "mixed" => Tag::Mixed,
            _ => Tag::Faith(Tradition::parse(s.strip_prefix("faith:")?)?),
        })
    }

    pub fn as_str(&self) -> String {
        match self {
            Tag::Educational => "educational".into(),
            Tag::Positive => "positive".into(),
            Tag::FamilyFriendly => "family-friendly".into(),
            Tag::Faith(t) => format!("faith:{}", t.as_str()),
            Tag::AdHeavy => "ad-heavy".into(),
            Tag::Untrusted => "untrusted".into(),
            Tag::Mixed => "mixed".into(),
        }
    }

    /// A tag that makes the whole site Caution, whatever else it carries.
    pub fn is_caution(&self) -> bool {
        matches!(self, Tag::AdHeavy | Tag::Untrusted)
    }
}

impl Serialize for Tag {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.as_str())
    }
}

impl<'de> Deserialize<'de> for Tag {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Tag::parse(&s).ok_or_else(|| serde::de::Error::custom(format!("unknown tag {s:?}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_round_trip() {
        for s in ["educational", "positive", "family-friendly", "faith:christian", "faith:catholic", "faith:bahai", "faith:shinto", "faith:taoist", "faith:confucian", "faith:jain", "ad-heavy", "untrusted", "mixed"] {
            assert_eq!(Tag::parse(s).unwrap().as_str(), s);
        }
        assert_eq!(Tag::parse("faith:pastafarian"), None);
        assert_eq!(Tag::parse("faith"), None);
        assert_eq!(Tag::parse("Educational"), None, "tags are lowercase");
        assert_eq!(serde_json::to_string(&Tag::Faith(Tradition::Jewish)).unwrap(), "\"faith:jewish\"");
    }

    #[test]
    fn every_tradition_has_a_name_and_label() {
        assert_eq!(TRADITIONS[0], Tradition::Catholic);
        for t in TRADITIONS {
            assert_eq!(Tag::parse(&format!("faith:{}", t.as_str())), Some(Tag::Faith(t)));
        }
        assert_eq!(Tradition::Bahai.label(), "Bahá'í");
        assert_eq!(Tradition::Christian.as_str(), "christian");
    }
}
