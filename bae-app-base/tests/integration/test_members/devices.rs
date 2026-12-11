//! People and devices: Add Device's pairing, removing a device, and the
//! devices read without a provider.

use bae_app_base::test_libraries::{run_library_test, run_two_device_test, TestDevice};
use bae_members::membership::RegisteredDevice;

/// The first device's status of a pairing, once the new device's request has
/// come: waiting for the person's decision, with the name the new device gave
/// itself.
async fn request_that_comes(
    first: &TestDevice,
    pairing: coven::AddDeviceId,
) -> coven::AddDeviceRequest {
    let mut status = first.membership().follow_add_device(pairing);
    let status = bae_app_base::followed::query_matching(&mut status, |status| {
        matches!(status, Some(coven::AddDeviceStatus::Waiting { request: Some(_) }))
    })
    .await;
    let Some(coven::AddDeviceStatus::Waiting { request: Some(request) }) = status else {
        unreachable!("the status matched a waiting request")
    };
    request
}

/// The person's phone pairs with the QR code Add Device shows, which carries
/// the library's S3 key. Its request reaches the first device while the
/// status is followed, which syncs often; approving it lets the phone in, and
/// the status ends as the phone added.
#[test]
fn an_approved_request_adds_the_device_that_scanned_the_qr_code() {
    run_library_test(async |library| {
        let first = library.first();
        let _often = first.sync_often();
        let adding = first.membership().add_device().await.unwrap();
        let (phone, ()) = tokio::join!(library.pair(&adding.qr_text, None, "Phone"), async {
            let request = request_that_comes(first, adding.id).await;
            assert_eq!(request.device_name, "Phone");
            first.membership().approve_add_device(&request).await.unwrap();
        });
        let phone = phone.expect("the approved request lets the phone in");
        let phone_device = this_device(&phone).await;
        let mut status = first.membership().follow_add_device(adding.id);
        let ended = bae_app_base::followed::query_matching(&mut status, |status| {
            matches!(status, Some(coven::AddDeviceStatus::Ended(_)))
        })
        .await;
        first
            .wait_until("the first device applies the phone's registration", || {
                has_member_device(first, &phone_device.id)
            })
            .await;
        phone.close().await;
        let Some(coven::AddDeviceStatus::Ended(coven::AddDeviceEnd::Added { device, name })) =
            ended
        else {
            panic!("the pairing ended as the phone added: {ended:?}");
        };
        assert_eq!((device, name), (phone_device.id, phone_device.name));
        first.membership().end_add_device(adding.id).await.unwrap();
    });
}

/// The code to type, in groups of four, carries no key: the person types it
/// on the phone with the library's S3 key, and the request goes the same way.
#[test]
fn the_code_to_type_pairs_with_the_s3_key_typed_beside_it() {
    run_library_test(async |library| {
        let first = library.first();
        let _often = first.sync_often();
        let adding = first.membership().add_device().await.unwrap();
        assert_ne!(adding.code, adding.qr_text, "the QR code carries a key the typed one does not");
        let (phone, ()) = tokio::join!(
            library.pair(&adding.code, Some(bae_store::test_devices::owner_credentials()), "Phone"),
            async {
                let request = request_that_comes(first, adding.id).await;
                first.membership().approve_add_device(&request).await.unwrap();
            }
        );
        let phone = phone.expect("the approved request lets the phone in");
        phone.close().await;
    });
}

/// Declining the request ends the pairing without the phone: the phone's call
/// returns none, and the status ends as declined.
#[test]
fn a_declined_request_ends_the_pairing_without_the_device() {
    run_library_test(async |library| {
        let first = library.first();
        let _often = first.sync_often();
        let adding = first.membership().add_device().await.unwrap();
        let (phone, ()) = tokio::join!(library.pair(&adding.qr_text, None, "Phone"), async {
            let request = request_that_comes(first, adding.id).await;
            first.membership().decline_add_device(&request).await.unwrap();
        });
        assert!(phone.is_none(), "a declined request lets no device in");
        let mut status = first.membership().follow_add_device(adding.id);
        bae_app_base::followed::query_matching(&mut status, |status| {
            matches!(status, Some(coven::AddDeviceStatus::Ended(coven::AddDeviceEnd::Declined)))
        })
        .await;
        first.membership().end_add_device(adding.id).await.unwrap();
    });
}

/// Whether `device` lists the device `id` as one that can sync.
async fn has_member_device(device: &TestDevice, id: &coven::DeviceId) -> bool {
    device.membership().registered_devices().await.unwrap().iter().any(|d| &d.id == id)
}

/// This device's own registration, as it lists it.
async fn this_device(device: &TestDevice) -> RegisteredDevice {
    device
        .membership()
        .registered_devices()
        .await
        .unwrap()
        .into_iter()
        .find(|device| device.is_self)
        .expect("the device is registered")
}

/// This device's name is the one its own registration has, as Your devices
/// lists it.
#[test]
fn this_device_is_named_as_your_devices_lists_it() {
    run_library_test(async |library| {
        let first = library.first();
        assert_eq!(
            first.membership().this_device_name().await.unwrap(),
            this_device(first).await.name
        );
    });
}

#[tokio::test]
async fn membership_reads_committed_local_state_without_a_provider() {
    let directory = bae_util::test_files::TestFolder::new();
    let test = bae_app_base::test_libraries::open_test_library(directory.path()).await;
    let devices = test.membership().registered_devices().await.unwrap();
    assert!(test.store().storage_config().await.unwrap().is_none());
    assert!(devices.iter().all(|device| device.is_self));
}

/// Robin's library is on S3, where no account is shared and none holds the
/// storage: removing her own tablet leaves nothing to do at the provider and
/// offers no cut-off, and confirming one is refused as an error, since it
/// can't succeed (§14.2).
#[test]
fn on_s3_no_member_holds_the_storage_and_a_cut_off_cant_be_confirmed() {
    run_two_device_test(async |devices| {
        let (laptop, tablet) = (devices.a(), devices.b());
        let tablet_id = tablet.store().device_id();
        laptop
            .wait_until("the tablet's registration", || has_member_device(laptop, &tablet_id))
            .await;
        let removal = laptop.membership().remove_device_offering_cut_off(tablet_id).await.unwrap();
        assert!(removal.instruction.is_none() && !removal.offers_cut_off, "{removal:?}");
        let answer = laptop.membership().confirm_device_cut_off(tablet_id).await;
        assert!(
            matches!(
                answer,
                Err(coven::SyncError::CutOffRefused(coven::CutOffRefusal::NoAccountShared))
            ),
            "{answer:?}"
        );
    });
}
