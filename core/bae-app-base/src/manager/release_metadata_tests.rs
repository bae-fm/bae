//! A user's metadata edit of a release: what it keeps, the artists it links,
//! and the rows it writes.

use super::*;
use crate::manager::tests::*;

#[tokio::test]
async fn release_metadata_edit_preserves_records_and_audio() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let album = create_test_album();
    let release = create_test_release(&album.id);
    let track = bae_records::DbTrack::new_test(&release.id, TRACK_1, "Track Title", 1);
    manager.records.insert_album(&album).await.unwrap();
    insert_release(manager, &release).await;
    manager.records.insert_track(&track).await.unwrap();
    add_track_audio_sources(
        manager,
        &track,
        &[("track.flac", bae_records::source_audio::SourceAudioLayout::File)],
    )
    .await;
    let identity = bae_catalogs::records::ReleaseRecord::stored(
        &bae_catalogs::records::MetadataRef::new(
            bae_catalogs::catalog::Catalog::MusicBrainz,
            "source-release",
        )
        .unwrap(),
        Some("source-group".to_string()),
    );
    manager
        .records
        .insert_release_records(&release.id, std::slice::from_ref(&identity))
        .await
        .unwrap();
    let tables = bae_import::tables::ImportTables::new(manager.store.clone());
    let bae_import::tables::ReleaseEditContext {
        detail: stored_before, tracks: audio_before, ..
    } = tables
        .find_release_edit_context(&release.id)
        .await
        .unwrap()
        .expect("the release detail is stored");

    editor
        .change_release_pressing_fact(
            &release.id,
            bae_import::PressingFactEdit::Area(Some(bae_types::pressing::area("US"))),
        )
        .await
        .unwrap();
    editor
        .apply_release_metadata_user_edit(
            &release.id,
            &bae_import::ReleaseMetadataEdit {
                album_title: "Edited Album".to_string(),
                album_person_assignments: vec![bae_import::Credited::plain(
                    bae_import::PersonAssignment::named("Edited Album Artist"),
                )],
                album_year: Some(1984),
                pressing: bae_types::pressing::TypedPressing {
                    year: Some(1991),
                    labels: vec![bae_types::pressing::ReleaseLabel::of(
                        Some("Edited Label"),
                        Some("CAT-1"),
                    )],
                    barcodes: vec!["123456789".to_string()],
                },
                tracks: vec![bae_import::TrackUserEdit {
                    title: "Edited Track".to_string(),
                    person_assignments: bae_import::TrackPersonAssignments::Explicit(vec![
                        bae_import::Credited::plain(bae_import::PersonAssignment::named(
                            "Edited Track Artist",
                        )),
                    ]),
                    file: None,
                }],
            },
        )
        .await
        .unwrap();

    let bae_import::tables::ReleaseEditContext {
        detail: stored_after,
        track_groups: groups_after,
        tracks: audio_after,
        ..
    } = tables
        .find_release_edit_context(&release.id)
        .await
        .unwrap()
        .expect("the edited release remains stored");
    let segments = |tracks: &[bae_records::DbReleaseEditTrack]| {
        tracks
            .iter()
            .map(|track| {
                (track.audio_format_count, track.main_segment_count, track.main_segment.clone())
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(segments(&audio_after), segments(&audio_before));
    assert_eq!(stored_after.files, stored_before.files);
    assert_eq!(manager.records.get_release_records(&release.id).await.unwrap(), vec![identity]);
    assert_eq!(stored_after.release.id, release.id);
    assert_eq!(stored_after.release.album_id, album.id);
    assert_eq!(stored_after.release.pressing.typed.year, Some(1991));
    assert_eq!(stored_after.release.pressing.typed.barcodes, ["123456789"]);
    assert_eq!(
        stored_after.release.pressing.facts,
        bae_types::pressing::PressingFacts {
            area: Some(bae_types::pressing::area("US")),
            ..stored_before.release.pressing.facts
        },
        "the edit of typed values keeps what the pressing is"
    );
    assert_eq!(groups_after[0].tracks[0].title, "Edited Track");
    // The track's place is not in the edit: it stays where the import put it.
    assert_eq!(
        groups_after[0].tracks[0].position,
        bae_types::mediums::TrackPosition::Flat { number: track.track_number.get() }
    );
    assert_eq!(
        manager
            .records
            .get_shown_people_for_track(&track.id)
            .await
            .unwrap()
            .into_iter()
            .map(|artist| artist.artist.name)
            .collect::<Vec<_>>(),
        vec!["Edited Track Artist"]
    );
}

/// Saving an edit whose album artists are named, not picked, makes a new
/// artist for each name even when the library holds one of that name; saving
/// the artists the first save made, picked, links them again.
#[tokio::test]
async fn a_named_album_artist_is_new_and_the_same_artist_picked_is_linked() {
    let (manager, _temp_dir, album, release) = manager_with_release().await;
    let edit = |assignments| bae_import::ReleaseMetadataEdit {
        album_title: "Album Title".to_string(),
        album_person_assignments: assignments,
        album_year: None,
        pressing: Default::default(),
        tracks: Vec::new(),
    };
    let named = |name: &str| bae_import::Credited::plain(bae_import::PersonAssignment::named(name));
    manager
        .library
        .release_editor()
        .apply_release_metadata_user_edit(
            &release.id,
            &edit(vec![named("Album Artist One"), named("Album Artist Two")]),
        )
        .await
        .unwrap();
    let artists = manager.library.manager().get_people_for_album(&album.id).await.unwrap();

    let picked = artists
        .iter()
        .map(|credit| {
            bae_import::Credited::plain(bae_import::PersonAssignment::picked(
                bae_records::ExistingPerson::from(credit.artist.clone()),
            ))
        })
        .collect();
    manager
        .library
        .release_editor()
        .apply_release_metadata_user_edit(&release.id, &edit(picked))
        .await
        .unwrap();

    assert_eq!(manager.library.manager().get_people_for_album(&album.id).await.unwrap(), artists);
    assert_eq!(
        artists.into_iter().map(|artist| artist.artist.name).collect::<Vec<_>>(),
        vec!["Album Artist One", "Album Artist Two"]
    );
}

/// A credit list naming one artist twice keeps both credits: each place in
/// the list is its own row.
#[tokio::test]
async fn an_album_credit_list_naming_one_artist_twice_keeps_both_credits() {
    let (manager, _temp_dir, album, release) = manager_with_release().await;
    let edit = bae_import::ReleaseMetadataEdit {
        album_title: "Album Title".to_string(),
        album_person_assignments: vec![
            bae_import::Credited::plain(bae_import::PersonAssignment::named("Album Artist One")),
            bae_import::Credited::plain(bae_import::PersonAssignment::named("Album Artist Two")),
            bae_import::Credited::plain(bae_import::PersonAssignment::named("Album Artist One")),
        ],
        album_year: None,
        pressing: Default::default(),
        tracks: Vec::new(),
    };

    manager
        .library
        .release_editor()
        .apply_release_metadata_user_edit(&release.id, &edit)
        .await
        .unwrap();

    let artists = manager.library.manager().get_people_for_album(&album.id).await.unwrap();
    assert_eq!(
        artists.iter().map(|artist| artist.artist.name.as_str()).collect::<Vec<_>>(),
        vec!["Album Artist One", "Album Artist Two", "Album Artist One"]
    );
    assert_eq!(artists[0].artist.id, artists[2].artist.id, "one library artist, credited twice");
}

/// An edit of a two-track release crediting two album artists and, per track,
/// the artists `track_people` names, in order.
fn credited_release_edit(track_people: [&[&str]; 2]) -> bae_import::ReleaseMetadataEdit {
    bae_import::ReleaseMetadataEdit {
        album_title: "Album Title".to_string(),
        album_person_assignments: vec![
            bae_import::Credited::plain(bae_import::PersonAssignment::named("Album Artist One")),
            bae_import::Credited::plain(bae_import::PersonAssignment::named("Album Artist Two")),
        ],
        album_year: Some(2024),
        pressing: Default::default(),
        tracks: track_people
            .iter()
            .enumerate()
            .map(|(index, artists)| bae_import::TrackUserEdit {
                title: format!("Track {}", index + 1),
                person_assignments: bae_import::TrackPersonAssignments::Explicit(
                    artists
                        .iter()
                        .map(|name| {
                            bae_import::Credited::plain(bae_import::PersonAssignment::named(*name))
                        })
                        .collect(),
                ),
                file: None,
            })
            .collect(),
    }
}

/// The artists each track of `release_id` shows, in order of the tracks.
async fn shown_track_people(manager: &LibraryManager, release_id: &str) -> Vec<Vec<String>> {
    let mut shown = Vec::new();
    for track in manager.records.get_tracks_for_release(release_id).await.unwrap() {
        shown.push(
            manager
                .records
                .get_shown_people_for_track(&track.id)
                .await
                .unwrap()
                .into_iter()
                .map(|artist| artist.artist.name)
                .collect(),
        );
    }
    shown
}

/// Saving a release's metadata again without changing it leaves each track's
/// credits as they were: a save replaces the lists it holds, and the lists it
/// writes are the ones the edit names.
#[tokio::test]
async fn saving_unchanged_metadata_keeps_the_credits() {
    let (manager, _temp_dir, _album, release) = manager_with_release().await;
    insert_n_tracks(&manager.library.manager().records, &release.id, 2).await;
    let edit = credited_release_edit([
        &["Track Artist One", "Track Artist Two"],
        &["Track Artist One", "Track Artist Three"],
    ]);
    manager
        .library
        .release_editor()
        .apply_release_metadata_user_edit(&release.id, &edit)
        .await
        .unwrap();
    let credits = shown_track_people(manager.library.manager(), &release.id).await;
    assert_eq!(
        credits,
        [["Track Artist One", "Track Artist Two"], ["Track Artist One", "Track Artist Three"]]
    );

    manager
        .library
        .release_editor()
        .apply_release_metadata_user_edit(&release.id, &edit)
        .await
        .unwrap();

    assert_eq!(shown_track_people(manager.library.manager(), &release.id).await, credits);
}

/// Changing one track's credit saves the credits the edit names: the track
/// shows the new artist, and the credits the edit leaves alone read as they did.
#[tokio::test]
async fn changing_one_track_credit_saves_the_credits_the_edit_names() {
    let (manager, _temp_dir, _album, release) = manager_with_release().await;
    insert_n_tracks(&manager.library.manager().records, &release.id, 2).await;
    manager
        .library
        .release_editor()
        .apply_release_metadata_user_edit(
            &release.id,
            &credited_release_edit([
                &["Track Artist One", "Track Artist Two"],
                &["Track Artist One", "Track Artist Three"],
            ]),
        )
        .await
        .unwrap();

    manager
        .library
        .release_editor()
        .apply_release_metadata_user_edit(
            &release.id,
            &credited_release_edit([
                &["Track Artist One", "Track Artist Four"],
                &["Track Artist One", "Track Artist Three"],
            ]),
        )
        .await
        .unwrap();

    assert_eq!(
        shown_track_people(manager.library.manager(), &release.id).await,
        [["Track Artist One", "Track Artist Four"], ["Track Artist One", "Track Artist Three"]]
    );
}

/// An edit crediting the album to a new person, "Catalog Artist", who links
/// the Discogs artist 4242.
fn edit_crediting_a_catalog_person() -> bae_import::ReleaseMetadataEdit {
    let credit = bae_catalogs::credits::ArtistCredit {
        discogs_artist_id: Some("4242".to_string()),
        ..bae_catalogs::credits::ArtistCredit::named("Catalog Artist")
    };
    bae_import::ReleaseMetadataEdit {
        album_title: "Album Title".to_string(),
        album_person_assignments: vec![bae_import::Credited::plain(
            bae_import::PersonAssignment::Credit { credit },
        )],
        album_year: None,
        pressing: Default::default(),
        tracks: Vec::new(),
    }
}

/// A library that asks Discogs with a key, in English.
async fn store_discogs_key_and_english(manager: &TestManager) {
    manager
        .library
        .catalogs()
        .store_discogs_key("test-discogs-token", bae_preferences::DiscogsValidation::Valid)
        .await
        .unwrap();
    manager.library.profiles().set_library_languages(vec!["en".to_string()]).await.unwrap();
}

/// A metadata edit that credits a new person whose Discogs artist can't be
/// asked about fails with an error naming the person, and writes nothing.
#[tokio::test]
async fn an_edit_crediting_a_new_person_whose_source_is_unreachable_fails_naming_them() {
    let (manager, _temp_dir, album, release) = manager_with_release().await;
    store_discogs_key_and_english(&manager).await;
    manager.fakes.seed_discogs_artist_refused("4242");
    let before = manager.library.manager().get_people_for_album(&album.id).await.unwrap();

    let error = manager
        .library
        .release_editor()
        .apply_release_metadata_user_edit(&release.id, &edit_crediting_a_catalog_person())
        .await
        .expect_err("an unreachable source fails the edit");

    assert_eq!(
        error.category(),
        bae_diagnostics::UiErrorCategory::PersonLookupFailed {
            person: "Catalog Artist".to_string()
        }
    );
    assert_eq!(
        manager.library.manager().get_people_for_album(&album.id).await.unwrap(),
        before,
        "the failed edit changed no credit"
    );
}

/// A metadata edit that credits a new person who links a Discogs artist
/// stores what Discogs gives them in the library's languages.
#[tokio::test]
async fn an_edit_crediting_a_new_catalog_person_stores_their_data() {
    let (manager, _temp_dir, album, release) = manager_with_release().await;
    store_discogs_key_and_english(&manager).await;
    manager.fakes.seed_discogs_artist(
        "4242",
        serde_json::json!({
            "id": 4242,
            "name": "Catalog Artist",
            "profile": "A person made up for tests.",
            "urls": ["https://example.test/catalog-artist"],
        })
        .to_string(),
    );

    manager
        .library
        .release_editor()
        .apply_release_metadata_user_edit(&release.id, &edit_crediting_a_catalog_person())
        .await
        .unwrap();

    let credits = manager.library.manager().get_people_for_album(&album.id).await.unwrap();
    let [credit] = credits.as_slice() else { panic!("one album credit: {credits:?}") };
    let texts = bae_records::test_fixtures::person_fills::texts_of(
        manager.library.store(),
        &credit.artist.id,
    )
    .await;
    let stored: Vec<_> = texts
        .iter()
        .map(|text| {
            (
                text.language.as_str(),
                text.bio.as_ref().map(|bio| bio.text.as_str()),
                text.links.clone(),
            )
        })
        .collect();
    assert_eq!(
        stored,
        [(
            "en",
            Some("A person made up for tests."),
            vec!["https://example.test/catalog-artist".to_string()]
        )]
    );
}

/// A metadata edit that gives a credited person a MusicBrainz id they lacked
/// asks their sources again, so one that can't be asked fails the edit with
/// an error naming the person, and writes nothing.
#[tokio::test]
async fn an_edit_giving_a_person_a_missing_catalog_id_asks_their_sources() {
    let (manager, _temp_dir, album, release) = manager_with_release().await;
    store_discogs_key_and_english(&manager).await;
    manager.fakes.seed_discogs_artist(
        "4242",
        serde_json::json!({ "id": 4242, "name": "Catalog Artist" }).to_string(),
    );
    manager
        .library
        .release_editor()
        .apply_release_metadata_user_edit(&release.id, &edit_crediting_a_catalog_person())
        .await
        .unwrap();
    manager.fakes.seed_discogs_artist_refused("4242");
    let before = manager.library.manager().get_people_for_album(&album.id).await.unwrap();
    let mut edit = edit_crediting_a_catalog_person();
    let bae_import::PersonAssignment::Credit { credit } =
        &mut edit.album_person_assignments[0].artist
    else {
        panic!("the edit credits a person by their record");
    };
    credit.musicbrainz_artist_id = Some("a1b2c3d4-0000-4000-8000-000000000001".to_string());

    let error = manager
        .library
        .release_editor()
        .apply_release_metadata_user_edit(&release.id, &edit)
        .await
        .expect_err("an unreachable source fails the edit");

    assert_eq!(
        error.category(),
        bae_diagnostics::UiErrorCategory::PersonLookupFailed {
            person: "Catalog Artist".to_string()
        }
    );
    assert_eq!(
        manager.library.manager().get_people_for_album(&album.id).await.unwrap(),
        before,
        "the failed edit gave the person no id"
    );
}
