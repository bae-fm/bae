use std::{future::Future, sync::Arc, task::Poll};

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{
    AddDeviceCalls, LibrarySessionHandle, LibrarySettings, MembershipReads, RestoreCodeCalls,
};
use bae_gpui_bae_kit_store::{PulledSubscription, PulledValues};
use bae_gpui_services::{
    desktop_services::DesktopServices, importer::Importer, rating_systems_store::RatingSystemsCalls,
};

use crate::fake_core_contract::{answer, open, poll};
use crate::{FakeAddDevice, FakeBridgeHost, FakeSync, OwedAnswers};

fn command<T, F: Future<Output = Result<T, BridgeError>>>(
    line: &OwedAnswers,
    name: &str,
    make: impl Fn() -> F,
    check: impl FnOnce(T),
) {
    line.hold(name);
    let mut call = Box::pin(make());
    assert!(poll(&mut call).is_pending(), "{name}");
    assert!(!line.hand_on_next(), "{name}");
    assert!(matches!(line.snapshot().pending_calls.as_slice(), [call] if call.name == name));
    line.release(name);
    assert!(line.hand_on_next(), "{name}");
    let Poll::Ready(Ok(value)) = poll(&mut call) else { panic!("The fake did not answer {name}") };
    check(value);

    let mut late = Box::pin(make());
    assert!(poll(&mut late).is_pending(), "{name}");
    assert!(line.hand_on_next(), "{name}");
    line.close();
    assert!(matches!(poll(&mut late), Poll::Ready(Err(BridgeError::Cancelled))), "{name}");
    assert!(line.check_for_failure().is_ok());
}

fn change<T, R, S, F>(
    line: &OwedAnswers,
    name: &str,
    read: Arc<S>,
    make: impl Fn() -> F,
    check: impl FnOnce(T, R),
) where
    S: PulledSubscription<Value = T>,
    F: Future<Output = Result<R, BridgeError>>,
{
    drop(answer(line, read.clone().next()).unwrap());
    let mut update = Box::pin(read.clone().next());
    assert!(poll(&mut update).is_pending());
    line.hold(name);
    let mut write = Box::pin(make());
    assert!(poll(&mut write).is_pending());
    assert!(!line.hand_on_next());
    assert!(poll(&mut update).is_pending());
    line.release(name);
    assert!(line.hand_on_next());
    assert!(poll(&mut write).is_pending(), "{name} answered ahead of the changed read");
    assert!(line.hand_on_next());
    let Poll::Ready(Ok(value)) = poll(&mut update) else {
        panic!("{name} did not publish its read")
    };
    let mut update = Box::pin(read.next());
    assert!(poll(&mut update).is_pending());
    assert!(line.hand_on_next());
    let Poll::Ready(Ok(reply)) = poll(&mut write) else { panic!("{name} did not answer") };
    check(value, reply);

    let mut late = Box::pin(make());
    assert!(poll(&mut late).is_pending());
    assert!(line.hand_on_next());
    line.close();
    assert!(matches!(poll(&mut late), Poll::Ready(Err(BridgeError::Cancelled))));
    assert!(matches!(poll(&mut update), Poll::Ready(Err(BridgeError::Cancelled))));
}

fn host() -> Arc<FakeBridgeHost> {
    Arc::new(FakeBridgeHost::device_with_a_library())
}

macro_rules! config_test {
    ($name:ident, $input:expr, $($field:ident).+) => {
        #[test]
        fn $name() {
            let host = host();
            let handle = open(&host, "library-1");
            let settings = handle.settings();
            change(handle.answers(), stringify!($name), settings.subscribe_config(),
                || settings.config.$name($input),
                |config, ()| assert_eq!(config.$($field).+, $input),
            );
        }
    };
}

config_test!(set_pause_between_sides, true, pause_between_sides);
config_test!(set_side_pause_countdown, BridgeSidePauseCountdown::Seconds5, side_pause_countdown);
config_test!(set_loudness, BridgeLoudness::Off, loudness);
config_test!(set_max_concurrent_uploads, 4, max_concurrent_uploads);
config_test!(set_max_concurrent_downloads, 5, max_concurrent_downloads);
config_test!(set_save_embed_cover, false, save_extras.embed_cover);
config_test!(set_save_cover_file, false, save_extras.cover_file);
config_test!(set_save_loudness_tags, false, save_extras.loudness_tags);
config_test!(set_ask_before_unpinning, false, ask_before_unpinning);
config_test!(set_subsonic_enabled, true, subsonic.enabled);
config_test!(set_subsonic_port, 4534, subsonic.port);
config_test!(set_subsonic_username, String::from("listener"), subsonic.username);
config_test!(set_subsonic_network, BridgeSubsonicNetwork::Every, subsonic.network);

