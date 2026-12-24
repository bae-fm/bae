use bae_app_base::test_libraries::{own_profile, storage_library};
use bae_members::collections::{RatingTarget, Stars};
use bae_members::profiles::Sharing;
use bae_util::test_ids::test_uuid;

#[tokio::test]
async fn ratings_and_playlist_edits_preserve_identity_order_and_audience() {
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let store = library.store().clone();
    let profiles = bae_members::Profiles::new(store.clone(), coven::FileBudget::for_test());
    let person = own_profile(library.profiles()).await;
    let release = test_uuid("collection-release");
    let first = test_uuid("collection-first");
    let second = test_uuid("collection-second");
    let album = test_uuid("collection-album");
    bae_records::test_fixtures::album_with_tracks(
        library.records(),
        (&album, "Collection"),
        &release,
        &[(&first, "First"), (&second, "Second")],
    )
    .await;
    let target = RatingTarget::Track(first.clone());
    profiles.set_rating(target.clone(), Some(Stars::Three)).await.unwrap();
    profiles.set_rating(target.clone(), Some(Stars::Five)).await.unwrap();
    let ratings = profiles.ratings().await.unwrap();
    assert_eq!(ratings.len(), 1);
    assert_eq!(ratings[0].member, person.id);
    assert_eq!(ratings[0].stars, Stars::Five);
    profiles.set_rating(target, None).await.unwrap();
    assert!(profiles.ratings().await.unwrap().is_empty());
    profiles.set_rating(RatingTarget::Album(album.clone()), Some(Stars::Two)).await.unwrap();

    let id = coven::IdSource::new_id(&coven::UuidIds);
    let playlist = profiles
        .create_playlist(id, "Evening", Sharing::Private, Vec::new(), Vec::new().into())
        .await
        .unwrap();
    assert_eq!(playlist.audience, coven::Audience::Circle(person.private_circle));
    let a = coven::IdSource::new_id(&coven::UuidIds);
    let b = coven::IdSource::new_id(&coven::UuidIds);
    let c = coven::IdSource::new_id(&coven::UuidIds);
    profiles.append_playlist_entry(id, a, first.clone()).await.unwrap();
    profiles.append_playlist_entry(id, b, second).await.unwrap();
    profiles.append_playlist_entry(id, c, first.clone()).await.unwrap();
    let order = |entries: Vec<bae_members::collections::PlaylistEntry>| {
        entries.iter().map(|entry| entry.position_id).collect::<Vec<_>>()
    };
    assert_eq!(order(profiles.playlist_entries(id).await.unwrap()), vec![a, b, c]);
    // move_playlist_entry puts the entry just before or just after the entry
    // it names, or one place up or down, and keeps it in the playlist at
    // either end. It refuses a move that names an entry the playlist lacks,
    // and the order stays as it was.
    use bae_members::collections::{BesideEntry, EntryPlace};
    profiles.move_playlist_entry(id, b, EntryPlace::Beside(BesideEntry::Before(a))).await.unwrap();
    assert_eq!(order(profiles.playlist_entries(id).await.unwrap()), vec![b, a, c]);
    profiles.move_playlist_entry(id, b, EntryPlace::Beside(BesideEntry::After(c))).await.unwrap();
    assert_eq!(order(profiles.playlist_entries(id).await.unwrap()), vec![a, c, b]);
    profiles.move_playlist_entry(id, b, EntryPlace::Down).await.unwrap();
    assert_eq!(order(profiles.playlist_entries(id).await.unwrap()), vec![a, c, b]);
    let nil = uuid::Uuid::nil();
    assert!(profiles.move_playlist_entry(id, nil, EntryPlace::Up).await.is_err());
    assert!(profiles
        .move_playlist_entry(id, a, EntryPlace::Beside(BesideEntry::After(nil)))
        .await
        .is_err());
    assert!(profiles
        .move_playlist_entry(id, nil, EntryPlace::Beside(BesideEntry::Before(a)))
        .await
        .is_err());
    assert_eq!(order(profiles.playlist_entries(id).await.unwrap()), vec![a, c, b]);
    profiles.move_playlist_entry(id, c, EntryPlace::Up).await.unwrap();
    assert_eq!(order(profiles.playlist_entries(id).await.unwrap()), vec![c, a, b]);
    profiles.move_playlist_entry(id, c, EntryPlace::Up).await.unwrap();
    assert_eq!(order(profiles.playlist_entries(id).await.unwrap()), vec![c, a, b]);
    profiles.move_playlist_entry(id, a, EntryPlace::Down).await.unwrap();
    let entries = profiles.playlist_entries(id).await.unwrap();
    assert_eq!(entries.iter().map(|entry| entry.position_id).collect::<Vec<_>>(), vec![c, b, a]);
    assert_eq!(entries[0].track_id, first);
    profiles.edit_playlist(id, "Gathering", Sharing::Household).await.unwrap();
    let playlists = profiles.playlists_for_test().await.unwrap();
    assert_eq!(playlists[0].audience, coven::Audience::Store);
    assert_eq!(playlists[0].name, "Gathering");
    // edit_playlist refuses a blank name and changes neither the name nor who
    // sees the playlist.
    assert!(profiles.edit_playlist(id, "  ", Sharing::Private).await.is_err());
    let playlists = profiles.playlists_for_test().await.unwrap();
    assert_eq!(playlists[0].audience, coven::Audience::Store);
    assert_eq!(playlists[0].name, "Gathering");
    assert_eq!(profiles.playlist_entries(id).await.unwrap(), entries);
    profiles.remove_playlist_entry(id, b).await.unwrap();
    assert_eq!(profiles.playlist_entries(id).await.unwrap().len(), 2);
    profiles.delete_playlist(id).await.unwrap();
    assert!(profiles.playlists_for_test().await.unwrap().is_empty());
    assert!(profiles.playlist_entries(id).await.unwrap().is_empty());
    library.manager().close().await.unwrap();
}

