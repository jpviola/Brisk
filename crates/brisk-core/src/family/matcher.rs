//! Domain matching for the family filter.

use crate::family::kinds::Kind;
use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use url::{Host, Url};

/// A set of blocked or allowed domains; a domain also covers its subdomains.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DomainSet {
    domains: HashSet<String>,
}

impl DomainSet {
    /// One domain per line. Accepts plain lines, hosts-file lines (`0.0.0.0 domain`)
    /// and adblock lines (`||domain^`); skips blanks, comments and anything that isn't
    /// a hostname with at least two labels.
    pub fn parse(text: &str) -> DomainSet {
        let mut domains = HashSet::new();
        for line in text.lines() {
            if let Some(d) = parse_line(line) {
                domains.insert(d);
            }
        }
        DomainSet { domains }
    }

    pub fn len(&self) -> usize {
        self.domains.len()
    }

    pub fn is_empty(&self) -> bool {
        self.domains.is_empty()
    }

    /// The domains in the set, in no particular order.
    pub fn domains(&self) -> impl Iterator<Item = &str> {
        self.domains.iter().map(String::as_str)
    }

    /// Adds every domain of `other`.
    pub fn extend(&mut self, other: &DomainSet) {
        self.domains.extend(other.domains.iter().cloned());
    }

    /// Removes every entry that covers an exempt domain (the domain itself, a subdomain
    /// of it, or a parent of it); returns how many were removed.
    pub fn remove_exempt(&mut self, exempt: &DomainSet) -> usize {
        let before = self.domains.len();
        for d in &exempt.domains {
            for c in domain_candidates(d) {
                self.domains.remove(c);
            }
        }
        self.domains.retain(|e| !exempt.contains_host(e));
        before - self.domains.len()
    }

    /// True if `host` (already normalized) or any parent domain is in the set.
    /// A bare TLD is never looked up.
    pub fn contains_host(&self, host: &str) -> bool {
        domain_candidates(host).any(|d| self.domains.contains(d))
    }
}

fn parse_line(line: &str) -> Option<String> {
    let line = line.split('#').next()?.trim();
    if line.is_empty() || line.starts_with('!') {
        return None;
    }
    let token = if let Some(rest) = line.strip_prefix("||") {
        rest.split(['^', '$', '/']).next()?
    } else {
        let mut parts = line.split_whitespace();
        let first = parts.next()?;
        match parts.next() {
            // hosts-file line: address, then the name
            Some(second) if first.parse::<IpAddr>().is_ok() => second,
            Some(_) => return None,
            None => first,
        }
    };
    normalize_domain(token)
}

/// Lowercase, punycode, no trailing dot; `None` unless it is a hostname with at
/// least two labels.
pub fn normalize_domain(s: &str) -> Option<String> {
    let s = s.trim().trim_end_matches('.');
    if s.is_empty() || s.len() > 253 {
        return None;
    }
    let Ok(Host::Domain(d)) = Host::parse(s) else { return None };
    let ok = d.contains('.')
        && d.split('.').all(|l| !l.is_empty() && l.len() <= 63)
        && d.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_' | '.'));
    ok.then_some(d)
}

/// `host` and each parent domain with at least two labels.
pub(crate) fn domain_candidates(host: &str) -> impl Iterator<Item = &str> {
    let mut rest = Some(host);
    std::iter::from_fn(move || {
        let cur = rest?;
        if !cur.contains('.') {
            rest = None;
            return None;
        }
        rest = cur.split_once('.').map(|(_, r)| r);
        Some(cur)
    })
}

/// Why a page was blocked; the block screen words its message from this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockReason {
    /// On the parent's blocked list.
    Parent,
    /// A social site switched off for this computer.
    Social,
    /// A kind of site a parent's switch (or the age group's default) turns off.
    Switched(Kind),
    /// A kind of harmful site blocked for everyone.
    Harmful(Kind),
    /// A public IP address typed or linked in the main frame.
    Address,
}

impl BlockReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            BlockReason::Parent => "parent",
            BlockReason::Social => "social",
            BlockReason::Switched(k) | BlockReason::Harmful(k) => k.id(),
            BlockReason::Address => "address",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Block { domain: String, reason: BlockReason },
}

