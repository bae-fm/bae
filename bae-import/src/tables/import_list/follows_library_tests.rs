//! What this device imported places: a release on Done, dated by when its
//! release was written, and what its Done row shows of its library album:
//! the album's title, its credits and the names they print, each moved by
//! the write that changes it in the library.

use crate::tables::import_list::placement::tests::*;
use crate::tables::import_list::tests::*;
use bae_records::test_fixtures::people_apart::{
    meet_musicbrainz_artist, merge_apart, musicbrainz_artist,
};
use bae_records::test_fixtures::test_records;

/// What this device imported from a folder's files puts it on Done, dated by
/// when its release was written and showing its library album, whatever else
/// is stored for it; the release deleted from the library puts it back.
#[tokio::test]
async fn an_imported_release_is_done_dated_by_its_release() {
    let lib = Library::new().await;
    lib.run(lib.scan_dated("Album", 100) + lib.skip("Album")).await;
    let imported_at = 1_767_225_600_000;
    assert_eq!(
        lib.moved(lib.imported("Album", "2026-01-01T00:00:00.123456789+00:00")).await,
        moves([(
            lib.release("Album"),
            Some(found("Album").on("done").dated(imported_at + 123).shown("Album Title", Some("")))
        )])
    );
    assert_eq!(
        lib.moved(lib.release_deleted("Album")).await,
        moves([(lib.release("Album"), Some(found("Album").on("skipped").dated(100)))])
    );
}

/// The MusicBrainz artist the album is first credited to.
const ARTIST_A_MUSICBRAINZ: &str = "artist-a-mbid";

/// The MusicBrainz artist the album's second credit names.
const ARTIST_B_MUSICBRAINZ: &str = "artist-b-mbid";

/// A MusicBrainz artist whose library id sorts before `than`'s, which a
/// merge of the two keeps.
fn surviving_musicbrainz(than: &str) -> String {
    let id = musicbrainz_artist(than);
    (0..)
        .map(|n| format!("survivor-mbid-{n}"))
        .find(|candidate| musicbrainz_artist(candidate) < id)
        .expect("some id sorts first")
}

/// The name each device's library holds for artist `person_id`.
async fn person_name(db: &bae_store::Store, person_id: &str) -> String {
    test_records(db)
        .find_person_by_id(person_id)
        .await
        .unwrap()
        .expect("the library holds the artist")
        .name
}