#[test]
fn import_settings() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let importer = handle.importer();
    change(
        handle.answers(),
        "set_identify_automatically",
        settings.subscribe_config(),
        || importer.clone().set_identify_automatically(false),
        |row, ()| assert!(!row.identify_automatically),
    );
}

#[test]
fn mcp_config() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "set_mcp_server_config",
        settings.subscribe_config(),
        || settings.config.set_mcp_server_config(true, 47778),
        |row, ()| {
            assert!(row.mcp.enabled);
            assert_eq!(row.mcp.port, 47778);
        },
    );
}

#[test]
fn subsonic_password() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    settings.config.answer_subsonic_password(BridgeSubsonicView {
        status: BridgeSubsonicStatus::Off,
        networks: Vec::new(),
        password_saved: true,
    });
    change(
        handle.answers(),
        "set_subsonic_password",
        settings.subscribe_subsonic(),
        || settings.config.set_subsonic_password("fixture-pass".into()),
        |row, ()| assert!(row.password_saved),
    );
}

#[test]
fn discogs_save() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "save_discogs_token",
        settings.subscribe_config(),
        || settings.config.save_discogs_token("fixture-key".into()),
        |row, result| {
            assert_eq!(result, BridgeDiscogsSaveOutcome::Valid);
            assert!(row.discogs_usable);
        },
    );
}

#[test]
fn discogs_revalidation() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    settings.config.answer_discogs(
        BridgeDiscogsSaveOutcome::Unvalidated,
        Some(BridgeDiscogsTokenStatus::Valid),
    );
    assert_eq!(
        answer(handle.answers(), settings.config.save_discogs_token("fixture-key".into())).unwrap(),
        BridgeDiscogsSaveOutcome::Unvalidated
    );
    change(
        handle.answers(),
        "revalidate_discogs_token",
        settings.subscribe_config(),
        || settings.config.revalidate_discogs_token(),
        |row, ()| assert_eq!(row.discogs_token_status, BridgeDiscogsTokenStatus::Valid),
    );
}

#[test]
fn mcp_token() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let token = settings.config.generate_mcp_token();
    command(
        handle.answers(),
        "set_mcp_token",
        || settings.config.set_mcp_token(token.clone()),
        |()| assert_eq!(answer(handle.answers(), settings.config.get_mcp_token()).unwrap(), token),
    );
}

#[test]
fn library_name() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "rename_library",
        settings.personal.subscribe_library_name(),
        || settings.personal.rename_library("Renamed library".into()),
        |value, ()| assert_eq!(value, "Renamed library"),
    );
}

#[test]
fn rating_system() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let ratings = &settings.personal.ratings;
    change(
        handle.answers(),
        "set_rating_system",
        ratings.subscribe_rating_systems(),
        || ratings.clone().set_rating_system(BridgeRatedItems::Albums, BridgeRatingSystem::Heart),
        |row, ()| assert_eq!(row.albums, BridgeRatingSystem::Heart),
    );
}

#[test]
fn restore_code() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    command(
        handle.answers(),
        "generate_restore_code",
        || settings.personal.restore.clone().generate_restore_code(),
        |code| assert_eq!(code.masked_groups.len(), 3),
    );
}

#[test]
fn add_device() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    command(
        handle.answers(),
        "add_device",
        || settings.personal.pairing.clone().add_device(),
        |pairing| assert_eq!(pairing.id, "1"),
    );
}

#[test]
fn end_add_device() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let pairing = &settings.personal.pairing;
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
    let pairing = &settings.personal.pairing;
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
    let pairing = &settings.personal.pairing;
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

#[test]
fn pause_sync() {
    let host = host();
    let handle = open(&host, "library-1");
    let sync = handle.sync();
    change(
        handle.answers(),
        "set_sync_paused",
        sync.subscribe_uploads_paused(),
        || sync.set_sync_paused(true),
        |paused, ()| assert!(paused),
    );
}

#[test]
fn save_s3_sync_config() {
    let host = host();
    let handle = open(&host, "library-1");
    let sync = handle.sync();
    change(
        handle.answers(),
        "save_sync_config",
        handle.settings().subscribe_recorded_storage(),
        || sync.save_sync_config(s3(), sync.new_storage_setup_run()),
        |storage, setup| assert_eq!(storage.location, Some(setup.location)),
    );
}

