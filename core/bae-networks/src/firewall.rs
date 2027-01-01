//! Whether the system's firewall lets other devices connect to this program.
//!
//! bae reads Windows Firewall alone ([`machine_firewall`]). A blocked port gives
//! a server no error there: it listens, and no connection arrives.

use std::collections::BTreeMap;
use std::net::Ipv4Addr;
use std::ops::RangeInclusive;
use std::sync::Arc;

use crate::NetworkAddress;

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
    /// What each interface connects through, by its name. An interface of
    /// another kind than these is not in it.
    pub kinds: BTreeMap<String, InterfaceKind>,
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

/// The kinds of interface that a rule can name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterfaceKind {
    Lan,
    Wireless,
    /// A connection that Windows dials, as its own VPN client does.
    RemoteAccess,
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
    pub addresses: LocalAddresses,
    /// The interfaces it is for, by their names; none for each one.
    pub interfaces: Option<Vec<String>>,
    /// The kinds of interface it is for; none for each one.
    pub kinds: Option<Vec<InterfaceKind>>,
    /// Whether it is for the connections of some other machines alone, which
    /// bae's devices may or may not be.
    pub narrowed: bool,
}

/// What a rule is for of something that this machine has many of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Local<T> {
    Every,
    These(Vec<RangeInclusive<T>>),
}

/// The ports of this machine that a rule is for.
pub type LocalPorts = Local<u16>;

/// The addresses of this machine that a rule is for. bae serves on IPv4 alone,
/// so a rule's IPv6 addresses are not in it.
pub type LocalAddresses = Local<Ipv4Addr>;

impl<T: PartialOrd> Local<T> {
    /// A rule's text, whose parts `range` reads, where `*` or no text is every
    /// one.
    fn read(text: &str, range: impl Fn(&str) -> Option<RangeInclusive<T>>) -> Self {
        let text = text.trim();
        if text.is_empty() || text == "*" {
            return Self::Every;
        }
        Self::These(text.split(',').map(str::trim).filter_map(range).collect())
    }

    fn include(&self, one: T) -> bool {
        match self {
            Self::Every => true,
            Self::These(ranges) => ranges.iter().any(|range| range.contains(&one)),
        }
    }
}

impl LocalPorts {
    /// The ports as a rule's text has them: `4610,5000-5010`, where `*` or no
    /// text is every port. A word such as `RPC` stands for ports that the
    /// system gives its own services, which bae never listens on.
    pub fn parse(text: &str) -> Self {
        Self::read(text, |part| {
            let (first, last) = part.split_once('-').unwrap_or((part, part));
            Some(first.trim().parse().ok()?..=last.trim().parse().ok()?)
        })
    }
}

impl LocalAddresses {
    /// The addresses as a rule's text has them: one address, a range of two
    /// with `-`, or a subnet with its mask or the length of its prefix.
    pub fn parse(text: &str) -> Self {
        Self::read(text, |part| {
            if let Some((first, last)) = part.split_once('-') {
                return Some(first.trim().parse().ok()?..=last.trim().parse().ok()?);
            }
            let (address, mask) = part.split_once('/').unwrap_or((part, "32"));
            let address = u32::from(address.parse::<Ipv4Addr>().ok()?);
            let mask = match mask.parse::<Ipv4Addr>() {
                Ok(mask) => u32::from(mask),
                // A shift by each of the 32 bits leaves none of the prefix.
                Err(_) => match 32_u32.checked_sub(mask.parse().ok()?)? {
                    32 => 0,
                    rest => u32::MAX << rest,
                },
            };
            Some((address & mask).into()..=(address | !mask).into())
        })
    }
}

impl Firewall {
    /// Whether a device on `network` can connect to this program at `port`. A
    /// rule that blocks goes before one that allows, as the firewall has it. A
    /// rule for some other machines alone blocks none of the others, and lets
    /// some device in when it allows.
    pub fn lets_in(&self, network: &NetworkAddress, port: u16) -> bool {
        let interface = &network.interface;
        // The firewall takes a network that it has not sorted for a public one.
        let profile = self.networks.get(interface).copied().unwrap_or(FirewallProfile::Public);
        let kind = self.kinds.get(interface);
        let default = match self.policy(profile) {
            ProfilePolicy::Off => return true,
            ProfilePolicy::BlocksAll => return false,
            ProfilePolicy::Rules { default } => default,
        };
        let mut matching = self.rules.iter().filter(|rule| {
            rule.profiles.contains(&profile)
                && rule.ports.include(port)
                && rule.addresses.include(network.address)
                && rule.interfaces.as_ref().is_none_or(|named| named.contains(interface))
                && rule.kinds.as_ref().is_none_or(|kinds| kind.is_some_and(|k| kinds.contains(k)))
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