/// The Done row follows its library album: retitling it, its credits coming,
/// going and changing, the artists they name being renamed or merged by
/// another device, the credit names they print, and the release moving to
/// another album. A release nobody imported moves for none of it.
///
/// It runs over two stores because the artist renames and merges it follows
/// are written by another device, and making two stores takes the time of
/// two coven store creations.
#[test]
fn a_done_row_follows_its_library_album() {
    bae_store::test_devices::run_two_store_test(crate::TEST_SCHEMA, async |devices| {
        devices.pause().await;
        let lib = Library::on(devices.a().clone()).await;
        let records = lib.records();
        meet_musicbrainz_artist(&records, ARTIST_A_MUSICBRAINZ, "Artist A", None).await;
        meet_musicbrainz_artist(&records, ARTIST_B_MUSICBRAINZ, "Artist B", None).await;
        let (person_a, person_b) =
            (musicbrainz_artist(ARTIST_A_MUSICBRAINZ), musicbrainz_artist(ARTIST_B_MUSICBRAINZ));
        lib.run(
            lib.scan_dated("Album", 100)
                + lib.draft("Album", "Draft Title")
                + lib.imported("Album", "2026-01-01T00:00:00Z")
                + lib.scan_dated("Other", 100),
        )
        .await;
        let done = |title: &str, artists: &str| {
            found("Album").on("done").dated(1_767_225_600_000).shown(title, Some(artists))
        };
        assert_eq!(
            lib.placed().await.get(&lib.release("Album")),
            Some(&done("Album Title", "")),
            "the library album's title, not the draft's"
        );
        let moved_to = |title: &str, artists: &str| {
            moves([(lib.release("Album"), Some(done(title, artists)))])
        };
        let release_id = lib.release_id("Album");
        let album_id = records.find_release_by_id(&release_id).await.unwrap().unwrap().album_id;
        let credit = |artist: &str, position: u32, credit: Option<&str>, join: Option<&str>| {
            bae_records::DbAlbumPerson {
                credit: credit.map(bae_records::credits::OtherName::of),
                join_phrase: join.map(str::to_string),
                ..bae_records::DbAlbumPerson::new(
                    &coven::UuidIds,
                    &album_id,
                    artist,
                    position,
                    bae_store::test_fixtures::fixed_now(),
                )
            }
        };
        let credited = |credits: Vec<bae_records::DbAlbumPerson>| {
            let records = records.clone();
            let release_id = release_id.clone();
            async move {
                let mut artists = Vec::new();
                for credit in &credits {
                    artists.push(
                        records
                            .find_person_by_id(&credit.person_id)
                            .await
                            .unwrap()
                            .expect("the library holds the credited artist"),
                    );
                }
                records
                    .save_release_metadata_for_test(&release_id, |rows| {
                        for artist in artists {
                            if !rows.picked.contains(&artist.id) {
                                rows.picked.push(artist.id.clone());
                            }
                            if !rows.credits.iter().any(|credit| credit.id == artist.id) {
                                rows.credits.push(artist);
                            }
                        }
                        *rows.album_people = credits;
                    })
                    .await
                    .unwrap()
            }
        };
        assert_eq!(
            lib.moved_after(async {
                records.rename_album_for_test(&album_id, "Retitled").await.unwrap()
            })
            .await,
            moved_to("Retitled", "")
        );
        assert_eq!(
            lib.moved_after(credited(vec![credit(&person_a, 0, None, Some(" & "))])).await,
            moved_to("Retitled", "Artist A")
        );
        assert_eq!(
            lib.moved_after(credited(vec![
                credit(&person_a, 0, None, Some(" & ")),
                credit(&person_b, 1, None, None),
            ]))
            .await,
            moved_to("Retitled", "Artist A, Artist B")
        );
        let entered = |name: &str| bae_store::EnteredName::parse(name).unwrap();
        assert_eq!(
            lib.moved_after(async {
                records
                    .edit_person(
                        &person_b,
                        bae_records::PersonEdit {
                            added_names: vec![entered("Printed B")],
                            ..Default::default()
                        },
                    )
                    .await
                    .unwrap()
            })
            .await,
            moves([]),
            "a credit name no credit prints shows nowhere"
        );
        assert_eq!(
            lib.moved_after(credited(vec![
                credit(&person_a, 0, None, Some(" & ")),
                credit(&person_b, 1, Some("Printed B"), None),
            ]))
            .await,
            moved_to("Retitled", "Artist A, Printed B")
        );
        assert_eq!(
            lib.moved_after(async {
                records
                    .edit_person(
                        &person_b,
                        bae_records::PersonEdit {
                            name_changes: [(
                                bae_records::credits::OtherName::of("Printed B").key,
                                bae_records::NameChange::Rename(entered("Printed Bee")),
                            )]
                            .into(),
                            ..Default::default()
                        },
                    )
                    .await
                    .unwrap()
            })
            .await,
            moved_to("Retitled", "Artist A, Printed Bee")
        );
        // B, apart, meets artist A under another name; the later write's
        // name lands on A.
        meet_musicbrainz_artist(
            &test_records(devices.b()),
            ARTIST_A_MUSICBRAINZ,
            "Renamed A",
            None,
        )
        .await;
        assert_eq!(
            lib.moved_after(async {
                devices.resume().await;
                devices
                    .settle("artist A's new name", async |_, db| {
                        person_name(db, &musicbrainz_artist(ARTIST_A_MUSICBRAINZ)).await
                            == "Renamed A"
                    })
                    .await;
            })
            .await,
            moved_to("Retitled", "Renamed A, Printed Bee")
        );
        // Each device gives one artist the same Discogs id while apart: the
        // one B holds, whose id sorts first, survives the merge.
        let survivor_musicbrainz = surviving_musicbrainz(ARTIST_A_MUSICBRAINZ);
        meet_musicbrainz_artist(
            &test_records(devices.b()),
            &survivor_musicbrainz,
            "Survivor",
            None,
        )
        .await;
        assert_eq!(
            lib.moved_after(merge_apart(devices, ("Renamed A", "Survivor"), "discogs-merged"))
                .await,
            moves([]),
            "a merged artist's credit goes on printing the absorbed artist's name"
        );
        assert_eq!(
            lib.moved_after(credited(vec![credit(&person_a, 0, None, None)])).await,
            moved_to("Retitled", "Survivor")
        );
        let other_album = bae_util::test_ids::test_uuid("other album");
        assert_eq!(
            lib.moved_after(async {
                records
                    .set_records_atomic(bae_records::RecordsChange {
                        release_id: release_id.clone(),
                        records: Vec::new(),
                        current_album_id: album_id.clone(),
                        target_album_id: other_album.clone(),
                        new_album: Some(bae_records::DbAlbum {
                            id: other_album.clone(),
                            title: "Other Album".to_string(),
                            year: None,
                            is_compilation: false,
                            created_at: bae_store::test_fixtures::fixed_now(),
                        }),
                    })
                    .await
                    .unwrap()
            })
            .await,
            moved_to("Other Album", "Survivor"),
            "the album it lands on takes its credits"
        );
    });
}