#[tokio::test]
async fn a_playlist_is_made_holding_its_tracks_or_not_at_all() {
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let profiles =
        bae_members::Profiles::new(library.store().clone(), coven::FileBudget::for_test());
    let release = test_uuid("made-release");
    let first = test_uuid("made-first");
    let second = test_uuid("made-second");
    bae_records::test_fixtures::album_with_tracks(
        library.records(),
        (&test_uuid("made-album"), "Made"),
        &release,
        &[(&first, "First"), (&second, "Second")],
    )
    .await;

    let id = library
        .create_playlist(
            "Evening",
            Sharing::Private,
            vec![second.clone(), first.clone(), second.clone()],
        )
        .await
        .unwrap();
    let tracks: Vec<String> =
        profiles.playlist_entries(id).await.unwrap().into_iter().map(|e| e.track_id).collect();
    assert_eq!(tracks, vec![second.clone(), first.clone(), second.clone()]);

    let unknown = test_uuid("made-unknown");
    let refused = library.create_playlist("Morning", Sharing::Private, vec![first, unknown]).await;
    assert!(refused.is_err());
    let names: Vec<String> =
        profiles.playlists_for_test().await.unwrap().into_iter().map(|p| p.name).collect();
    assert_eq!(names, vec!["Evening".to_string()]);
    library.manager().close().await.unwrap();
}

/// Appending several tracks puts them after the playlist's last entry in the
/// order given, and appends none of them when one is not in the library.
#[tokio::test]
async fn several_tracks_are_added_to_a_playlist_together_or_not_at_all() {
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let profiles =
        bae_members::Profiles::new(library.store().clone(), coven::FileBudget::for_test());
    let first = test_uuid("several-first");
    let second = test_uuid("several-second");
    bae_records::test_fixtures::album_with_tracks(
        library.records(),
        (&test_uuid("several-album"), "Several"),
        &test_uuid("several-release"),
        &[(&first, "First"), (&second, "Second")],
    )
    .await;
    let id =
        library.create_playlist("Evening", Sharing::Private, vec![first.clone()]).await.unwrap();
    let tracks = || async {
        profiles
            .playlist_entries(id)
            .await
            .unwrap()
            .into_iter()
            .map(|entry| entry.track_id)
            .collect::<Vec<_>>()
    };

    library.append_playlist_entries(id, vec![second.clone(), first.clone()]).await.unwrap();
    assert_eq!(tracks().await, vec![first.clone(), second.clone(), first.clone()]);

    let refused =
        library.append_playlist_entries(id, vec![second, test_uuid("several-unknown")]).await;
    assert!(refused.is_err());
    assert_eq!(tracks().await.len(), 3);
    library.manager().close().await.unwrap();
}

