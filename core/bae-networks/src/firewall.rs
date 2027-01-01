//! Whether the system's firewall lets other devices connect to this program.
//!
//! bae reads Windows Firewall alone ([`machine_firewall`]). A blocked port gives
//! a server no error there: it listens, and no connection arrives.

use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use std::sync::Arc;

#[cfg(windows)]
mod windows;

/// Reads the firewall as it stands now.
pub type FirewallReader = dyn Fn() -> Result<Firewall, FirewallError> + Send + Sync;

/// The firewall could not be read, with what was said of it.
#[derive(Debug, thiserror::Error)]
#[error("couldn't read the firewall: {0}")]
pub struct FirewallError(#[source] pub Box<dyn std::error::Error + Send + Sync>);

/// What reads this machine's firewall: none on a system whose firewall bae
/// doesn't read.
pub fn machine_firewall() -> Option<Arc<FirewallReader>> {
    #[cfg(windows)]
    return Some(Arc::new(windows::read));
    #[cfg(not(windows))]
    None
}

/// The firewall as it stands for this program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Firewall {
    /// This program's file, by its whole path.
    pub program: String,
    pub domain: ProfilePolicy,
    pub private: ProfilePolicy,
    pub public: ProfilePolicy,
    /// The profile of each connected network, by its interface's name.
    pub networks: BTreeMap<String, FirewallProfile>,
    pub rules: Vec<IncomingRule>,
}

/// The kinds of network that the firewall has settings for, as the person or
/// the computer's domain sorted them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FirewallProfile {
    Domain,
    Private,
    Public,
}

/// What the firewall does with the connections that come in on the networks of
/// one profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfilePolicy {
    /// It is off, and lets each one in.
    Off,
    /// It blocks each one, whatever the rules say.
    BlocksAll,
    /// The rules decide, and `default` is for a connection with no rule.
    Rules { default: RuleAction },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleAction {
    Allow,
    Block,
}

/// One enabled rule for the TCP connections that come in to a program such as
/// this one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingRule {
    pub action: RuleAction,
    pub profiles: Vec<FirewallProfile>,
    /// The program it is for, by its file's whole path; none for each program.
    pub program: Option<String>,
    pub ports: LocalPorts,
    /// Whether it is for some connections alone, such as those from one
    /// address.
    pub narrowed: bool,
}

/// The ports of this machine that a rule is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalPorts {
    Every,
    These(Vec<RangeInclusive<u16>>),
}

impl LocalPorts {
    /// The ports as a rule's text has them: `4610,5000-5010`, where `*` or no
    /// text is every port. A word such as `RPC` stands for ports that the
    /// system gives its own services, which bae never listens on.
    pub fn parse(text: &str) -> Self {
        let text = text.trim();
        if text.is_empty() || text == "*" {
            return Self::Every;
        }
        let range = |part: &str| {
            let (first, last) = part.split_once('-').unwrap_or((part, part));
            Some(first.trim().parse().ok()?..=last.trim().parse().ok()?)
        };
        Self::These(text.split(',').filter_map(range).collect())
    }

    fn include(&self, port: u16) -> bool {
        match self {
            Self::Every => true,
            Self::These(ranges) => ranges.iter().any(|range| range.contains(&port)),
        }
    }
}

impl Firewall {
    /// Whether a device on `interface`'s network can connect to this program at
    /// `port`. A rule that blocks goes before one that allows, as the firewall
    /// has it. A rule for some connections alone blocks none of the others, and
    /// lets some device in when it allows.
    pub fn lets_in(&self, interface: &str, port: u16) -> bool {
        // The firewall takes a network that it has not sorted for a public one.
        let profile = self.networks.get(interface).copied().unwrap_or(FirewallProfile::Public);
        let default = match self.policy(profile) {
            ProfilePolicy::Off => return true,
            ProfilePolicy::BlocksAll => return false,
            ProfilePolicy::Rules { default } => default,
        };
        let mut matching = self.rules.iter().filter(|rule| {
            rule.profiles.contains(&profile)
                && rule.ports.include(port)
                && rule.program.as_ref().is_none_or(|program| self.is_this_program(program))
        });
        if matching.clone().any(|rule| rule.action == RuleAction::Block && !rule.narrowed) {
            return false;
        }
        default == RuleAction::Allow || matching.any(|rule| rule.action == RuleAction::Allow)
    }

    fn policy(&self, profile: FirewallProfile) -> ProfilePolicy {
        match profile {
            FirewallProfile::Domain => self.domain,
            FirewallProfile::Private => self.private,
            FirewallProfile::Public => self.public,
        }
    }

    /// Whether `file` is this program's, by Windows's rule that the case of a
    /// path's letters says nothing.
    fn is_this_program(&self, file: &str) -> bool {
        file.to_lowercase() == self.program.to_lowercase()
    }
}

#[cfg(test)]
#[path = "firewall_tests.rs"]
mod tests;