fn s3() -> BridgeSaveSyncConfig {
    BridgeSaveSyncConfig {
        bucket: "fixture-bucket".into(),
        region: "fixture-region".into(),
        endpoint: None,
        access_key: "public-id".into(),
        secret_key: "fixture-secret".into(),
        profile: None,
    }
}

#[test]
fn cancel_storage_setup() {
    let line = OwedAnswers::default();
    let sync = FakeSync::open(&line);
    let mut setup = Box::pin(sync.save_sync_config(s3(), sync.new_storage_setup_run()));
    assert!(poll(&mut setup).is_pending());
    assert_eq!(sync.cancel_storage_setup(), BridgeSetupCancellation::Undoing);
    assert!(line.hand_on_next());
    assert!(matches!(poll(&mut setup), Poll::Ready(Err(BridgeError::Cancelled))));
    assert_eq!(sync.cancel_storage_setup(), BridgeSetupCancellation::NoSetup);
}

#[test]
fn replacement_key() {
    let host = host();
    let handle = open(&host, "library-1");
    let sync = handle.sync();
    change(
        handle.answers(),
        "use_access_key",
        handle.settings().subscribe_recorded_storage(),
        || sync.use_access_key("new-id".into(), "fixture-secret".into(), BridgeCancellation::new()),
        |storage, result| {
            assert!(matches!(result, BridgeAccessKeyOutcome::Saved { .. }));
            assert_eq!(
                storage.access,
                Some(BridgeMemberAccess::S3AccessKey { access_key_id: "new-id".into() })
            );
        },
    );
}

macro_rules! sync_command {
    ($name:ident $(, $arg:expr)*) => {
        #[test]
        fn $name() {
            let host = host();
            let handle = open(&host, "library-1");
    let sync = handle.sync();
            command(handle.answers(), stringify!($name), || sync.$name($($arg),*), drop);
        }
    }
}

sync_command!(retry_now);
sync_command!(retry_outbox);
sync_command!(reconnect_sync);
sync_command!(cancel_release_transition, "release-fixture".into());

#[test]
fn invite_member() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "invite_member",
        settings.members.invites(),
        || {
            settings.members.invite_member(
                BridgeMemberRole::Member,
                BridgeInviteAccess::HeldS3AccessKey,
                BridgeInviteLifetime::SevenDays,
            )
        },
        |entries, id| {
            assert!(
                matches!(entries.as_slice(), [BridgeInviteEntry::Open { invite }] if invite.id == id)
            )
        },
    );
}

#[test]
fn cancel_invite() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let id = answer(
        handle.answers(),
        settings.members.invite_member(
            BridgeMemberRole::Member,
            BridgeInviteAccess::HeldS3AccessKey,
            BridgeInviteLifetime::SevenDays,
        ),
    )
    .unwrap();
    change(
        handle.answers(),
        "cancel_invite",
        settings.members.invite(id.clone()).unwrap(),
        || settings.members.cancel_invite(id.clone()),
        |invite, ()| assert!(invite.is_none()),
    );
}

#[test]
fn rename_profile() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "rename_profile",
        settings.members.subscribe_members_view(),
        || settings.members.rename_profile("Changed profile".into()),
        |view, ()| assert_eq!(view.own.unwrap().profile.unwrap().name, "Changed profile"),
    );
}

#[test]
fn set_avatar() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "set_avatar",
        settings.members.subscribe_members_view(),
        || settings.members.set_avatar(Some(vec![1])),
        |view, ()| assert!(view.own.unwrap().profile.unwrap().avatar_version.is_some()),
    );
}

#[test]
fn set_history_sharing() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "set_history_sharing",
        settings.members.subscribe_members_view(),
        || settings.members.set_history_sharing(BridgeHistorySharing::Off),
        |view, ()| {
            assert_eq!(
                view.own.unwrap().profile.unwrap().history_sharing,
                BridgeHistorySharing::Off
            )
        },
    );
}

#[test]
fn add_new_save_preset() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let mut preset = crate::fake_seed().saving.last_save_preset;
    preset.id = "another".into();
    preset.name = "Another preset".into();
    settings.stored.new_presets.lock().unwrap().set("0".into(), vec![Ok(preset.clone())]);
    change(
        handle.answers(),
        "add_new_save_preset",
        settings.subscribe_saving(),
        || settings.stored.add_new_save_preset("0".into()),
        |saving, id| {
            assert_eq!(id, "another");
            assert_eq!(saving.save_presets.last(), Some(&preset));
        },
    );
}

