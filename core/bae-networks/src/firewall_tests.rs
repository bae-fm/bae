use super::*;
use FirewallProfile::{Private, Public};
use RuleAction::{Allow, Block};

const PORT: u16 = 4610;
const BAE: &str = r"C:\Users\Ana\AppData\Local\bae\current\bae.exe";

/// The firewall as Windows installs it, with Wi-Fi at home and a VPN that
/// Windows takes for public, and with `rules`.
fn firewall(rules: Vec<IncomingRule>) -> Firewall {
    let policy = ProfilePolicy::Rules { default: Block };
    Firewall {
        program: BAE.into(),
        domain: policy,
        private: policy,
        public: policy,
        networks: BTreeMap::from([("Wi-Fi".into(), Private), ("Tailscale".into(), Public)]),
        kinds: BTreeMap::from([("Wi-Fi".into(), InterfaceKind::Wireless)]),
        rules,
    }
}

/// A rule for bae at each port, on home networks.
fn rule(action: RuleAction) -> IncomingRule {
    IncomingRule {
        action,
        profiles: vec![Private],
        program: Some(BAE.into()),
        ports: LocalPorts::Every,
        addresses: LocalAddresses::Every,
        interfaces: None,
        kinds: None,
        narrowed: false,
    }
}

fn network(interface: &str, address: [u8; 4]) -> NetworkAddress {
    let (interface, address) = (interface.into(), address.into());
    NetworkAddress { interface, address, point_to_point: false }
}

fn wifi() -> NetworkAddress {
    network("Wi-Fi", [192, 168, 1, 20])
}

fn tailscale() -> NetworkAddress {
    network("Tailscale", [100, 64, 0, 3])
}

#[track_caller]
fn assert_wifi(firewall: &Firewall, lets_in: bool) {
    assert_eq!(firewall.lets_in(&wifi(), PORT), lets_in, "{firewall:?}");
}

/// Windows has asked nothing yet, or the person cancelled its question.
#[test]
fn a_program_with_no_rule_is_blocked() {
    assert_wifi(&firewall(vec![]), false);
}

#[test]
fn a_program_that_the_person_allowed_is_let_in_on_that_profile() {
    let firewall = firewall(vec![rule(Allow)]);
    assert_wifi(&firewall, true);
    assert!(!firewall.lets_in(&tailscale(), PORT));
}

#[test]
fn a_network_that_windows_has_not_sorted_is_public() {
    let firewall = firewall(vec![IncomingRule { profiles: vec![Public], ..rule(Allow) }]);
    assert!(firewall.lets_in(&network("Ethernet 2", [10, 0, 0, 7]), PORT));
    assert_wifi(&firewall, false);
}

#[test]
fn a_rule_that_blocks_goes_before_one_that_allows() {
    assert_wifi(&firewall(vec![rule(Allow), rule(Block)]), false);
    let allows = ProfilePolicy::Rules { default: Allow };
    assert_wifi(&Firewall { private: allows, ..firewall(vec![rule(Block)]) }, false);
}

#[test]
fn a_firewall_that_is_off_or_allows_by_default_blocks_nothing() {
    let off = Firewall { private: ProfilePolicy::Off, ..firewall(vec![rule(Block)]) };
    assert_wifi(&off, true);
    let allows = ProfilePolicy::Rules { default: Allow };
    assert_wifi(&Firewall { private: allows, ..firewall(vec![]) }, true);
}

#[test]
fn a_profile_that_blocks_each_connection_ignores_the_rules() {
    let blocks = Firewall { private: ProfilePolicy::BlocksAll, ..firewall(vec![rule(Allow)]) };
    assert_wifi(&blocks, false);
}

#[test]
fn a_rule_that_opens_the_port_for_each_program_lets_bae_in() {
    let opens = |ports: &str| IncomingRule {
        program: None,
        ports: LocalPorts::parse(ports),
        ..rule(Allow)
    };
    assert_wifi(&firewall(vec![opens("4610")]), true);
    assert_wifi(&firewall(vec![opens("80, 4600-4700")]), true);
    assert_wifi(&firewall(vec![opens("*")]), true);
    assert_wifi(&firewall(vec![opens("4611,RPC")]), false);
}

