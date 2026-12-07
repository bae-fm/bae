//! Resolving the artists a write names, and the credit lines every surface
//! prints: printed names, merged artists, typed credits and an artist's other
//! names.

use super::*;
use crate::manager::tests::*;
use bae_records::{DbAlbum, DbRelease};
use bae_util::test_files::TestFolder;
use time::UtcDateTime;

#[tokio::test]
async fn exact_various_artists_source_match_wins_over_the_other_provider_row() {
    let (test, _tmp) = setup_test_manager().await;
    let manager = test.library.manager();
    let discogs_artist = DbPerson {
        id: bae_util::test_ids::test_uuid("1da4c08e-afdf-45f9-aad8-0e5d681d2f29"),
        name: "Artist Group".to_string(),
        sort_name: None,
        discogs_artist_id: Some(bae_records::VARIOUS_ARTISTS.discogs.to_string()),
        musicbrainz_artist_id: None,
        created_at: manager.clock.now().into(),
    };
    let musicbrainz_artist = DbPerson {
        id: bae_util::test_ids::test_uuid("9556efc5-bd4b-47b2-b699-4c2f44c83c91"),
        name: "Artist Group".to_string(),
        sort_name: None,
        discogs_artist_id: None,
        musicbrainz_artist_id: Some(bae_records::VARIOUS_ARTISTS.musicbrainz.to_string()),
        created_at: manager.clock.now().into(),
    };
    manager.insert_person(&discogs_artist).await.unwrap();
    manager.insert_person(&musicbrainz_artist).await.unwrap();

    let incoming = DbPerson {
        id: bae_util::test_ids::test_uuid("8a85b0df-729d-42d1-86d1-4de55db1415c"),
        name: "Artist Group".to_string(),
        sort_name: None,
        discogs_artist_id: None,
        musicbrainz_artist_id: Some(bae_records::VARIOUS_ARTISTS.musicbrainz.to_string()),
        created_at: manager.clock.now().into(),
    };
    let resolved = manager.find_or_create_people(std::slice::from_ref(&incoming)).await.unwrap();

    assert_eq!(resolved, [musicbrainz_artist.id]);
    assert!(manager.get_person_by_id(&incoming.id).await.unwrap().is_none());
}

#[tokio::test]
async fn a_credit_whose_discogs_id_names_another_artist_is_its_musicbrainz_artist() {
    let (test, _tmp) = setup_test_manager().await;
    let manager = test.library.manager();
    let discogs_artist = DbPerson {
        id: bae_util::test_ids::test_uuid("cross-provider-discogs-artist"),
        name: "Artist One".to_string(),
        sort_name: None,
        discogs_artist_id: Some("discogs-1".to_string()),
        musicbrainz_artist_id: Some("musicbrainz-other".to_string()),
        created_at: manager.clock.now().into(),
    };
    let musicbrainz_artist = DbPerson {
        id: bae_util::test_ids::test_uuid("cross-provider-musicbrainz-artist"),
        name: "Artist One".to_string(),
        sort_name: None,
        discogs_artist_id: None,
        musicbrainz_artist_id: Some("musicbrainz-1".to_string()),
        created_at: manager.clock.now().into(),
    };
    manager.insert_person(&discogs_artist).await.unwrap();
    manager.insert_person(&musicbrainz_artist).await.unwrap();
    let incoming = DbPerson {
        id: bae_util::test_ids::test_uuid("cross-provider-incoming-artist"),
        name: "Artist One".to_string(),
        sort_name: None,
        discogs_artist_id: Some("discogs-1".to_string()),
        musicbrainz_artist_id: Some("musicbrainz-1".to_string()),
        created_at: manager.clock.now().into(),
    };

    let resolved = manager.find_or_create_people(&[incoming]).await.unwrap();

    assert_eq!(
        resolved,
        std::slice::from_ref(&musicbrainz_artist.id),
        "the MusicBrainz id decides"
    );
    let musicbrainz_artist = manager.get_person_by_id(&musicbrainz_artist.id).await.unwrap();
    assert_eq!(musicbrainz_artist.unwrap().discogs_artist_id, None, "the Discogs id is dropped");
    let discogs_artist = manager.get_person_by_id(&discogs_artist.id).await.unwrap().unwrap();
    assert_eq!(discogs_artist.musicbrainz_artist_id.as_deref(), Some("musicbrainz-other"));
}

