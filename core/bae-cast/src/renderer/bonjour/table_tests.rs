use super::*;
use crate::test_support::v4;

fn key(service_type: RendererServiceType, name: &str) -> ServiceKey {
    ServiceKey { service_type, name: name.to_string(), domain: "local.".to_string() }
}

fn cast_key(name: &str) -> ServiceKey {
    key(RendererServiceType::GoogleCast, name)
}

fn txt_of(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn resolved_with(change: Option<ServiceChange>) -> ServiceAdvert {
    match change {
        Some(ServiceChange::Resolved(advert)) => advert,
        other => panic!("expected a resolved service, got {other:?}"),
    }
}

#[test]
fn a_service_is_reported_once_it_resolves_and_has_an_address() {
    let mut table = BonjourTable::default();
    let living = cast_key("Living Room");

    assert_eq!(table.found(&living, 4), Sighting::New);
    let resolved = table.resolved(
        &living,
        "Living-Room.local.",
        8009,
        txt_of(&[("id", "abc"), ("fn", "Den")]),
    );
    assert!(resolved.look_up_host);
    assert_eq!(resolved.change, None, "no address yet, so nothing to reach");

    let advert = resolved_with(table.address(&living, v4(192, 168, 1, 20), true));
    assert_eq!(advert.fullname, "Living Room._googlecast._tcp.local.");
    assert_eq!(advert.port, 8009);
    assert_eq!(advert.addresses, vec![v4(192, 168, 1, 20)]);
    assert_eq!(advert.txt, txt_of(&[("id", "abc"), ("fn", "Den")]));
}

#[test]
fn a_service_found_on_a_second_interface_is_resolved_once() {
    let mut table = BonjourTable::default();
    let living = cast_key("Living Room");

    assert_eq!(table.found(&living, 4), Sighting::New);
    assert_eq!(table.found(&living, 7), Sighting::Known);
}

#[test]
fn a_second_address_adds_to_the_first() {
    let mut table = BonjourTable::default();
    let living = cast_key("Living Room");
    table.found(&living, 4);
    table.resolved(&living, "host.local.", 8009, HashMap::new());
    table.address(&living, v4(192, 168, 1, 20), true);

    let advert = resolved_with(table.address(&living, "fd00::20".parse().unwrap(), true));

    assert_eq!(advert.addresses, vec![v4(192, 168, 1, 20), "fd00::20".parse().unwrap()]);
}

#[test]
fn an_address_repeated_is_kept_once() {
    let mut table = BonjourTable::default();
    let living = cast_key("Living Room");
    table.found(&living, 4);
    table.resolved(&living, "host.local.", 8009, HashMap::new());
    table.address(&living, v4(192, 168, 1, 20), true);

    let advert = resolved_with(table.address(&living, v4(192, 168, 1, 20), true));

    assert_eq!(advert.addresses, vec![v4(192, 168, 1, 20)]);
}

#[test]
fn the_last_address_going_removes_the_service() {
    let mut table = BonjourTable::default();
    let living = cast_key("Living Room");
    table.found(&living, 4);
    table.resolved(&living, "host.local.", 8009, HashMap::new());
    table.address(&living, v4(192, 168, 1, 20), true);

    assert_eq!(
        table.address(&living, v4(192, 168, 1, 20), false),
        Some(ServiceChange::Removed {
            fullname: "Living Room._googlecast._tcp.local.".to_string()
        })
    );
    assert_eq!(table.address(&living, v4(192, 168, 1, 20), false), None);
}

#[test]
fn a_new_record_for_the_same_host_reports_the_service_again() {
    let mut table = BonjourTable::default();
    let living = cast_key("Living Room");
    table.found(&living, 4);
    table.resolved(&living, "host.local.", 8009, txt_of(&[("fn", "Den")]));
    table.address(&living, v4(192, 168, 1, 20), true);

    let again = table.resolved(&living, "host.local.", 8009, txt_of(&[("fn", "Study")]));

    assert!(!again.look_up_host, "the host is the same, so its addresses stand");
    let advert = resolved_with(again.change);
    assert_eq!(advert.txt, txt_of(&[("fn", "Study")]));
    assert_eq!(advert.addresses, vec![v4(192, 168, 1, 20)]);
}

#[test]
fn a_new_host_drops_the_old_hosts_addresses() {
    let mut table = BonjourTable::default();
    let living = cast_key("Living Room");
    table.found(&living, 4);
    table.resolved(&living, "old.local.", 8009, HashMap::new());
    table.address(&living, v4(192, 168, 1, 20), true);

    let moved = table.resolved(&living, "new.local.", 8009, HashMap::new());

    assert!(moved.look_up_host);
    assert_eq!(moved.change, None);
    let advert = resolved_with(table.address(&living, v4(192, 168, 1, 30), true));
    assert_eq!(advert.addresses, vec![v4(192, 168, 1, 30)]);
}

#[test]
fn a_service_stays_until_every_interface_has_lost_it() {
    let mut table = BonjourTable::default();
    let living = cast_key("Living Room");
    table.found(&living, 4);
    table.found(&living, 7);
    table.resolved(&living, "host.local.", 8009, HashMap::new());
    table.address(&living, v4(192, 168, 1, 20), true);

    assert_eq!(table.lost(&living, 4), Lost { gone: false, change: None });
    assert_eq!(
        table.lost(&living, 7),
        Lost {
            gone: true,
            change: Some(ServiceChange::Removed {
                fullname: "Living Room._googlecast._tcp.local.".to_string()
            }),
        }
    );
}

#[test]
fn a_service_lost_before_it_resolved_is_forgotten_without_a_change() {
    let mut table = BonjourTable::default();
    let living = cast_key("Living Room");
    table.found(&living, 4);

    assert_eq!(table.lost(&living, 4), Lost { gone: true, change: None });
    assert_eq!(table.found(&living, 4), Sighting::New);
}

#[test]
fn answers_for_a_service_not_found_are_ignored() {
    let mut table = BonjourTable::default();
    let living = cast_key("Living Room");

    let resolved = table.resolved(&living, "host.local.", 8009, HashMap::new());
    assert_eq!(resolved, Resolved { look_up_host: false, change: None });
    assert_eq!(table.address(&living, v4(192, 168, 1, 20), true), None);
    assert_eq!(table.lost(&living, 4), Lost { gone: false, change: None });
}

#[test]
fn the_same_name_on_two_service_types_is_two_services() {
    let mut table = BonjourTable::default();
    let airplay = key(RendererServiceType::AirPlay, "Kitchen");
    let raop = key(RendererServiceType::Raop, "Kitchen");

    assert_eq!(table.found(&airplay, 4), Sighting::New);
    assert_eq!(table.found(&raop, 4), Sighting::New);
    table.resolved(&raop, "kitchen.local.", 7000, HashMap::new());
    let advert = resolved_with(table.address(&raop, v4(10, 0, 0, 5), true));
    assert_eq!(advert.fullname, "Kitchen._raop._tcp.local.");
}

#[test]
fn a_resolved_advert_maps_to_the_receiver_the_mdns_browse_would_make() {
    let mut table = BonjourTable::default();
    let living = cast_key("Living Room");
    table.found(&living, 4);
    table.resolved(
        &living,
        "host.local.",
        8009,
        parse_txt(b"\x07id=abc1\x0eFN=Living Room\x08md=Cast!"),
    );
    let advert = resolved_with(table.address(&living, v4(192, 168, 1, 20), true));

    let device = crate::cast::discovery::device_from_advert(&advert)
        .expect("a device with an id and an address");

    assert_eq!(device.id, "abc1");
    assert_eq!(device.name, "Living Room");
    assert_eq!(device.model.as_deref(), Some("Cast!"));
}

#[test]
fn a_resolved_raop_advert_maps_to_an_airplay_receiver() {
    let mut table = BonjourTable::default();
    let raop = key(RendererServiceType::Raop, "A483E771D10D@Kitchen");
    table.found(&raop, 4);
    table.resolved(&raop, "kitchen.local.", 7000, parse_txt(b"\x08am=Boxy1"));
    let advert = resolved_with(table.address(&raop, v4(10, 0, 0, 5), true));

    let device = crate::airplay::discovery::device_from_advert(
        crate::airplay::discovery::AirPlayService::Raop,
        &advert,
    )
    .expect("a receiver with an address");

    assert_eq!(device.id, "A483E771D10D");
    assert_eq!(device.name, "Kitchen");
    assert_eq!(device.model.as_deref(), Some("Boxy1"));
    assert_eq!((device.addr, device.port), (v4(10, 0, 0, 5), 7000));
}

#[test]
fn txt_strings_split_at_the_first_equals_sign_with_lower_case_keys() {
    let txt = parse_txt(b"\x07ID=a=b=\x04flag\x04a=bc\x03=no");

    assert_eq!(txt, txt_of(&[("id", "a=b="), ("flag", ""), ("a", "bc")]));
}

#[test]
fn a_txt_string_longer_than_the_record_ends_it() {
    assert_eq!(parse_txt(b"\x03a=1\x09b=2"), txt_of(&[("a", "1")]));
    assert_eq!(parse_txt(b""), HashMap::new());
}

#[test]
fn a_txt_key_stated_twice_keeps_the_first() {
    assert_eq!(parse_txt(b"\x03a=1\x03A=2"), txt_of(&[("a", "1")]));
}

#[test]
fn removing_all_removes_only_the_services_reported_as_resolved() {
    let mut table = BonjourTable::default();
    let living = cast_key("Living Room");
    let den = cast_key("Den");
    table.found(&living, 4);
    table.resolved(&living, "host.local.", 8009, HashMap::new());
    table.address(&living, v4(192, 168, 1, 20), true);
    table.found(&den, 4);

    assert_eq!(
        table.remove_all(),
        vec![(
            RendererServiceType::GoogleCast,
            ServiceChange::Removed { fullname: "Living Room._googlecast._tcp.local.".to_string() }
        )]
    );
    assert_eq!(table.found(&den, 4), Sighting::New, "the table is empty");
}