/// Picked tracks make a playlist, and go onto one, in the order their
/// release lists them, whatever order the picks came in; a pick the library
/// lacks makes a new playlist hold the rest and adds none of them to an
/// existing one.
#[tokio::test]
async fn picked_tracks_go_into_a_playlist_in_their_release_s_order() {
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let profiles =
        bae_members::Profiles::new(library.store().clone(), coven::FileBudget::for_test());
    let first = test_uuid("picked-first");
    let second = test_uuid("picked-second");
    bae_records::test_fixtures::album_with_tracks(
        library.records(),
        (&test_uuid("picked-album"), "Picked"),
        &test_uuid("picked-release"),
        &[(&first, "First"), (&second, "Second")],
    )
    .await;
    let picked = |ids: &[&String]| {
        bae_records::TrackList::Picked(ids.iter().map(|id| id.to_string()).collect())
    };
    let tracks = |id| {
        let profiles = profiles.clone();
        async move {
            profiles
                .playlist_entries(id)
                .await
                .unwrap()
                .into_iter()
                .map(|entry| entry.track_id)
                .collect::<Vec<_>>()
        }
    };

    let id = library
        .create_playlist("Evening", Sharing::Private, picked(&[&second, &first]))
        .await
        .unwrap();
    library.append_playlist_entries(id, picked(&[&second, &first])).await.unwrap();
    assert_eq!(
        tracks(id).await,
        vec![first.clone(), second.clone(), first.clone(), second.clone()]
    );

    let unknown = test_uuid("picked-unknown");
    let refused = library.append_playlist_entries(id, picked(&[&second, &unknown, &first])).await;
    assert!(refused.is_err());
    assert_eq!(tracks(id).await.len(), 4);
    let morning = library
        .create_playlist("Morning", Sharing::Private, picked(&[&second, &unknown, &first]))
        .await
        .unwrap();
    assert_eq!(tracks(morning).await, vec![first.clone(), second.clone()]);
    library.manager().close().await.unwrap();
}