#[test]
fn remove_member() {
    let host = host();
    add_other_person(&host);
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "remove_member",
        settings.members.member("other".into()).unwrap(),
        || settings.members.remove_member("other".into()),
        |member, ()| assert!(member.is_none()),
    );
}

#[test]
fn set_member_role() {
    let host = host();
    add_other_person(&host);
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "set_member_role",
        settings.members.subscribe_members(),
        || settings.members.set_member_role("other".into(), BridgeMemberRole::Admin),
        |membership, ()| assert_eq!(membership.members[1].role, BridgeMemberRole::Admin),
    );
}

fn add_other_person(host: &FakeBridgeHost) {
    host.libraries[0].set_members(Ok(crate::fake_with_other_person()));
}

#[test]
fn remove_device() {
    let host = host();
    add_other_person(&host);
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    change(
        handle.answers(),
        "remove_device",
        settings.members.member("other".into()).unwrap(),
        || settings.members.remove_device(9),
        |member, result| {
            assert!(member.unwrap().membership.active_devices.is_empty());
            assert!(!result.offers_cut_off);
        },
    );
}

#[test]
fn confirm_device_cut_off() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    command(
        handle.answers(),
        "confirm_device_cut_off",
        || settings.members.confirm_device_cut_off(9),
        |result| assert_eq!(result, BridgeDeviceCutOff::Confirmed),
    );
}

#[test]
fn rename_save_preset() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let mut preset = crate::fake_seed().saving.last_save_preset;
    preset.name = "Changed preset".into();
    change(
        handle.answers(),
        "rename_save_preset",
        settings.stored.subscribe_save_preset(preset.id.clone()),
        || settings.stored.rename_save_preset(preset.id.clone(), preset.name.clone()),
        |read, reply| {
            assert_eq!(read, Some(preset.clone()));
            assert_eq!(reply, BridgeSavePresetWrite::Saved);
        },
    );
}

#[test]
fn change_save_preset_quality() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let mut preset = crate::fake_seed().saving.last_save_preset;
    let bit_depth = BridgeSaveBitDepth::Bits16;
    preset.codec = BridgeSaveCodec::Flac { bit_depth };
    change(
        handle.answers(),
        "change_save_preset_quality",
        settings.stored.subscribe_save_preset(preset.id.clone()),
        || {
            let quality = BridgeSaveQuality::BitDepth { bit_depth };
            settings.stored.change_save_preset_quality(preset.id.clone(), quality)
        },
        |read, ()| assert_eq!(read, Some(preset.clone())),
    );
}

#[test]
fn change_save_preset_format() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let mut preset = crate::fake_seed().saving.last_save_preset;
    preset.codec = bridge_save_format_default_codec(BridgeSaveFormat::Wav);
    settings
        .stored
        .formats
        .lock()
        .unwrap()
        .set((preset.id.clone(), BridgeSaveFormat::Wav), vec![Ok(preset.clone())]);
    change(
        handle.answers(),
        "change_save_preset_format",
        settings.stored.subscribe_save_preset(preset.id.clone()),
        || {
            settings.stored.change_save_preset_format(
                preset.id.clone(),
                BridgeSaveFormat::Wav,
                "0".into(),
            )
        },
        |read, ()| assert_eq!(read, Some(preset.clone())),
    );
}

#[test]
fn delete_save_preset() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let mut preset = crate::fake_seed().saving.last_save_preset;
    preset.id = "another".into();
    preset.name = "Another preset".into();
    settings.stored.new_presets.lock().unwrap().set("0".into(), vec![Ok(preset.clone())]);
    answer(handle.answers(), settings.stored.add_new_save_preset("0".into())).unwrap();
    let choice = settings.stored.subscribe_save_choice(preset.id.clone());
    change(
        handle.answers(),
        "delete_save_preset",
        choice.values,
        || settings.stored.delete_save_preset(preset.id.clone()),
        |choices, ()| {
            assert!(matches!(choices.as_slice(), [row] if row.chosen && row.preset.id == "flac"))
        },
    );
}

