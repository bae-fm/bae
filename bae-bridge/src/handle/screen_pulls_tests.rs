//! The library's lists and values the app pulls, each from a live query.

use super::super::tests::pull_until;

/// Each answers the library as it stands at once, the creator's profile
/// among them from the library's creation.
#[test]
fn each_pull_answers_at_once_with_the_creator_s_profile() {
    let root = bae_util::test_files::TestFolder::new();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_stack_size(16 * 1024 * 1024)
        .enable_all()
        .build()
        .unwrap();
    let (library, _storage) = runtime.block_on(bae_app_base::test_libraries::storage_library(
        root.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    ));
    let started = super::super::tests::start_test_handle(runtime, library, root);
    let handle = started.handle().clone();

    let paused = handle.sync().subscribe_uploads_paused();
    pull_until(&handle, || Box::pin(paused.clone().next()), |_| true);
    let unmetered_only = handle.sync().subscribe_unmetered_only();
    assert!(!pull_until(&handle, || Box::pin(unmetered_only.clone().next()), |_| true));
    // A save returns once the pulls took what it wrote, and this write marks
    // both of them.
    let undelivered = handle.library.store().undelivered_changes();
    let ((saved, shown), _) = handle.runtime.block_on(undelivered.save_while_pulling(
        undelivered.save_while_pulling(handle.sync().set_unmetered_only(true), || {
            unmetered_only.clone().next()
        }),
        || paused.clone().next(),
    ));
    saved.unwrap();
    assert_eq!(shown.last(), Some(&true));
    // These reads end with the block: a save below would wait for each that
    // its write changes until the app pulled it again.
    let creator = {
        let counts = handle.transfers().subscribe_download_counts();
        pull_until(&handle, || Box::pin(counts.clone().next()), |_| true);
        let indicator = handle.sync().subscribe_sync_indicator();
        let quiet = pull_until(&handle, || Box::pin(indicator.clone().next()), |_| true);
        assert!(!quiet.moving && !quiet.held, "{quiet:?}");
        let uploading = handle.sync().subscribe_uploading_line();
        assert!(pull_until(&handle, || Box::pin(uploading.clone().next()), |_| true).is_none());
        let pinning = handle.sync().subscribe_pinning_line();
        assert!(pull_until(&handle, || Box::pin(pinning.clone().next()), |_| true).is_none());
        let moving = handle.sync().subscribe_moving_to_this_device_line();
        assert!(pull_until(&handle, || Box::pin(moving.clone().next()), |_| true).is_none());
        let syncing = handle.sync().subscribe_syncing();
        pull_until(&handle, || Box::pin(syncing.clone().next()), |_| true);
        let people = handle.settings().subscribe_members_view();
        let alone = pull_until(&handle, || Box::pin(people.clone().next()), |_| true);
        // The creator is this device's person, with the profile the library's
        // creation gave them, and alone.
        let creator = alone.own.clone().unwrap();
        assert_eq!(
            creator.profile.as_ref().map(|profile| profile.name.as_str()),
            Some(bae_store::test_devices::TEST_CREATOR)
        );
        assert!(alone.others.is_empty() && alone.members == 1, "{alone:?}");
        assert!(matches!(
            handle.settings().subscribe_member("not a member id".to_string()),
            Err(bae_bridge_shared::BridgeError::Diagnostic {
                category: bae_bridge_shared::BridgeErrorCategory::Config,
                ..
            })
        ));
        let invites = handle.settings().subscribe_invites();
        assert!(pull_until(&handle, || Box::pin(invites.clone().next()), |_| true).is_empty());
        let unknown = handle
            .settings()
            .subscribe_invite("2f1d6a3e-0000-4000-8000-000000000001".to_string())
            .unwrap();
        assert!(pull_until(&handle, || Box::pin(unknown.clone().next()), |_| true).is_none());
        assert!(matches!(
            handle.settings().subscribe_invite("not an invite id".to_string()),
            Err(bae_bridge_shared::BridgeError::Diagnostic {
                category: bae_bridge_shared::BridgeErrorCategory::Config,
                ..
            })
        ));
        let waiting = handle.settings().subscribe_waiting_join_request(Vec::new()).unwrap();
        assert!(pull_until(&handle, || Box::pin(waiting.clone().next()), |_| true).is_none());
        let changes = handle
            .settings()
            .subscribe_admin_changes(bae_bridge_settings::BridgeAdminChangePlace::Members)
            .unwrap();
        let none = pull_until(&handle, || Box::pin(changes.clone().next()), |_| true);
        assert!(!none.any && none.changes.is_empty(), "{none:?}");

        creator
    };
    // The library starts with stars, and its creator, an admin, changes
    // how it shows the ratings of its tracks.
    use bae_bridge_settings::{BridgeRatedItems, BridgeRatingSystem, BridgeRatingSystems};
    let systems = handle.settings().subscribe_rating_systems();
    let stars = BridgeRatingSystems {
        albums: BridgeRatingSystem::Stars,
        tracks: BridgeRatingSystem::Stars,
        can_change: true,
    };
    assert_eq!(pull_until(&handle, || Box::pin(systems.clone().next()), |_| true), stars);
    let (saved, shown) = handle.runtime.block_on(undelivered.save_while_pulling(
        handle.settings().set_rating_system(BridgeRatedItems::Tracks, BridgeRatingSystem::Heart),
        || systems.clone().next(),
    ));
    saved.unwrap();
    assert!(
        matches!(
            shown.last(),
            Some(BridgeRatingSystems {
                albums: BridgeRatingSystem::Stars,
                tracks: BridgeRatingSystem::Heart,
                ..
            })
        ),
        "{shown:?}"
    );
    // Its creator, an admin, sets the library's languages.
    let (saved, _) = handle.runtime.block_on(undelivered.save_while_pulling(
        handle.settings().set_library_languages(vec!["ru".into(), "en".into()]),
        || systems.clone().next(),
    ));
    saved.unwrap();
    let name = handle.settings().subscribe_library_name();
    pull_until(&handle, || Box::pin(name.clone().next()), |_| true);
    // A person's page shows the bio and links of the device's language, and
    // nothing for a person who keeps none; a tag that is no language fails.
    let shown_text = handle
        .people()
        .subscribe_person_shown_text(
            "00000000-0000-4000-8000-000000000098".to_string(),
            "en-US".to_string(),
        )
        .unwrap();
    let nothing = pull_until(&handle, || Box::pin(shown_text.clone().next()), |_| true);
    assert!(nothing.bio.is_none() && nothing.links.is_none(), "{nothing:?}");
    assert!(matches!(
        handle.people().subscribe_person_shown_text(
            "00000000-0000-4000-8000-000000000098".to_string(),
            "not a tag!".to_string()
        ),
        Err(bae_bridge_shared::BridgeError::Diagnostic {
            category: bae_bridge_shared::BridgeErrorCategory::Config,
            ..
        })
    ));
    // The sources are asked for people of the library only, and Discogs
    // needs a stored key to be searched.
    assert!(matches!(
        handle.runtime.block_on(handle.people().subscribe_person_source_menus(
            "00000000-0000-4000-8000-000000000098".to_string(),
            Some("en".to_string())
        )),
        Err(bae_bridge_shared::BridgeError::Diagnostic {
            category: bae_bridge_shared::BridgeErrorCategory::ChangedMeanwhile,
            ..
        })
    ));
    assert!(matches!(
        handle.runtime.block_on(handle.people().subscribe_person_source_menus(
            "00000000-0000-4000-8000-000000000098".to_string(),
            Some("not a tag!".to_string())
        )),
        Err(bae_bridge_shared::BridgeError::Diagnostic {
            category: bae_bridge_shared::BridgeErrorCategory::Config,
            ..
        })
    ));
    // A search that needs the key says so as a state, never as an error.
    let search = handle
        .runtime
        .block_on(handle.people().subscribe_catalog_artist_search(
            bae_bridge_shared::BridgeLookupCatalog::Discogs,
            "Anyone".to_string(),
        ))
        .unwrap();
    assert_eq!(
        pull_until(
            &handle,
            || Box::pin(search.clone().next()),
            |state| *state != bae_bridge_people::BridgeCatalogSearchState::Searching,
        ),
        bae_bridge_people::BridgeCatalogSearchState::NeedsKey
    );
    // The creator's own page follows them by member id.
    let page = handle.settings().subscribe_member(creator.membership.id.clone()).unwrap();
    let shown = pull_until(&handle, || Box::pin(page.clone().next()), Option::is_some).unwrap();
    assert_eq!(shown.membership.id, creator.membership.id);
    let nobody = handle
        .settings()
        .subscribe_member("00000000-0000-4000-8000-000000000099".to_string())
        .unwrap();
    assert!(pull_until(&handle, || Box::pin(nobody.clone().next()), |_| true).is_none());
    // With a profile the person can make a playlist, and holds none yet.
    let can_create = handle.playlists().subscribe_can_create_playlist();
    assert!(
        pull_until(&handle, || Box::pin(can_create.clone().next()), |can| can.can_create)
            .can_create
    );
    let playlists = handle.playlists().subscribe_playlists();
    assert!(pull_until(&handle, || Box::pin(playlists.clone().next()), |_| true).is_empty());
    let playlist_count = handle.playlists().subscribe_playlist_count(false);
    assert_eq!(pull_until(&handle, || Box::pin(playlist_count.clone().next()), |_| true), 0);
    let targets = handle.playlists().subscribe_playlist_add_targets();
    assert!(pull_until(&handle, || Box::pin(targets.clone().next()), |_| true).is_empty());
    let target_count = handle.playlists().subscribe_playlist_count(true);
    assert_eq!(pull_until(&handle, || Box::pin(target_count.clone().next()), |_| true), 0);

    handle.runtime.block_on(name.clone().cancel()).unwrap();
    assert!(matches!(
        handle.runtime.block_on(name.clone().next()),
        Err(bae_bridge_shared::BridgeError::Cancelled)
    ));
}

/// The sync status answers at once that this device has no storage set up,
/// and follows storage being set up from coven's sync status table.
#[test]
fn the_sync_status_follows_storage_being_set_up() {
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
    let setup = bae_app_base::LibraryManager::clone(library.manager());
    let setup_store = library.store().clone();
    let started = super::super::tests::start_test_handle(runtime, library, root);
    let handle = started.handle().clone();

    let status = handle.sync().subscribe_sync_status();
    let unset = handle.runtime.block_on(status.clone().next()).unwrap();
    assert_eq!(unset.shown.status, bae_bridge_shared::BridgeSyncStatusWord::NotSynced, "{unset:?}");

    handle.runtime.block_on(bae_app_base::test_libraries::connect_storage(
        &setup,
        &setup_store,
        &storage,
    ));
    pull_until(
        &handle,
        || Box::pin(status.clone().next()),
        |status: &bae_bridge_sync::BridgeSyncStatusSnapshot| {
            status.shown.status != bae_bridge_shared::BridgeSyncStatusWord::NotSynced
        },
    );
}