#[derive(Debug, Clone, Default)]
pub struct Filter {
    /// The pornography list (HaGeZi), replaced live by the weekly download.
    pub blocklist: DomainSet,
    /// The other always-blocked kinds (drugs, weapons, terrorism, hate).
    pub harmful: Vec<(Kind, DomainSet)>,
    /// Switch kinds that are off for this computer (applies whatever `local_blocking` says).
    pub switched: Vec<(Kind, DomainSet)>,
    pub extra_blocked: DomainSet,
    /// Social sites switched off (applies whatever `local_blocking` says).
    pub social_blocked: DomainSet,
    pub allowed: DomainSet,
    /// domain → allowed until (ms since the epoch, exclusive)
    pub temp_allowed: HashMap<String, u64>,
    pub local_blocking: bool,
}

impl Filter {
    pub fn check(&self, url: &str, is_main_frame: bool, now_ms: u64) -> Verdict {
        let Ok(parsed) = Url::parse(url) else { return Verdict::Allow };
        if !matches!(parsed.scheme(), "http" | "https" | "ws" | "wss") {
            return Verdict::Allow;
        }
        let block = |domain: String, reason: BlockReason| Verdict::Block { domain, reason };
        match parsed.host() {
            Some(Host::Domain(d)) => {
                let host = d.trim_end_matches('.');
                let temp_ok = domain_candidates(host)
                    .chain(std::iter::once(host))
                    .any(|c| self.temp_allowed.get(c).is_some_and(|&until| now_ms < until));
                if temp_ok || self.allowed.contains_host(host) {
                    Verdict::Allow
                } else if self.extra_blocked.contains_host(host) {
                    block(host.to_string(), BlockReason::Parent)
                } else if self.social_blocked.contains_host(host) {
                    block(host.to_string(), BlockReason::Social)
                } else if let Some((k, _)) = self.switched.iter().find(|(_, s)| s.contains_host(host)) {
                    block(host.to_string(), BlockReason::Switched(*k))
                } else if !self.local_blocking {
                    Verdict::Allow
                } else if self.blocklist.contains_host(host) {
                    block(host.to_string(), BlockReason::Harmful(Kind::Porn))
                } else if let Some((k, _)) = self.harmful.iter().find(|(_, s)| s.contains_host(host)) {
                    block(host.to_string(), BlockReason::Harmful(*k))
                } else {
                    Verdict::Allow
                }
            }
            Some(Host::Ipv4(ip)) => self.check_ip(IpAddr::V4(ip), is_main_frame, now_ms),
            Some(Host::Ipv6(ip)) => self.check_ip(IpAddr::V6(ip), is_main_frame, now_ms),
            None => Verdict::Allow,
        }
    }

    fn check_ip(&self, ip: IpAddr, is_main_frame: bool, now_ms: u64) -> Verdict {
        let text = ip.to_string();
        let temp_ok = self.temp_allowed.get(&text).is_some_and(|&until| now_ms < until);
        if is_main_frame && is_public(ip) && !temp_ok {
            Verdict::Block { domain: text, reason: BlockReason::Address }
        } else {
            Verdict::Allow
        }
    }
}

fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_public_v4(v4),
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => is_public_v4(v4),
            None => is_public_v6(v6),
        },
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let shared = ip.octets()[0] == 100 && (ip.octets()[1] & 0xc0) == 64; // 100.64.0.0/10
    !(ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.is_unspecified() || ip.is_broadcast() || shared)
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    let seg = ip.segments()[0];
    let unique_local = (seg & 0xfe00) == 0xfc00;
    let link_local = (seg & 0xffc0) == 0xfe80;
    !(ip.is_loopback() || ip.is_unspecified() || unique_local || link_local)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::family::kinds::Kind;
    use std::collections::HashMap;

    fn filter(list: &str) -> Filter {
        Filter {
            blocklist: DomainSet::parse(list),
            harmful: Vec::new(),
            switched: Vec::new(),
            extra_blocked: DomainSet::default(),
            social_blocked: DomainSet::default(),
            allowed: DomainSet::default(),
            temp_allowed: HashMap::new(),
            local_blocking: true,
        }
    }

    fn blocked(f: &Filter, url: &str) -> bool {
        matches!(f.check(url, true, 0), Verdict::Block { .. })
    }

    #[test]
    fn blocks_listed_domain_and_subdomains() {
        let f = filter("example-adult.com");
        assert!(blocked(&f, "https://example-adult.com/"));
        assert!(blocked(&f, "https://a.b.example-adult.com/x"));
        assert!(!blocked(&f, "https://notexample-adult.com/"));
        assert_eq!(
            f.check("https://www.example-adult.com/", true, 0),
            Verdict::Block { domain: "www.example-adult.com".into(), reason: BlockReason::Harmful(Kind::Porn) }
        );
    }

    #[test]
    fn normalizes_host() {
        let f = filter("example-adult.com");
        assert!(blocked(&f, "HTTPS://EXAMPLE-ADULT.COM./x"));
        assert!(blocked(&f, "https://user:pw@example-adult.com/"));
        assert!(blocked(&f, "https://example-adult.com:8443/"));
    }

    #[test]
    fn unicode_and_punycode_match() {
        let f = filter("xn--mnchen-3ya.de\nbücher.example");
        assert!(blocked(&f, "https://münchen.de/"));
        assert!(blocked(&f, "https://xn--mnchen-3ya.de/"));
        assert!(blocked(&f, "https://xn--bcher-kva.example/"));
        assert!(blocked(&f, "https://BÜCHER.example/"));
    }

    #[test]
    fn ws_checked() {
        let f = filter("example-adult.com");
        assert!(blocked(&f, "ws://example-adult.com/socket"));
        assert!(blocked(&f, "wss://cdn.example-adult.com/socket"));
    }

    #[test]
    fn other_schemes_allowed() {
        let f = filter("example-adult.com");
        for url in ["data:text/html,example-adult.com", "brisk://newtab/", "file:///C:/example-adult.com", "not a url"] {
            assert_eq!(f.check(url, true, 0), Verdict::Allow, "{url}");
        }
    }

    #[test]
    fn allow_overrides_list() {
        let mut f = filter("example-adult.com");
        f.allowed = DomainSet::parse("example-adult.com");
        assert!(!blocked(&f, "https://www.example-adult.com/"));
    }

    #[test]
    fn temp_allow_expires() {
        let mut f = filter("example-adult.com");
        f.temp_allowed.insert("example-adult.com".into(), 3_600_000);
        assert_eq!(f.check("https://example-adult.com/", true, 1_000), Verdict::Allow);
        assert_eq!(f.check("https://sub.example-adult.com/", true, 3_599_999), Verdict::Allow);
        assert!(matches!(f.check("https://example-adult.com/", true, 3_600_000), Verdict::Block { .. }));
    }

    #[test]
    fn extra_blocked_without_list() {
        let mut f = filter("example-adult.com");
        f.local_blocking = false;
        f.extra_blocked = DomainSet::parse("games.example");
        assert!(!blocked(&f, "https://example-adult.com/"));
        assert!(blocked(&f, "https://www.games.example/"));
    }

    #[test]
    fn public_ip_main_frame_blocked() {
        let f = filter("");
        assert!(blocked(&f, "http://203.0.113.5/"));
        assert!(blocked(&f, "http://[2001:db8::1]/"));
        assert!(!blocked(&f, "http://192.168.1.1/"));
        assert!(!blocked(&f, "http://127.0.0.1:8080/"));
        assert!(!blocked(&f, "http://10.0.0.2/"));
        assert!(!blocked(&f, "http://169.254.1.1/"));
        assert!(!blocked(&f, "http://[::1]/"));
        assert!(!blocked(&f, "http://[fe80::1]/"));
        assert_eq!(f.check("http://203.0.113.5/img.png", false, 0), Verdict::Allow);
    }

    #[test]
    fn parse_formats() {
        let set = DomainSet::parse(
            "# comment\n\nplain.example\n0.0.0.0 hosts.example\n127.0.0.1 local.example # trailing\n||adblock.example^\n||opts.example^$third-party\n! adblock comment\nnot a domain\n???\nTrailing.Example.\n",
        );
        for d in ["plain.example", "hosts.example", "local.example", "adblock.example", "opts.example", "trailing.example"] {
            assert!(set.contains_host(d), "{d}");
        }
        assert_eq!(set.len(), 6);
    }

    #[test]
    fn never_matches_tld() {
        let set = DomainSet::parse("com\nlocalhost\nexample-adult.com");
        assert_eq!(set.len(), 1);
        assert!(!set.contains_host("example.com"));
        assert!(!set.contains_host("com"));
    }

    #[test]
    #[ignore]
    fn check_under_50us() {
        let text: String = (0..500_000).map(|i| format!("site{i}.adult{}.example\n", i % 100)).collect();
        let mut f = filter(&text);
        assert_eq!(f.blocklist.len(), 500_000);
        let set = |n: usize| DomainSet::parse(&(0..1000).map(|i| format!("k{n}x{i}.example\n")).collect::<String>());
        f.harmful = Kind::ALWAYS[1..].iter().enumerate().map(|(n, k)| (*k, set(n))).collect();
        f.switched = Kind::SWITCHES.iter().enumerate().map(|(n, k)| (*k, set(n + 10))).collect();
        let urls: Vec<String> = (0..100_000).map(|i| format!("https://a.b.page{i}.clean{}.example/path?q={i}", i % 50)).collect();
        let start = std::time::Instant::now();
        let mut blocked_count = 0;
        for u in &urls {
            if matches!(f.check(u, true, 0), Verdict::Block { .. }) {
                blocked_count += 1;
            }
        }
        let avg = start.elapsed().as_secs_f64() * 1e6 / urls.len() as f64;
        println!("average check: {avg:.2} us");
        assert_eq!(blocked_count, 0);
        assert!(avg < 50.0, "average {avg} us");
    }

    fn reason(f: &Filter, url: &str) -> Option<BlockReason> {
        match f.check(url, true, 0) {
            Verdict::Block { reason, .. } => Some(reason),
            Verdict::Allow => None,
        }
    }

    fn kinds_filter() -> Filter {
        Filter {
            blocklist: DomainSet::parse("both.example\nporn.example"),
            extra_blocked: DomainSet::parse("both.example"),
            social_blocked: DomainSet::parse("both.example\nsocial.example"),
            harmful: vec![(Kind::Drugs, DomainSet::parse("drugs.example\nmulti.example"))],
            switched: vec![(Kind::Cults, DomainSet::parse("cults.example\nmulti.example"))],
            local_blocking: true,
            ..Filter::default()
        }
    }

    #[test]
    fn reason_order() {
        let f = kinds_filter();
        assert_eq!(reason(&f, "https://both.example/"), Some(BlockReason::Parent));
        assert_eq!(reason(&f, "https://social.example/"), Some(BlockReason::Social));
        assert_eq!(reason(&f, "https://cults.example/"), Some(BlockReason::Switched(Kind::Cults)));
        assert_eq!(reason(&f, "https://porn.example/"), Some(BlockReason::Harmful(Kind::Porn)));
        assert_eq!(reason(&f, "https://www.drugs.example/"), Some(BlockReason::Harmful(Kind::Drugs)));
        assert_eq!(reason(&f, "https://multi.example/"), Some(BlockReason::Switched(Kind::Cults)));
        assert_eq!(reason(&f, "http://203.0.113.5/"), Some(BlockReason::Address));
    }

    #[test]
    fn reason_strings() {
        assert_eq!(BlockReason::Harmful(Kind::Porn).as_str(), "porn");
        assert_eq!(BlockReason::Harmful(Kind::Drugs).as_str(), "drugs");
        assert_eq!(BlockReason::Switched(Kind::Dating).as_str(), "dating");
        assert_eq!(BlockReason::Parent.as_str(), "parent");
        assert_eq!(BlockReason::Social.as_str(), "social");
        assert_eq!(BlockReason::Address.as_str(), "address");
    }

    #[test]
    fn allow_beats_every_kind() {
        let mut f = kinds_filter();
        f.allowed = DomainSet::parse("porn.example\ndrugs.example");
        f.temp_allowed.insert("cults.example".into(), 100);
        assert_eq!(reason(&f, "https://porn.example/"), None);
        assert_eq!(reason(&f, "https://drugs.example/"), None);
        assert_eq!(f.check("https://cults.example/", true, 99), Verdict::Allow);
        assert!(matches!(f.check("https://cults.example/", true, 100), Verdict::Block { .. }), "the unlock expired");
    }

    #[test]
    fn local_blocking_covers_only_always_kinds() {
        let mut f = kinds_filter();
        f.local_blocking = false;
        assert_eq!(reason(&f, "https://porn.example/"), None);
        assert_eq!(reason(&f, "https://drugs.example/"), None);
        assert_eq!(reason(&f, "https://cults.example/"), Some(BlockReason::Switched(Kind::Cults)));
    }

    #[test]
    fn exemption_drops_parents_and_children() {
        let mut s = DomainSet::parse("example.org\nsect.church.test\nother.test");
        let n = s.remove_exempt(&DomainSet::parse("church.example.org\nchurch.test"));
        assert_eq!(n, 2);
        assert!(!s.contains_host("church.example.org"));
        assert!(!s.contains_host("sect.church.test"));
        assert!(s.contains_host("other.test"));
    }
}