// ── Credit lines: printed names and joins, one builder for every surface ────
//
// The library holds an album credited "Artist A & B Alias" (Artist B printed
// under one of its other names) and a track credited "Artist A feat. Artist
// B"; its other track has no credits of its own. Every surface prints those
// lines from the same stored credits.

const CREDIT_PERSON_A: &str = "6d1f3a20-8b4c-4e2a-9f1d-2c3b4a5d6e01";

const CREDIT_PERSON_B: &str = "6d1f3a20-8b4c-4e2a-9f1d-2c3b4a5d6e02";

struct CreditedLibrary {
    manager: TestManager,
    _temp_dir: TestFolder,
    album: DbAlbum,
    release: DbRelease,
    featured: DbTrack,
    plain: DbTrack,
}

/// What the person page of an artist shows: its head and how many albums
/// its albums section lists.
struct PersonPage {
    head: bae_views::person_page::PersonHead,
    albums: u64,
}

/// The page of the artist `person_id`, as its views first read it.
async fn person_page(manager: &LibraryManager, person_id: &str) -> PersonPage {
    let views = views(manager);
    let head = views
        .subscribe_person_head(Some(person_id.to_string()))
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
        .expect("the artist's page");
    let albums = views
        .subscribe_person_album_count(person_id, &bae_views::person_page::PersonSectionKind::Albums)
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap();
    PersonPage { head, albums }
}

async fn credited_library() -> CreditedLibrary {
    credited_library_holding(None).await
}

/// The credited library with Artist A and Artist B each holding
/// `discogs_artist_id`, as two devices apart can leave two artists.
async fn credited_library_holding(discogs_artist_id: Option<&str>) -> CreditedLibrary {
    let (manager, temp_dir, album, release) = manager_with_release().await;
    for (id, name) in [(CREDIT_PERSON_A, "Artist A"), (CREDIT_PERSON_B, "Artist B")] {
        manager
            .library
            .manager()
            .records
            .insert_person(&DbPerson {
                id: id.to_string(),
                name: name.to_string(),
                sort_name: None,
                discogs_artist_id: discogs_artist_id.map(str::to_string),
                musicbrainz_artist_id: None,
                created_at: UtcDateTime::now(),
            })
            .await
            .unwrap();
    }
    let now = UtcDateTime::now();
    for (artist, position, credit, join) in
        [(CREDIT_PERSON_A, 0, None, Some(" & ")), (CREDIT_PERSON_B, 1, Some("B Alias"), None)]
    {
        manager
            .library
            .manager()
            .records
            .insert_album_person(&bae_records::DbAlbumPerson {
                credit: credit.map(bae_records::credits::CreditName::of),
                join_phrase: join.map(str::to_string),
                ..bae_records::DbAlbumPerson::new(&coven::UuidIds, &album.id, artist, position, now)
            })
            .await
            .unwrap();
    }
    let featured = DbTrack::new_test(
        &release.id,
        &coven::IdSource::new_id(&coven::UuidIds).to_string(),
        "Featured",
        1,
    );
    let plain = DbTrack::new_test(
        &release.id,
        &coven::IdSource::new_id(&coven::UuidIds).to_string(),
        "Plain",
        2,
    );
    manager.library.manager().records.insert_track(&featured).await.unwrap();
    manager.library.manager().records.insert_track(&plain).await.unwrap();
    for (artist, position, join) in
        [(CREDIT_PERSON_A, 0, Some(" feat. ")), (CREDIT_PERSON_B, 1, None)]
    {
        manager
            .library
            .manager()
            .records
            .insert_track_person(&bae_records::DbTrackPerson {
                join_phrase: join.map(str::to_string),
                ..bae_records::DbTrackPerson::new(
                    &coven::UuidIds,
                    &featured.id,
                    artist,
                    position,
                    now,
                )
            })
            .await
            .unwrap();
    }
    CreditedLibrary { manager, _temp_dir: temp_dir, album, release, featured, plain }
}

/// The lines the album page, the release's track rows, the queue, search and
/// Save As tags print.
struct PrintedLines {
    album_page: String,
    featured_row: String,
    plain_row: String,
    queued_featured: String,
    searched_album: String,
    saved_people: Vec<String>,
    saved_album_people: Vec<String>,
}