#[test]
fn set_filename_pieces() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let mut pattern = crate::fake_seed().saving.filename_pattern;
    pattern.add_values = None;
    settings
        .stored
        .filenames
        .lock()
        .unwrap()
        .set(pattern.pieces.clone(), vec![Ok(pattern.clone())]);
    change(
        handle.answers(),
        "set_filename_pieces",
        settings.subscribe_saving(),
        || settings.stored.set_filename_pieces(pattern.pieces.clone()),
        |saving, ()| assert_eq!(saving.filename_pattern, pattern),
    );
}

#[test]
fn set_folder_pieces() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let mut pattern = crate::fake_seed().saving.folder_pattern;
    pattern.add_values = None;
    settings.stored.folders.lock().unwrap().set(pattern.pieces.clone(), vec![Ok(pattern.clone())]);
    change(
        handle.answers(),
        "set_folder_pieces",
        settings.subscribe_saving(),
        || settings.stored.set_folder_pieces(pattern.pieces.clone()),
        |saving, ()| assert_eq!(saving.folder_pattern, pattern),
    );
}

fn device_storage() -> BridgeDeviceStorage {
    let first = BridgeCacheLimit { choice: BridgeCacheLimitChoice::Gb1, bytes: 1_000_000_000 };
    let second = BridgeCacheLimit { choice: BridgeCacheLimitChoice::Gb5, bytes: 5_000_000_000 };
    BridgeDeviceStorage {
        total: 30,
        parts: vec![
            BridgeStoragePart { kind: BridgeStorageKind::Cache, bytes: 20 },
            BridgeStoragePart { kind: BridgeStorageKind::BeforeReset, bytes: 10 },
        ],
        cache: 20,
        can_clear_cache: true,
        cache_limit: first,
        cache_limits: vec![first, second],
        before_reset: Some(10),
    }
}

#[test]
fn clear_cache() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    settings.personal.publish_device_storage(Ok(device_storage()));
    change(
        handle.answers(),
        "clear_cache",
        settings.personal.subscribe_device_storage(),
        || settings.personal.clear_cache(),
        |storage, ()| {
            assert_eq!(storage.total, 10);
            assert!(!storage.can_clear_cache);
        },
    );
}

#[test]
fn set_cache_limit() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    settings.personal.publish_device_storage(Ok(device_storage()));
    change(
        handle.answers(),
        "set_cache_limit",
        settings.personal.subscribe_device_storage(),
        || settings.personal.set_cache_limit(BridgeCacheLimitChoice::Gb5),
        |storage, ()| assert_eq!(storage.cache_limit.choice, BridgeCacheLimitChoice::Gb5),
    );
}

#[test]
fn delete_data_from_before_reset() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    settings.personal.publish_device_storage(Ok(device_storage()));
    change(
        handle.answers(),
        "delete_data_from_before_reset",
        settings.personal.subscribe_device_storage(),
        || settings.personal.delete_data_from_before_reset(),
        |storage, ()| {
            assert_eq!(storage.total, 20);
            assert!(storage.before_reset.is_none());
        },
    );
}

fn onedrive() -> BridgeStorageLocation {
    BridgeStorageLocation::OneDrive {
        drive_id: "drive".into(),
        folder_id: "folder".into(),
        account_label: None,
        folder_label: None,
    }
}

#[test]
fn setup_oauth_storage() {
    let host = host();
    let handle = open(&host, "library-1");
    let sync = handle.sync();
    change(
        handle.answers(),
        "setup_oauth_storage",
        handle.settings().subscribe_recorded_storage(),
        || sync.setup_oauth_storage(onedrive(), sync.new_storage_setup_run()),
        |storage, result| {
            assert_eq!(result.location, onedrive());
            assert_eq!(storage.location, Some(result.location));
        },
    );
}

#[test]
fn sign_in_again() {
    let host = host();
    let handle = open(&host, "library-1");
    let sync = handle.sync();
    answer(handle.answers(), sync.setup_oauth_storage(onedrive(), sync.new_storage_setup_run()))
        .unwrap();
    command(
        handle.answers(),
        "sign_in_again",
        || sync.sign_in_again(sync.new_storage_setup_run()),
        |setup| assert_eq!(setup.location, onedrive()),
    );
}

#[test]
fn sign_in() {
    let host = host();
    let handle = open(&host, "library-1");
    let sync = handle.sync();
    sync.replies.lock().unwrap().sign_in.set(BridgeCloudProvider::OneDrive, vec![Ok(())]);
    command(handle.answers(), "sign_in", || sync.sign_in(BridgeCloudProvider::OneDrive), |()| {});
}

