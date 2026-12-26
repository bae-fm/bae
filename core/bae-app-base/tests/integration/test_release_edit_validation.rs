//! The release-metadata edit rule is enforced on the write, not on one caller.
//!
//! The desktop editor shapes its form through `RawReleaseEdit::shape`, which
//! rejects a blank album title and an artist-less album. MCP's
//! `release_metadata_update` builds a `ReleaseMetadataEdit`
//! field-for-field and hands it straight to
//! `ReleaseEditor::apply_release_metadata_user_edit`. These tests drive that
//! write path the way those surfaces do, with no editor in front of it.

use bae_import::{PersonAssignment, ReleaseMetadataEdit, TrackPersonAssignments, TrackUserEdit};
use bae_records::{DbAlbum, DbPerson, DbRelease, DbTrack};
use time::UtcDateTime;

/// One album, one release, one track — enough for an edit to land on.
async fn seed(records: &bae_records::Records) -> (String, String) {
    let artist = DbPerson {
        id: coven::IdSource::new_id(&coven::UuidIds).to_string(),
        name: "Original Artist".to_string(),
        sort_name: None,
        discogs_artist_id: None,
        musicbrainz_artist_id: None,
        created_at: UtcDateTime::now(),
    };
    let album = DbAlbum {
        id: coven::IdSource::new_id(&coven::UuidIds).to_string(),
        title: "Original Album".to_string(),
        year: None,
        is_compilation: false,
        created_at: UtcDateTime::now(),
    };
    let release = DbRelease {
        id: coven::IdSource::new_id(&coven::UuidIds).to_string(),
        album_id: album.id.clone(),
        release_name: None,
        pressing: bae_types::pressing::Pressing::blank(),

        source_folder_name: None,
        discogs_page: None,
        album_loudness_lufs: None,
        album_peak_linear: None,
        created_at: UtcDateTime::now(),
    };
    let track = DbTrack {
        id: coven::IdSource::new_id(&coven::UuidIds).to_string(),
        release_id: release.id.clone(),
        title: "Original Track".to_string(),
        medium_id: bae_records::first_medium_id(&release.id),
        side: std::num::NonZeroU8::MIN,
        track_number: std::num::NonZeroU32::MIN,
        duration_ms: 180_000,
        stated_length_ms: None,
        created_at: UtcDateTime::now(),
    };
    records.insert_person(&artist).await.unwrap();
    records.insert_album(&album).await.unwrap();
    records.insert_release(&release).await.unwrap();
    records
        .insert_release_medium(&bae_records::DbReleaseMedium::new_test(&release.id))
        .await
        .unwrap();
    records.insert_track(&track).await.unwrap();
    (album.id, release.id)
}

/// A wire edit built field-for-field, exactly as `bae-mcp`'s
/// `AutomationReleaseMetadataEdit::into_core` builds one from an MCP tool call
/// — no shaping, no trimming.
fn wire_edit(album_title: &str, album_person_seed_names: &[&str]) -> ReleaseMetadataEdit {
    ReleaseMetadataEdit {
        album_title: album_title.to_string(),
        album_person_assignments: album_person_seed_names
            .iter()
            .map(|name| bae_import::Credited::plain(PersonAssignment::named(*name)))
            .collect(),
        album_year: None,
        pressing: Default::default(),
        tracks: vec![TrackUserEdit {
            title: "Original Track".to_string(),
            person_assignments: TrackPersonAssignments::AlbumPeople,
            file: None,
        }],
    }
}

/// Every shape the write path refuses: a blank album title — empty or
/// whitespace-only, one keystroke apart — and an album with no named artist,
/// whether none was supplied or the one that was is blank. Each is rejected and
/// leaves the stored row untouched.
#[tokio::test]
async fn invalid_edits_are_rejected_on_the_write_path() {
    for (case, album_title, album_person_seed_names) in [
        ("an empty album title", "", &["Artist Alpha"][..]),
        ("a whitespace-only album title", "   ", &["Artist Alpha"][..]),
        ("an artist-less album", "Album Alpha", &[][..]),
        ("a blank album artist name", "Album Alpha", &["  "][..]),
    ] {
        let (library, _tmp) = bae_app_base::test_libraries::setup_test_library().await;
        let records = library.records().clone();
        let (album_id, release_id) = seed(&records).await;

        let result = library
            .release_editor()
            .apply_release_metadata_user_edit(
                &release_id,
                &wire_edit(album_title, album_person_seed_names),
            )
            .await;

        assert!(
            matches!(result, Err(bae_import::ReleaseEditError::Edit(_))),
            "{case} must be rejected, got {result:?}",
        );
        let album = records.find_album_by_id(&album_id).await.unwrap().unwrap();
        assert_eq!(album.title, "Original Album", "{case}: a rejected edit must not have written",);
    }
}

/// The editor trims what the user types before it ever reaches the write. A
/// surface that hands over raw text gets the same treatment, so the two agree on
/// what lands in the row.
#[tokio::test]
async fn an_untrimmed_album_title_is_stored_trimmed() {
    let (library, _tmp) = bae_app_base::test_libraries::setup_test_library().await;
    let records = library.records().clone();
    let (album_id, release_id) = seed(&records).await;

    library
        .release_editor()
        .apply_release_metadata_user_edit(
            &release_id,
            &wire_edit("  Album Alpha  ", &["Artist Alpha"]),
        )
        .await
        .unwrap();

    let album = records.find_album_by_id(&album_id).await.unwrap().unwrap();
    assert_eq!(album.title, "Album Alpha");
}

/// The artist names a user edit does supply are trimmed.
#[tokio::test]
async fn new_artist_names_are_stored_trimmed() {
    let (library, _tmp) = bae_app_base::test_libraries::setup_test_library().await;
    let records = library.records().clone();
    let (album_id, release_id) = seed(&records).await;

    library
        .release_editor()
        .apply_release_metadata_user_edit(
            &release_id,
            &wire_edit("Album Alpha", &["  Artist Alpha  "]),
        )
        .await
        .unwrap();

    let artists = records.get_people_for_album(&album_id).await.unwrap();
    assert!(
        artists.iter().any(|a| a.artist.name == "Artist Alpha"),
        "expected a trimmed artist name, got {:?}",
        artists.iter().map(|a| &a.artist.name).collect::<Vec<_>>(),
    );
}

/// Whether an album is a compilation follows its credits at every edit:
/// crediting it to the various-artists artist alone marks it one, and
/// crediting it to anyone else, or to that artist beside another, unmarks it.
#[tokio::test]
async fn editing_the_album_artist_decides_whether_it_is_a_compilation() {
    let (library, _tmp) = bae_app_base::test_libraries::setup_test_library().await;
    let records = library.records().clone();
    let (album_id, release_id) = seed(&records).await;

    for (artists, compilation) in [
        (&["Various Artists"][..], true),
        (&["Artist Alpha"][..], false),
        (&["Various Artists", "Artist Alpha"][..], false),
    ] {
        library
            .release_editor()
            .apply_release_metadata_user_edit(&release_id, &wire_edit("Album Alpha", artists))
            .await
            .unwrap();
        let album = records.find_album_by_id(&album_id).await.unwrap().unwrap();
        assert_eq!(album.is_compilation, compilation, "credited to {artists:?}");
    }
}