/// Inserting picked tracks puts them just before or just after the entry the
/// place names, in their release's order; a place beside an entry the
/// playlist lacks, or a pick the library lacks, adds none of them.
#[tokio::test]
async fn picked_tracks_go_into_a_playlist_at_the_place_they_are_dropped() {
    use bae_members::collections::{BesideEntry, InsertPlace};
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let profiles =
        bae_members::Profiles::new(library.store().clone(), coven::FileBudget::for_test());
    let first = test_uuid("inserted-first");
    let second = test_uuid("inserted-second");
    let third = test_uuid("inserted-third");
    bae_records::test_fixtures::album_with_tracks(
        library.records(),
        (&test_uuid("inserted-album"), "Inserted"),
        &test_uuid("inserted-release"),
        &[(&first, "First"), (&second, "Second"), (&third, "Third")],
    )
    .await;
    let picked = |ids: &[&String]| {
        bae_records::TrackList::Picked(ids.iter().map(|id| id.to_string()).collect())
    };
    let id = library
        .create_playlist("Evening", Sharing::Private, vec![third.clone(), third.clone()])
        .await
        .unwrap();
    let entries = || async { profiles.playlist_entries(id).await.unwrap() };
    let tracks =
        || async { entries().await.into_iter().map(|entry| entry.track_id).collect::<Vec<_>>() };
    let made = entries().await;
    let (top, bottom) = (made[0].position_id, made[1].position_id);

    library
        .insert_playlist_entries(
            id,
            picked(&[&second, &first]),
            InsertPlace::Beside(BesideEntry::After(top)),
        )
        .await
        .unwrap();
    assert_eq!(tracks().await, vec![third.clone(), first.clone(), second.clone(), third.clone()]);
    library
        .insert_playlist_entries(
            id,
            picked(&[&first]),
            InsertPlace::Beside(BesideEntry::Before(top)),
        )
        .await
        .unwrap();
    library
        .insert_playlist_entries(
            id,
            picked(&[&second]),
            InsertPlace::Beside(BesideEntry::After(bottom)),
        )
        .await
        .unwrap();
    assert_eq!(
        tracks().await,
        vec![
            first.clone(),
            third.clone(),
            first.clone(),
            second.clone(),
            third.clone(),
            second.clone()
        ]
    );

    let unknown = test_uuid("inserted-unknown");
    let missing_place = library
        .insert_playlist_entries(
            id,
            picked(&[&first]),
            InsertPlace::Beside(BesideEntry::Before(uuid::Uuid::nil())),
        )
        .await;
    let missing_place = missing_place.unwrap_err();
    assert!(matches!(missing_place, bae_members::collections::CollectionError::PlaylistEntryGone));
    assert_eq!(missing_place.category(), bae_diagnostics::UiErrorCategory::PlaylistEntryGone);
    let missing_track = library
        .insert_playlist_entries(
            id,
            picked(&[&first, &unknown]),
            InsertPlace::Beside(BesideEntry::After(top)),
        )
        .await;
    assert!(missing_track.is_err());
    assert_eq!(tracks().await.len(), 6);
    library
        .insert_playlist_entries(
            id,
            picked(&[&third]),
            InsertPlace::Beside(BesideEntry::Before(bottom)),
        )
        .await
        .unwrap();
    let after = entries().await;
    assert_eq!(after[5].position_id, bottom);
    assert_eq!(after[4].track_id, third);
    profiles.delete_playlist(id).await.unwrap();
    let gone = profiles
        .move_playlist_entry(id, top, bae_members::collections::EntryPlace::Down)
        .await
        .unwrap_err();
    assert!(matches!(gone, bae_members::collections::CollectionError::PlaylistGone));
    assert_eq!(gone.category(), bae_diagnostics::UiErrorCategory::PlaylistGone);
    library.manager().close().await.unwrap();
}

/// A playlist with no entries takes inserted picks at its start, the one
/// place it has, in their release's order; once it holds entries, the start
/// is before its first.
#[tokio::test]
async fn picked_tracks_go_into_an_empty_playlist_from_its_start() {
    use bae_members::collections::InsertPlace;
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let profiles =
        bae_members::Profiles::new(library.store().clone(), coven::FileBudget::for_test());
    let first = test_uuid("started-first");
    let second = test_uuid("started-second");
    bae_records::test_fixtures::album_with_tracks(
        library.records(),
        (&test_uuid("started-album"), "Started"),
        &test_uuid("started-release"),
        &[(&first, "First"), (&second, "Second")],
    )
    .await;
    let picked = |ids: &[&String]| {
        bae_records::TrackList::Picked(ids.iter().map(|id| id.to_string()).collect())
    };
    let id =
        library.create_playlist("Evening", Sharing::Private, Vec::<String>::new()).await.unwrap();
    let tracks = || async {
        profiles
            .playlist_entries(id)
            .await
            .unwrap()
            .into_iter()
            .map(|entry| entry.track_id)
            .collect::<Vec<_>>()
    };

    assert!(tracks().await.is_empty());
    library
        .insert_playlist_entries(id, picked(&[&second, &first]), InsertPlace::Start)
        .await
        .unwrap();
    assert_eq!(tracks().await, vec![first.clone(), second.clone()]);
    library.insert_playlist_entries(id, picked(&[&second]), InsertPlace::Start).await.unwrap();
    assert_eq!(tracks().await, vec![second.clone(), first.clone(), second.clone()]);
    library.manager().close().await.unwrap();
}
