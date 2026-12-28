use std::sync::Arc;

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{AddDeviceCalls, LibrarySessionHandle};
use bae_gpui_bae_kit_store::{PulledSubscription, PulledValues};

use crate::fake_core_contract::{answer, change, command, host, open};
use crate::{FakeAddDevice, OwedAnswers};

#[test]
fn add_device() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    command(
        handle.answers(),
        "add_device",
        || settings.pairing.clone().add_device(),
        |pairing| assert_eq!(pairing.id, "1"),
    );
}

#[test]
fn end_add_device() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let pairing = &settings.pairing;
    change(
        handle.answers(),
        "end_add_device",
        pairing.follow_add_device("1".into()).unwrap(),
        || pairing.clone().end_add_device("1".into()),
        |status, ()| assert!(matches!(status, BridgeAddDeviceStatus::Forgotten)),
    );
}

/// The read of a pairing whose new device asks to be added, and the request it asks with.
fn asking(
    line: &OwedAnswers,
    pairing: &FakeAddDevice,
) -> (Arc<PulledValues<BridgeAddDeviceStatus>>, Arc<BridgeAddDeviceRequest>) {
    let read = pairing.follow_add_device("1".into()).unwrap();
    let request = BridgeAddDeviceRequest::for_test("Test device", 412_778);
    pairing.deliver(BridgeAddDeviceStatus::Waiting { request: Some(request.clone()) });
    drop(answer(line, read.clone().next()).unwrap());
    (read, request)
}

#[test]
fn approve_device() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let pairing = &settings.pairing;
    let (read, request) = asking(handle.answers(), pairing);
    change(
        handle.answers(),
        "approve_add_device",
        read,
        || pairing.clone().decide_add_device(request.clone(), true),
        |status, ()| {
            assert!(
                matches!(status, BridgeAddDeviceStatus::Approved { device_name } if device_name == "Test device")
            )
        },
    );
}

#[test]
fn decline_device() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let pairing = &settings.pairing;
    let (read, request) = asking(handle.answers(), pairing);
    change(
        handle.answers(),
        "decline_add_device",
        read,
        || pairing.clone().decide_add_device(request.clone(), false),
        |status, ()| {
            assert!(matches!(
                status,
                BridgeAddDeviceStatus::Ended { end: BridgeAddDeviceEnd::Declined }
            ))
        },
    );
}