async fn printed_lines(library: &CreditedLibrary) -> PrintedLines {
    let manager = &library.manager;
    let album = views(manager.library.manager())
        .find_album_head(&library.album.id)
        .await
        .unwrap()
        .expect("the album");
    let track_list = views(manager.library.manager())
        .find_release_track_list(&library.release.id)
        .await
        .unwrap()
        .expect("the release's tracks");
    let row = |id: &str| {
        track_list
            .track_groups
            .iter()
            .flat_map(|group| &group.tracks)
            .find(|track| track.id == id)
            .expect("the track's row")
            .artist_line
            .plain_text()
    };
    let queued_featured =
        bae_playback::tables::track_display(&manager.library.manager().store, &library.featured.id)
            .await
            .unwrap()
            .expect("the track's display")
            .artist_line
            .plain_text();
    let searched_album = views(manager.library.manager())
        .search_rows("Test Album", 10)
        .await
        .unwrap()
        .albums
        .first()
        .expect("the album is found")
        .artist_line
        .plain_text();
    let tags = manager.library.manager().records.track_tags(&library.featured.id).await.unwrap();
    let saved = bae_transfers::ResolvedSaveTags::of(tags).tags;
    let names = |line: &bae_types::credits::CreditLine| {
        line.name_values().map(str::to_string).collect::<Vec<_>>()
    };
    PrintedLines {
        album_page: album.album.artist_line.plain_text(),
        featured_row: row(&library.featured.id),
        plain_row: row(&library.plain.id),
        queued_featured,
        searched_album,
        saved_people: names(&saved.artists),
        saved_album_people: names(&saved.album_artists),
    }
}

#[tokio::test]
async fn every_surface_prints_the_credits_as_stated() {
    let library = credited_library().await;

    let lines = printed_lines(&library).await;

    assert_eq!(lines.album_page, "Artist A & B Alias");
    assert_eq!(lines.featured_row, "Artist A feat. Artist B");
    assert_eq!(lines.plain_row, "Artist A & B Alias", "a track with no credits of its own");
    assert_eq!(lines.queued_featured, "Artist A feat. Artist B");
    assert_eq!(lines.searched_album, "Artist A & B Alias");
    assert_eq!(lines.saved_people, ["Artist A", "Artist B"], "each credit is its own value");
    assert_eq!(lines.saved_album_people, ["Artist A", "B Alias"]);
}

/// A credit printing another name still links its artist: the album lists
/// Artist B, and Artist B's page lists the album and the name.
#[tokio::test]
async fn a_printed_name_shows_in_place_of_the_artists_while_the_link_names_the_artist() {
    let library = credited_library().await;

    let credits =
        library.manager.library.manager().get_people_for_album(&library.album.id).await.unwrap();
    let detail = person_page(library.manager.library.manager(), CREDIT_PERSON_B).await;

    assert_eq!(credits[1].artist.id, CREDIT_PERSON_B);
    assert_eq!(credits[1].artist.name, "Artist B");
    assert_eq!(credits[1].printed(), "B Alias");
    assert_eq!(detail.albums, 1);
    assert_eq!(
        detail
            .head
            .also_credited_as
            .iter()
            .flatten()
            .map(|name| name.name.as_str())
            .collect::<Vec<_>>(),
        ["B Alias"]
    );
}

/// Artist B merged into Artist A: a credit with a printed name keeps it, and
/// a credit of B with none keeps printing "Artist B", which the merge made one
/// of A's other names. The merge is a write meeting the Discogs id both hold,
/// which merges them into the smaller id.
#[tokio::test]
async fn a_merged_artists_credit_keeps_printing_the_dropped_name_or_its_stored_one() {
    let library = credited_library_holding(Some("credited-discogs-id")).await;
    let credit = DbPerson {
        id: coven::IdSource::new_id(&coven::UuidIds).to_string(),
        name: "Artist A".to_string(),
        sort_name: None,
        discogs_artist_id: Some("credited-discogs-id".to_string()),
        musicbrainz_artist_id: None,
        created_at: UtcDateTime::now(),
    };
    let resolved =
        library.manager.library.manager().records.find_or_create_people(&[credit]).await.unwrap();
    assert_eq!(resolved, [CREDIT_PERSON_A]);

    let lines = printed_lines(&library).await;

    assert_eq!(lines.album_page, "Artist A & B Alias");
    assert_eq!(lines.featured_row, "Artist A feat. Artist B");
}

