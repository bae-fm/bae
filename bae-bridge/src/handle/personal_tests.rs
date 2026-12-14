use bae_bridge_playlists::BridgeSharing;
use bae_bridge_settings::{BridgeAddDeviceStatus, BridgeHistorySharing, BridgeRatingTarget};
use bae_bridge_shared::{BridgeCloudProvider, BridgePlayOutcome, BridgeStars};

#[test]
fn profiles_ratings_playlists_and_history_use_the_same_store() {
    let root = bae_util::test_files::TestFolder::new();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_stack_size(16 * 1024 * 1024)
        .enable_all()
        .build()
        .unwrap();
    let (library, storage) = runtime.block_on(bae_app_base::test_libraries::storage_library(
        root.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    ));
    runtime.block_on(bae_app_base::test_libraries::connect_storage(
        library.manager(),
        library.store(),
        &storage,
    ));
    let made = runtime.block_on(bae_app_base::test_libraries::own_profile(library.profiles()));
    let store = library.store().clone();
    let records = library.records().clone();
    let profiles = bae_members::Profiles::new(store.clone(), coven::FileBudget::for_test());
    let started = super::tests::start_test_handle(runtime, library, root);
    let app = started.handle().clone();
    app.runtime.block_on(async {
        let share = app.settings().generate_restore_code().await.unwrap();
        // The QR's code and the code to type are the same, and neither holds
        // the S3 key.
        assert_eq!(crate::code_as_entered(share.code.clone()), share.qr_text);
        let crate::BridgeCodeInfo::Restore { metadata } =
            crate::decode_code_info(share.code).unwrap()
        else {
            panic!("a restore code must not become a named invitation");
        };
        assert!(!metadata.carries_s3_key);
        assert_eq!(
            metadata.library_id,
            app.settings().subscribe_config().next().await.unwrap().library_id
        );
        assert_eq!(metadata.provider, BridgeCloudProvider::S3);
        assert_eq!(
            Some(metadata.location),
            app.settings().subscribe_recorded_storage().next().await.unwrap().location,
            "a typed code shows where its library is stored before connecting"
        );

        // Add device starts a pairing: its typed code holds no key, its QR
        // code holds this device's, and its status waits for a request.
        let added = app.settings().add_device().await.unwrap();
        let crate::BridgeCodeInfo::Pairing { metadata: typed } =
            crate::decode_code_info(added.code.clone()).unwrap()
        else {
            panic!("the code Add device shows is a pairing code");
        };
        assert!(!typed.carries_s3_key);
        let crate::BridgeCodeInfo::Pairing { metadata: scanned } =
            crate::decode_code_info(added.qr_text.clone()).unwrap()
        else {
            panic!("the QR code Add device shows is a pairing code");
        };
        assert!(scanned.carries_s3_key);
        let status = app.settings().follow_add_device(added.id.clone()).unwrap();
        assert!(matches!(
            status.clone().next().await.unwrap(),
            BridgeAddDeviceStatus::Waiting { request: None }
        ));
        // Ending the pairing forgets it, which the status says.
        app.settings().end_add_device(added.id).await.unwrap();
        assert!(matches!(status.next().await.unwrap(), BridgeAddDeviceStatus::Forgotten));

        app.settings().set_history_sharing(BridgeHistorySharing::Household).await.unwrap();
        assert_eq!(
            profiles.profile(made.id).await.unwrap().unwrap().history_sharing,
            bae_members::profiles::HistorySharing::Household
        );
        let album = bae_records::DbAlbum::new_test("Album", &coven::UuidIds);
        records.insert_album(&album).await.unwrap();
        app.settings()
            .set_rating(BridgeRatingTarget::Album { id: album.id.clone() }, Some(BridgeStars::Four))
            .await
            .unwrap();
        let ratings = profiles.ratings().await.unwrap();
        assert_eq!(ratings.len(), 1);
        assert_eq!(ratings[0].stars, bae_members::collections::Stars::Four);
        assert_eq!(ratings[0].member, made.id);
        app.settings()
            .set_rating(BridgeRatingTarget::Album { id: album.id.clone() }, None)
            .await
            .unwrap();
        assert!(profiles.ratings().await.unwrap().is_empty());
        let playlist_id = app
            .playlists()
            .create_playlist("Evening".into(), BridgeSharing::Private, Vec::new())
            .await
            .unwrap();
        let stored = profiles.playlists_for_test().await.unwrap();
        assert_eq!(stored[0].id.to_string(), playlist_id);
        assert_eq!(stored[0].audience, coven::Audience::Circle(made.private_circle));
        assert_eq!(
            app.playlists().play_playlist(playlist_id.clone(), None, false).await.unwrap(),
            BridgePlayOutcome::NothingToPlay
        );
        assert_eq!(
            app.playlists().play_playlist(playlist_id.clone(), None, true).await.unwrap(),
            BridgePlayOutcome::NothingToPlay
        );
        let track = bae_util::test_ids::test_uuid("playlist-track");
        bae_records::test_fixtures::album_with_tracks(
            &records,
            (&bae_util::test_ids::test_uuid("playlist-album"), "Held"),
            &bae_util::test_ids::test_uuid("playlist-release"),
            &[(&track, "Held track")],
        )
        .await;
        let held = app
            .playlists()
            .create_playlist("Held".into(), BridgeSharing::Household, vec![track.clone()])
            .await
            .unwrap();
        assert_eq!(
            app.playlists()
                .play_playlist(
                    held.clone(),
                    Some(bae_util::test_ids::test_uuid("gone-position")),
                    false
                )
                .await
                .unwrap(),
            BridgePlayOutcome::StartMissing
        );
        assert_eq!(
            app.playlists()
                .play_playlist(
                    held.clone(),
                    Some(bae_util::test_ids::test_uuid("gone-position")),
                    true
                )
                .await
                .unwrap(),
            BridgePlayOutcome::StartMissing
        );
        app.playlists().delete_playlist(held).await.unwrap();
        app.playlists()
            .edit_playlist(playlist_id.clone(), "Gathering".into(), BridgeSharing::Household)
            .await
            .unwrap();
        let playlists = profiles.playlists_for_test().await.unwrap();
        assert_eq!(playlists[0].name, "Gathering");
        assert_eq!(playlists[0].audience, coven::Audience::Store);
        app.playlists().delete_playlist(playlist_id).await.unwrap();
        assert!(profiles.playlists_for_test().await.unwrap().is_empty());
        let membership = app.settings().subscribe_members();
        let members = membership.clone().next().await.unwrap();
        membership.cancel().await.unwrap();
        assert!(members.self_is_admin);
        let device = &members.members[0].active_devices[0];
        assert!(device.is_self);
        assert!(!device.can_remove);
        assert!(members.members[0].former_devices.is_empty());
        let member = &members.members[0];
        assert_eq!((member.active_device_count, member.former_device_count), (1, 0));
        let view = app.settings().subscribe_members_view();
        let read = view.clone().next().await.unwrap();
        assert_eq!(read.own.unwrap().membership.id, made.id.0.to_string());
        assert!(read.others.is_empty());
        assert_eq!((read.members, read.devices), (1, 1));
        view.cancel().await.unwrap();
    });
    app.close_library(None).unwrap();
}

#[test]
fn replacing_the_members_keys_changes_the_restore_code() {
    let root = bae_util::test_files::TestFolder::new();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_stack_size(16 * 1024 * 1024)
        .enable_all()
        .build()
        .unwrap();
    let (library, storage) = runtime.block_on(bae_app_base::test_libraries::storage_library(
        root.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    ));
    runtime.block_on(bae_app_base::test_libraries::connect_storage(
        library.manager(),
        library.store(),
        &storage,
    ));
    let started = super::tests::start_test_handle(runtime, library, root);
    let app = started.handle().clone();
    app.runtime.block_on(async {
        let before = app.settings().generate_restore_code().await.unwrap().qr_text;
        let replaced = super::replace_member_keys(app.clone()).await.unwrap();
        assert_ne!(replaced, before);
        assert_eq!(app.settings().generate_restore_code().await.unwrap().qr_text, replaced);
    });
    app.close_library(None).unwrap();
}
