use super::*;

fn network(interface: &str, address: [u8; 4]) -> NetworkAddress {
    NetworkAddress {
        interface: interface.to_string(),
        address: address.into(),
        point_to_point: false,
    }
}

fn one(interface: &str) -> ChosenNetwork {
    ChosenNetwork::Interface(interface.to_string())
}

fn reach(chosen: &ChosenNetwork, listed: &[NetworkAddress]) -> Result<Reach, NoReach<()>> {
    chosen.reach(Ok(listed))
}

#[test]
fn a_choice_reaches_the_addresses_of_its_networks_and_no_others() {
    let (wifi, vpn) = (network("en0", [192, 168, 1, 20]), network("utun4", [100, 64, 0, 3]));
    let listed = [wifi.clone(), vpn.clone()];

    let this_machine = reach(&ChosenNetwork::ThisMachine, &listed).unwrap();
    assert_eq!(this_machine.bind_address(), Ipv4Addr::LOCALHOST);
    assert_eq!(this_machine.network_addresses(), []);

    let vpn_alone = reach(&one("utun4"), &listed).unwrap();
    assert_eq!(vpn_alone.bind_address(), vpn.address);
    assert_eq!(vpn_alone.network_addresses(), std::slice::from_ref(&vpn));

    let every = reach(&ChosenNetwork::Every, &listed).unwrap();
    assert_eq!(every.bind_address(), Ipv4Addr::UNSPECIFIED);
    assert_eq!(every.network_addresses(), [wifi, vpn]);
}

#[test]
fn a_network_with_no_address_is_not_connected() {
    assert_eq!(
        reach(&one("en0"), &[network("en5", [10, 0, 0, 5])]),
        Err(NoReach::NotConnected { interface: "en0".to_string() })
    );
}

#[test]
fn unread_addresses_stand_in_the_way_of_a_network_and_not_of_this_machine() {
    let unread = Err::<Vec<NetworkAddress>, _>("refused");
    for chosen in [one("en0"), ChosenNetwork::Every] {
        assert_eq!(chosen.reach(unread.clone()), Err(NoReach::Unread("refused")));
    }
    assert_eq!(ChosenNetwork::ThisMachine.reach(unread), Ok(Reach::ThisMachine));
}