/// A typed artist added after a picked one prints after ", ", and the last
/// credit's join is not kept: removing the credit after one leaves that one
/// printing none.
#[tokio::test]
async fn an_edit_prints_typed_artists_with_commas_and_drops_the_last_join() {
    let library = credited_library().await;
    let manager = &library.manager;
    let person_a = bae_records::ExistingPerson::from(
        manager
            .library
            .manager()
            .get_person_by_id(CREDIT_PERSON_A)
            .await
            .unwrap()
            .expect("Artist A"),
    );
    let edit = |album_people: Vec<bae_import::Credited>| bae_import::ReleaseMetadataEdit {
        album_title: "Test Album".to_string(),
        album_person_assignments: album_people,
        album_year: None,
        pressing: Default::default(),
        tracks: vec![
            bae_import::TrackUserEdit {
                title: "Featured".to_string(),
                person_assignments: bae_import::TrackPersonAssignments::AlbumPeople,
                file: None,
            },
            bae_import::TrackUserEdit {
                title: "Plain".to_string(),
                person_assignments: bae_import::TrackPersonAssignments::AlbumPeople,
                file: None,
            },
        ],
    };

    // The second credit removed: Artist A's " & " no longer prints.
    manager
        .library
        .release_editor()
        .apply_release_metadata_user_edit(
            &library.release.id,
            &edit(vec![bae_import::Credited {
                artist: bae_import::PersonAssignment::picked(person_a.clone()),
                join: Some(" & ".to_string()),
            }]),
        )
        .await
        .unwrap();
    assert_eq!(printed_lines(&library).await.album_page, "Artist A");
    let kept = manager.library.manager().get_people_for_album(&library.album.id).await.unwrap();
    assert_eq!(kept[0].join, None, "the last credit keeps no join");

    // A typed artist added after it prints after ", ".
    manager
        .library
        .release_editor()
        .apply_release_metadata_user_edit(
            &library.release.id,
            &edit(vec![
                bae_import::Credited::plain(bae_import::PersonAssignment::picked(person_a)),
                bae_import::Credited::plain(bae_import::PersonAssignment::named("Typed Artist")),
            ]),
        )
        .await
        .unwrap();
    assert_eq!(printed_lines(&library).await.album_page, "Artist A, Typed Artist");
}

/// A credit name is the artist's to keep: renamed, every credit printing it
/// prints the new name; removed, they print the artist's own.
#[tokio::test]
async fn renaming_or_removing_a_credit_name_reaches_every_credit_printing_it() {
    let library = credited_library().await;
    let manager = &library.manager;

    manager
        .library
        .manager()
        .rename_person_credit_name(CREDIT_PERSON_B, "b alias", "B Other")
        .await
        .unwrap();
    assert_eq!(printed_lines(&library).await.album_page, "Artist A & B Other");

    manager.library.records().remove_person_credit_name(CREDIT_PERSON_B, "b other").await.unwrap();
    assert_eq!(printed_lines(&library).await.album_page, "Artist A & Artist B");
    let detail = person_page(manager.library.manager(), CREDIT_PERSON_B).await;
    assert!(detail.head.also_credited_as.is_none());
}

/// Giving a printed name to an artist the library no longer holds is
/// refused, and its line says what it acted on changed meanwhile.
#[tokio::test]
async fn a_printed_name_for_an_artist_gone_meanwhile_is_refused() {
    let library = credited_library().await;
    let refused = library
        .manager
        .library
        .manager()
        .add_person_credit_name("6d1f3a20-8b4c-4e2a-9f1d-2c3b4a5d6eff", "A Pseudonym")
        .await
        .expect_err("an artist the library doesn't hold takes no printed name");
    assert!(
        matches!(
            &refused,
            LibraryError::CreditName(bae_records::CreditNameError::PersonMissing(_))
        ),
        "{refused:?}"
    );
    assert_eq!(refused.category(), bae_diagnostics::UiErrorCategory::ChangedMeanwhile);
}