#[test]
fn a_rule_for_bae_at_another_port_says_nothing_of_this_one() {
    let other = IncomingRule { ports: LocalPorts::parse("4533"), ..rule(Allow) };
    assert_wifi(&firewall(vec![other]), false);
}

/// A portable copy that the person moved has another path than the one they
/// allowed. Windows compares paths without case.
#[test]
fn a_rule_is_for_the_program_at_its_path() {
    let moved = IncomingRule { program: Some(r"D:\bae\bae.exe".into()), ..rule(Allow) };
    assert_wifi(&firewall(vec![moved]), false);
    let other_case = IncomingRule { program: Some(BAE.to_uppercase()), ..rule(Allow) };
    assert_wifi(&firewall(vec![other_case]), true);
}

/// A VPN's installer opens each port of the VPN's own address, for home networks
/// too.
#[test]
fn a_rule_for_one_address_says_nothing_of_another_network() {
    let for_addresses = |action, text: &str| IncomingRule {
        program: None,
        profiles: vec![Private, Public],
        addresses: LocalAddresses::parse(text),
        ..rule(action)
    };
    let vpn = firewall(vec![for_addresses(Allow, "100.64.0.3")]);
    assert!(vpn.lets_in(&tailscale(), PORT));
    assert_wifi(&vpn, false);
    assert_wifi(&firewall(vec![rule(Allow), for_addresses(Block, "192.168.1.20")]), false);
    assert_wifi(&firewall(vec![rule(Allow), for_addresses(Block, "100.64.0.3")]), true);
}

#[test]
fn a_rules_addresses_are_one_a_range_or_a_subnet() {
    for includes in
        ["192.168.1.20", "10.0.0.1, 192.168.1.0/24", "192.168.1.0/255.255.255.0", "0.0.0.0/0"]
    {
        assert!(LocalAddresses::parse(includes).include(wifi().address), "{includes}");
    }
    assert!(LocalAddresses::parse("192.168.1.2-192.168.1.20").include(wifi().address));
    for leaves_out in ["192.168.1.21", "192.168.2.0/24", "fe80::1", "192.168.1.0/40"] {
        assert!(!LocalAddresses::parse(leaves_out).include(wifi().address), "{leaves_out}");
    }
}

#[test]
fn a_rule_for_one_interface_says_nothing_of_another() {
    let on =
        |action, name: &str| IncomingRule { interfaces: Some(vec![name.into()]), ..rule(action) };
    assert_wifi(&firewall(vec![on(Allow, "Ethernet")]), false);
    assert_wifi(&firewall(vec![on(Allow, "Wi-Fi")]), true);
    assert_wifi(&firewall(vec![rule(Allow), on(Block, "Wi-Fi")]), false);
    assert_wifi(&firewall(vec![rule(Allow), on(Block, "Ethernet")]), true);
}

#[test]
fn a_rule_for_a_kind_of_interface_says_nothing_of_the_others() {
    let on = |action, kind| IncomingRule { kinds: Some(vec![kind]), ..rule(action) };
    assert_wifi(&firewall(vec![on(Allow, InterfaceKind::Lan)]), false);
    assert_wifi(&firewall(vec![on(Allow, InterfaceKind::Wireless)]), true);
    assert_wifi(&firewall(vec![rule(Allow), on(Block, InterfaceKind::Wireless)]), false);
}

#[test]
fn a_rule_for_some_machines_lets_some_in_and_blocks_no_others() {
    let some = |action| IncomingRule { narrowed: true, ..rule(action) };
    assert_wifi(&firewall(vec![some(Allow)]), true);
    assert_wifi(&firewall(vec![rule(Allow), some(Block)]), true);
}
