//! What a device shows of the relay, by coven's state of it and the person's
//! switch.

use std::time::{Duration, UNIX_EPOCH};

use super::*;
use bae_store::test_fixtures::temp_db;

/// A device of a library in the cloud, in a build that has a relay.
fn nothing() -> RelayStanding {
    RelayStanding {
        route: None,
        serving: None,
        serving_until: None,
        vouch: None,
        vouch_until: None,
        vouch_next: None,
        turned_on: None,
    }
}

fn at(seconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(seconds)
}

/// The keeping computer as it shows `serving` while its person has the relay on.
fn on(serving: Option<RelayServing>) -> ComputerAtRelay {
    let standing = RelayStanding { serving, turned_on: Some(true), ..nothing() };
    match standing.shown().unwrap() {
        Some(Relay::Computer(computer)) => computer,
        shown => panic!("this computer keeps the library: {shown:?}"),
    }
}

/// How a phone that the computer's addresses reach shows `vouch`.
fn phone(vouch: RelayVouch) -> Option<VouchStanding> {
    let route = Some(ComputerRoute::Local);
    let standing = RelayStanding { route, vouch: Some(vouch), ..nothing() };
    match standing.shown().unwrap() {
        Some(Relay::Device(device)) => {
            assert!(!device.carries_connection);
            device.vouch.map(|vouch| vouch.standing)
        }
        None => None,
        shown => panic!("another computer keeps the library: {shown:?}"),
    }
}

#[test]
fn a_computer_shows_how_it_stands_while_the_relay_is_on() {
    // coven says off until it took the switch.
    assert_eq!(on(Some(RelayServing::Off)), ComputerAtRelay::Connecting);
    assert_eq!(on(Some(RelayServing::Connecting)), ComputerAtRelay::Connecting);
    assert_eq!(on(Some(RelayServing::Open)), ComputerAtRelay::Running);
    assert_eq!(on(Some(RelayServing::NoVouch)), ComputerAtRelay::WaitingForVouch);
    assert_eq!(on(Some(RelayServing::Blocked)), ComputerAtRelay::Blocked);
}

/// A computer that another program keeps from its port doesn't serve, and coven
/// has no standing for it.
#[test]
fn a_computer_that_does_not_serve_has_no_connection() {
    assert_eq!(on(None), ComputerAtRelay::NotConnected);
}

#[test]
fn a_computer_that_lost_the_relay_has_no_connection() {
    assert_eq!(on(Some(RelayServing::Unreachable)), ComputerAtRelay::NotConnected);
}

#[test]
fn a_computer_whose_place_another_connection_took_has_no_connection() {
    assert_eq!(on(Some(RelayServing::Replaced)), ComputerAtRelay::NotConnected);
}

#[test]
fn a_computer_that_met_a_fault_at_the_relay_has_no_connection() {
    assert_eq!(on(Some(RelayServing::Fault)), ComputerAtRelay::NotConnected);
}

#[test]
fn a_computer_over_the_days_limit_says_until_when() {
    let standing = RelayStanding {
        serving: Some(RelayServing::OverLimit),
        serving_until: Some(86_400_000),
        turned_on: Some(true),
        ..nothing()
    };
    let until = at(86_400);
    let shown = Some(Relay::Computer(ComputerAtRelay::OverLimit { until }));
    assert_eq!(standing.shown().unwrap(), shown);
}

/// The switch is off as soon as the person turned it, while coven still closes
/// the connection.
#[test]
fn a_computer_with_the_relay_off_says_off() {
    let serving = Some(RelayServing::Open);
    let standing = RelayStanding { serving, turned_on: Some(false), ..nothing() };
    assert_eq!(standing.shown().unwrap(), Some(Relay::Computer(ComputerAtRelay::Off)));
}

#[test]
fn a_phone_shows_how_it_stands() {
    use VouchStanding as V;
    assert_eq!(phone(RelayVouch::Valid), Some(V::Vouches));
    assert_eq!(phone(RelayVouch::Asking), Some(V::Asking));
    assert_eq!(phone(RelayVouch::NeedsConnection), Some(V::NeedsConnection));
    assert_eq!(phone(RelayVouch::TooManyComputers), Some(V::TooManyComputers));
    assert_eq!(phone(RelayVouch::Unanswered), Some(V::NoAnswer));
    assert_eq!(phone(RelayVouch::TooManyRequests), Some(V::NoAnswer));
    assert_eq!(phone(RelayVouch::Fault), Some(V::NoAnswer));
    assert_eq!(phone(RelayVouch::CannotAttest), Some(V::CannotAttest));
    assert_eq!(phone(RelayVouch::Revoked), Some(V::CannotAttest));
}

/// A renewal that failed shows beside the end of the vouch that still stands.
#[test]
fn a_failed_renewal_leaves_the_end_of_the_vouch() {
    let standing = RelayStanding {
        route: Some(ComputerRoute::Relay),
        vouch: Some(RelayVouch::Unanswered),
        vouch_until: Some(9_000),
        vouch_next: Some(4_000),
        ..nothing()
    };
    let vouch = Some(PhoneVouch {
        standing: VouchStanding::NoAnswer,
        until: Some(at(9)),
        next: Some(at(4)),
    });
    let shown = Some(Relay::Device(DeviceAtRelay { carries_connection: true, vouch }));
    assert_eq!(standing.shown().unwrap(), shown);
}

/// A laptop has no key to vouch with, and uses the relay all the same.
#[test]
fn a_laptop_shows_only_that_the_relay_carries_its_connection() {
    let standing = RelayStanding { route: Some(ComputerRoute::Relay), ..nothing() };
    let device = DeviceAtRelay { carries_connection: true, vouch: None };
    assert_eq!(standing.shown().unwrap(), Some(Relay::Device(device)));
}

#[test]
fn a_device_shows_nothing_where_the_relay_does_nothing_for_it() {
    assert_eq!(nothing().shown().unwrap(), None);
    let direct = RelayStanding { route: Some(ComputerRoute::External), ..nothing() };
    assert_eq!(direct.shown().unwrap(), None);
    assert_eq!(phone(RelayVouch::Off), None);
}

/// The library reads the switch while this computer keeps it in a build that has a
/// relay.
#[tokio::test]
async fn the_library_reads_the_switch_while_there_is_one() {
    let (db, _tmp) = temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let sync = crate::test_fixtures::test_sync_status(&db);
    let shown = async || {
        let mut shown = crate::test_fixtures::subscribe_relay(&db);
        shown.next_inline().await.unwrap().unwrap()
    };
    assert_eq!(shown().await, None);
    sync.record_relay(Some(RelaySwitch::On)).await.unwrap();
    assert_eq!(shown().await, Some(Relay::Computer(ComputerAtRelay::NotConnected)));
    sync.record_relay(Some(RelaySwitch::Off)).await.unwrap();
    assert_eq!(shown().await, Some(Relay::Computer(ComputerAtRelay::Off)));
    sync.record_relay(None).await.unwrap();
    assert_eq!(shown().await, None);
}