/// A typed credit that is one of an artist's other names is a new artist:
/// only a catalog id names a library artist.
#[tokio::test]
async fn a_typed_credit_matching_a_credit_name_is_a_new_artist() {
    let library = credited_library().await;
    let manager = &library.manager;
    manager.library.manager().add_person_credit_name(CREDIT_PERSON_A, "A Pseudonym").await.unwrap();

    manager
        .library
        .release_editor()
        .apply_release_metadata_user_edit(
            &library.release.id,
            &bae_import::ReleaseMetadataEdit {
                album_title: "Test Album".to_string(),
                album_person_assignments: vec![bae_import::Credited::plain(
                    bae_import::PersonAssignment::named("a pseudonym"),
                )],
                album_year: None,
                pressing: Default::default(),
                tracks: vec![
                    bae_import::TrackUserEdit {
                        title: "Featured".to_string(),
                        person_assignments: bae_import::TrackPersonAssignments::AlbumPeople,
                        file: None,
                    },
                    bae_import::TrackUserEdit {
                        title: "Plain".to_string(),
                        person_assignments: bae_import::TrackPersonAssignments::AlbumPeople,
                        file: None,
                    },
                ],
            },
        )
        .await
        .unwrap();

    let credits = manager.library.manager().get_people_for_album(&library.album.id).await.unwrap();
    assert_eq!(credits.len(), 1);
    assert_ne!(credits[0].artist.id, CREDIT_PERSON_A);
    assert_eq!(credits[0].artist.name, "a pseudonym");
}

/// After a merge the survivor's page shows it under the kept name, the page
/// of the artist merged away shows the survivor too, and a merge of an
/// artist merged away says it changed meanwhile.
#[tokio::test]
async fn a_merge_leaves_one_artist_page_under_the_kept_name() {
    let library = credited_library().await;
    let manager = library.manager.library.manager();
    let (survivor, absorbed) = if CREDIT_PERSON_A < CREDIT_PERSON_B {
        (CREDIT_PERSON_A, CREDIT_PERSON_B)
    } else {
        (CREDIT_PERSON_B, CREDIT_PERSON_A)
    };

    manager
        .merge_people(absorbed, survivor, bae_records::KeptName::This)
        .await
        .expect("merge the artists");

    let page = person_page(manager, survivor).await;
    assert_eq!(
        page.head.artist.name,
        manager.get_person_by_id(absorbed).await.unwrap().unwrap().name
    );
    assert_eq!(person_page(manager, absorbed).await.head.artist.id, survivor);
    let refused = manager
        .merge_people(absorbed, survivor, bae_records::KeptName::This)
        .await
        .expect_err("an artist merged away merges no more");
    assert_eq!(refused.category(), bae_diagnostics::UiErrorCategory::ChangedMeanwhile);
}

/// Linking a person to a catalog record whose source can't be asked about
/// fails with an error naming the person, and leaves the person unlinked.
#[tokio::test]
async fn a_link_whose_source_is_unreachable_fails_naming_the_person() {
    let (test, _tmp) = setup_test_manager().await;
    let manager = test.library.manager();
    test.library
        .catalogs()
        .store_discogs_key("test-discogs-token", bae_preferences::DiscogsValidation::Valid)
        .await
        .unwrap();
    test.fakes.seed_discogs_artist_refused("4242");
    let person = DbPerson {
        id: bae_util::test_ids::test_uuid("person-to-link"),
        name: "Person To Link".to_string(),
        sort_name: None,
        discogs_artist_id: None,
        musicbrainz_artist_id: None,
        created_at: manager.clock.now().into(),
    };
    manager.insert_person(&person).await.unwrap();
    let session = test.library.catalogs().session().await.unwrap();

    let error = manager
        .link_person_catalog_record(
            &person.id,
            bae_catalogs::catalog::LookupCatalog::Discogs,
            "4242",
            session,
        )
        .await
        .expect_err("an unreachable source fails the link");

    assert_eq!(
        error.category(),
        bae_diagnostics::UiErrorCategory::PersonLookupFailed {
            person: "Person To Link".to_string()
        }
    );
    let kept = manager.get_person_by_id(&person.id).await.unwrap().expect("the person stays");
    assert_eq!(kept.discogs_artist_id, None, "the failed link linked nothing");
}