fn folder() -> BridgeStorageFolder {
    BridgeStorageFolder { name: "Fixture folder".into(), location: onedrive() }
}

macro_rules! folder_command {
    ($method:ident, $slot:ident, $key:expr, $reply:expr; $($arg:expr),*) => {
        #[test]
        fn $method() {
            let host = host();
            let handle = open(&host, "library-1");
            let sync = handle.sync();
            sync.replies.lock().unwrap().$slot.set($key, vec![Ok($reply)]);
            command(handle.answers(), stringify!($method), || sync.$method($($arg),*), drop);
        }
    }
}

folder_command!(dropbox_shared_folders, dropbox_folders, (), vec![folder()];);
folder_command!(onedrive_root, onedrive_root, (), folder(););
folder_command!(onedrive_folders, onedrive_folders, onedrive(), vec![folder()]; onedrive());
folder_command!(create_dropbox_shared_folder, make_dropbox_folder, "Fixture folder".into(), folder(); "Fixture folder".into());
folder_command!(create_onedrive_folder, make_onedrive_folder, (onedrive(), "Fixture folder".into()), folder(); onedrive(), "Fixture folder".into());

#[test]
fn dismiss_undone_storage_setup() {
    let host = host();
    let handle = open(&host, "library-1");
    let sync = handle.sync();
    let read = sync.sync_sources().status;
    let mut snapshot = answer(handle.answers(), read.clone().next()).unwrap();
    snapshot.undone_setup =
        Some(BridgeUndoneStorageSetup { operation: 11, error: BridgeError::Cancelled });
    sync.set_status(snapshot);
    // The fixture still owes the failed setup before the dismissal.
    change(
        handle.answers(),
        "dismiss_undone_storage_setup",
        read,
        || sync.dismiss_undone_storage_setup(11),
        |row, ()| assert!(row.undone_setup.is_none()),
    );
}

#[test]
fn acknowledge_admin_change() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    settings.members.publish_admin_changes(
        BridgeAdminChangePlace::Library,
        BridgeAdminChanges {
            changes: vec![BridgeAdminChange {
                operation: 7,
                change: BridgeAdminChangeKind::RenameLibrary { name: "Library name".into() },
                state: BridgeAdminChangeState::Done,
            }],
            any: true,
        },
    );
    change(
        handle.answers(),
        "acknowledge_admin_change",
        settings.members.admin_changes(BridgeAdminChangePlace::Library).unwrap(),
        || settings.members.acknowledge_admin_change(7),
        |changes, ()| {
            assert!(!changes.any);
            assert!(changes.changes.is_empty());
        },
    );
}

#[test]
fn dismiss_refused_invite() {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    settings.members.publish_invites(vec![BridgeInviteEntry::Refused {
        refused: BridgeRefusedInvite {
            operation: 7,
            address: "test@example.test".into(),
            address_initials: "T".into(),
            refusal: BridgeSharingRefusal::InvalidAddress,
            reason_key: BridgeSharingRefusal::InvalidAddress.loc_key().into(),
        },
    }]);
    change(
        handle.answers(),
        "dismiss_refused_invite",
        settings.members.invites(),
        || settings.members.dismiss_refused_invite(7),
        |invites, ()| assert!(invites.is_empty()),
    );
}

fn decide_join(command: &str) {
    let host = host();
    let handle = open(&host, "library-1");
    let settings = handle.settings();
    let members = &settings.members;
    members.publish_waiting_request(
        Vec::new(),
        Some(BridgeInvite {
            id: "invite-1".into(),
            member: "joining".into(),
            label: "test@example.test".into(),
            label_initials: "T".into(),
            access: BridgeMemberAccess::ProviderAccount { email: "test@example.test".into() },
            shown: BridgeInviteShown::Granting,
            held: None,
        }),
    );
    change(
        handle.answers(),
        command,
        members.waiting_join_request(Vec::new()).unwrap(),
        || members.decide_join(command, "invite-1"),
        |invite, ()| assert!(invite.is_none()),
    );
}

#[test]
fn approve_join_request() {
    decide_join("approve_join_request");
}

#[test]
fn decline_join_request() {
    decide_join("decline_join_request");
}

#[test]
fn trigger_sync() {
    let host = host();
    let handle = open(&host, "library-1");
    let sync = handle.sync();
    sync.trigger_sync();
    assert_eq!(host.line.calls().last().unwrap().name, "trigger_sync");
    assert!(host.line.snapshot().pending_calls.is_empty());
}
