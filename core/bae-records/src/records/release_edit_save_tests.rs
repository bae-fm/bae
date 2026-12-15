//! Saving an editor's form: refused, with nothing written, when the release
//! is not as the editor opened on it, as the save's own write finds it; and
//! a picked artist the library no longer holds saved as the editor shows it.

use super::*;
use crate::test_fixtures::{ALBUM_A, RELEASE_A, TRACK_A};

#[tokio::test]
async fn a_metadata_edit_changes_the_year_and_keeps_the_pressings_media() {
    use bae_types::pressing::{made_of, Medium};

    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    crate::test_fixtures::album_with_releases(&records, ALBUM_A, "Album Title", &[RELEASE_A]).await;
    let facts = made_of(Medium::Cd, 2);
    let media = facts.media.clone();
    records.change_release_pressing_facts(RELEASE_A, |held| *held = facts).await.unwrap();

    records
        .save_release_metadata_for_test(RELEASE_A, |edit| edit.pressing.year = Some(2000))
        .await
        .unwrap();

    let pressing = records.find_release_by_id(RELEASE_A).await.unwrap().unwrap().pressing;
    assert_eq!(pressing.typed.year, Some(2000));
    assert_eq!(pressing.facts.media, media);
}

/// A write that lands after an editor opened makes its save refuse, and the
/// refusal is decided in the save's write: the check reads the release there,
/// so it sees the write that landed, and the release keeps what that write
/// left. A save whose check finds the release as it stands goes through.
#[tokio::test]
async fn a_save_is_refused_once_the_release_changed_after_the_editor_opened() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    crate::test_fixtures::album_with_tracks(
        &records,
        (ALBUM_A, "Album Title"),
        RELEASE_A,
        &[(TRACK_A, "Track Title")],
    )
    .await;
    // What the editor opened on.
    let opened = records.find_album_by_id(ALBUM_A).await.unwrap().unwrap().title;
    records.rename_album_for_test(ALBUM_A, "Written Elsewhere").await.unwrap();

    let album_title_is = |expected: &str| {
        let expected = expected.to_string();
        move |sql: &WriteContext<'_>| {
            let statement = crate::records::test_capabilities::TitleOfAlbumParams {
                album: ALBUM_A.to_string(),
            };
            let title = bae_store::statement_row(sql, &statement)?.title;
            Ok(if title == expected { Ok(()) } else { Err(ReleaseEditRefusal::Stale) })
        }
    };
    let save = |check| async {
        let album = records.find_album_by_id(ALBUM_A).await.unwrap().unwrap();
        let release = records.find_release_by_id(RELEASE_A).await.unwrap().unwrap();
        let rows = ReleaseRows {
            album: DbAlbum { title: "Renamed".to_string(), ..album },
            release,
            mediums: records.get_release_mediums(RELEASE_A).await.unwrap(),
            tracks: Vec::new(),
            artists: Vec::new(),
            album_people: Vec::new(),
            track_people: Vec::new(),
            work_graph: WorkGraphRows {
                works: Vec::new(),
                work_people: Vec::new(),
                work_parts: Vec::new(),
                track_works: Vec::new(),
            },
            release_person_roles: Vec::new(),
            track_person_roles: Vec::new(),
        };
        records
            .save_release_edit_atomic(
                ReleaseEditPlan {
                    change: None,
                    write: ReleaseEditWrite::Applied { rows, picked: Vec::new() },
                    album_fields: AlbumFields::Written,
                },
                GonePicks::Refuse,
                check,
                |_| Ok(None),
                None,
                |_, _| Ok(()),
                |_| Ok(()),
                PeopleFillsWrite::default(),
            )
            .await
    };

    let refused = save(album_title_is(&opened)).await;
    assert!(matches!(&refused, Err(WriteError::Refused(ReleaseEditRefusal::Stale))), "{refused:?}");
    assert_eq!(
        records.find_album_by_id(ALBUM_A).await.unwrap().unwrap().title,
        "Written Elsewhere"
    );

    save(album_title_is("Written Elsewhere")).await.expect("the release is as the check found it");
    assert_eq!(records.find_album_by_id(ALBUM_A).await.unwrap().unwrap().title, "Renamed");
}

/// The id of an artist a form picked that the library no longer holds.
const GONE_PERSON: &str = "0b8e2f4a-3c6d-4e1f-9a7b-5d2c8e1f4a3b";

/// An editor's fields-only save of release A crediting the album to the
/// library artist `GONE_PERSON` the form picked, printed as `credit_name`,
/// with the values the form holds for it.
async fn save_crediting_a_gone_person(
    records: &Records,
    credit_name: Option<&str>,
    gone: GonePicks,
) -> Result<(), ReleaseEditSaveError> {
    let mut metadata = records.release_metadata_for_test(RELEASE_A).await.unwrap();
    let now = time::UtcDateTime::now();
    metadata.credits = vec![DbPerson {
        id: GONE_PERSON.to_string(),
        name: "Departed Artist".to_string(),
        sort_name: Some("Artist, Departed".to_string()),
        discogs_artist_id: None,
        musicbrainz_artist_id: None,
        created_at: now,
    }];
    metadata.picked = vec![GONE_PERSON.to_string()];
    metadata.album_people = vec![DbAlbumPerson {
        credit: credit_name.map(crate::credits::OtherName::of),
        ..DbAlbumPerson::new(&coven::UuidIds, ALBUM_A, GONE_PERSON, 0, now)
    }];
    records
        .save_release_edit_atomic(
            ReleaseEditPlan {
                change: None,
                write: ReleaseEditWrite::Fields(metadata),
                album_fields: AlbumFields::Written,
            },
            gone,
            |_| Ok(Ok(())),
            |_| Ok(None),
            None,
            |_, _| Ok(()),
            |_| Ok(()),
            PeopleFillsWrite::default(),
        )
        .await
}

/// A save writes what its editor shows: an artist the form picked that the
/// library no longer holds is a credit of the values the form holds for it,
/// which the write decides as it does a typed name, here a new artist of
/// that name, under the id the form named, printed as the form printed it.
#[tokio::test]
async fn a_picked_artist_the_library_no_longer_holds_saves_as_a_credit() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    crate::test_fixtures::album_with_tracks(
        &records,
        (ALBUM_A, "Album Title"),
        RELEASE_A,
        &[(TRACK_A, "Track Title")],
    )
    .await;

    save_crediting_a_gone_person(
        &records,
        Some("Departed Alias"),
        GonePicks::Unpick { unpicked: None },
    )
    .await
    .expect("the save writes the credit");

    let credits = records.get_people_for_album(ALBUM_A).await.unwrap();
    let [credit] = credits.as_slice() else { panic!("one album credit: {credits:?}") };
    assert_eq!(credit.artist.id, GONE_PERSON, "a new artist under the id the form named");
    assert_eq!(credit.artist.name, "Departed Artist");
    assert_eq!(credit.artist.sort_name.as_deref(), Some("Artist, Departed"));
    assert_eq!(credit.printed(), "Departed Alias", "printed as the form printed it");
}

/// A save whose caller named the artist itself refuses it once the library
/// no longer holds it, and writes nothing.
#[tokio::test]
async fn a_save_that_refuses_gone_picks_refuses_a_picked_artist_the_library_no_longer_holds() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    crate::test_fixtures::album_with_tracks(
        &records,
        (ALBUM_A, "Album Title"),
        RELEASE_A,
        &[(TRACK_A, "Track Title")],
    )
    .await;
    let before = records.get_people_for_album(ALBUM_A).await.unwrap();

    let refused = save_crediting_a_gone_person(&records, None, GonePicks::Refuse).await;

    assert!(
        matches!(
            &refused,
            Err(WriteError::Refused(ReleaseEditRefusal::Identity(IdentityRefusal::PersonGone(id))))
                if id == GONE_PERSON
        ),
        "{refused:?}"
    );
    assert_eq!(records.get_people_for_album(ALBUM_A).await.unwrap(), before);
}

/// The Discogs artist a save credits as a new person.
const NEW_DISCOGS_PERSON: &str = "7001";

/// An editor's fields-only save of release A crediting the album to a new
/// person who links Discogs artist `NEW_DISCOGS_PERSON`, storing `fills` for
/// the people it creates.
async fn save_crediting_a_new_person(
    records: &Records,
    fills: PeopleFillsWrite,
) -> Result<(), ReleaseEditSaveError> {
    let mut metadata = records.release_metadata_for_test(RELEASE_A).await.unwrap();
    let now = time::UtcDateTime::now();
    let person_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
    metadata.credits = vec![DbPerson {
        id: person_id.clone(),
        name: "New Artist".to_string(),
        sort_name: None,
        discogs_artist_id: Some(NEW_DISCOGS_PERSON.to_string()),
        musicbrainz_artist_id: None,
        created_at: now,
    }];
    metadata.picked = Vec::new();
    metadata.album_people = vec![DbAlbumPerson::new(&coven::UuidIds, ALBUM_A, &person_id, 0, now)];
    records
        .save_release_edit_atomic(
            ReleaseEditPlan {
                change: None,
                write: ReleaseEditWrite::Fields(metadata),
                album_fields: AlbumFields::Written,
            },
            GonePicks::Refuse,
            |_| Ok(Ok(())),
            |_| Ok(None),
            None,
            |_, _| Ok(()),
            |_| Ok(()),
            fills,
        )
        .await
}

/// A save that creates a person who links a catalog record stores what was
/// fetched for them in the same write.
#[tokio::test]
async fn a_save_stores_the_data_fetched_for_the_people_it_creates() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    crate::test_fixtures::album_with_tracks(
        &records,
        (ALBUM_A, "Album Title"),
        RELEASE_A,
        &[(TRACK_A, "Track Title")],
    )
    .await;
    let fetched = bae_catalogs::person_fill::FetchedPerson {
        records: bae_catalogs::person_fill::PersonRecords {
            musicbrainz: None,
            discogs: Some(NEW_DISCOGS_PERSON.to_string()),
        },
        fill: bae_catalogs::person_fill::PersonFill {
            texts: vec![bae_catalogs::person_fill::FilledText {
                language: "en".to_string(),
                bio: Some(bae_catalogs::person_fill::FilledBio {
                    text: "Discogs says so.".to_string(),
                    source: bae_catalogs::person_fill::BioSource::Discogs,
                }),
                links: Vec::new(),
            }],
            ..Default::default()
        },
        picture: None,
    };
    let fills = PeopleFillsWrite::new(
        super::person_fill::PeopleFills { people: vec![fetched], members: Vec::new() },
        &coven::UuidIds,
        time::UtcDateTime::now(),
    );

    save_crediting_a_new_person(&records, fills).await.expect("the save writes the credit");

    let credits = records.get_people_for_album(ALBUM_A).await.unwrap();
    let [credit] = credits.as_slice() else { panic!("one album credit: {credits:?}") };
    let texts = crate::test_fixtures::person_fills::texts_of(&db, &credit.artist.id).await;
    let bios: Vec<_> = texts
        .iter()
        .map(|text| (text.language.as_str(), text.bio.as_ref().map(|bio| bio.text.as_str())))
        .collect();
    assert_eq!(bios, [("en", Some("Discogs says so."))]);
}

/// A save refuses, writing nothing, when it would create a person bae
/// fetched no data for: the library's people changed after the fetch.
#[tokio::test]
async fn a_save_creating_a_person_it_fetched_nothing_for_is_refused() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    crate::test_fixtures::album_with_tracks(
        &records,
        (ALBUM_A, "Album Title"),
        RELEASE_A,
        &[(TRACK_A, "Track Title")],
    )
    .await;
    let before = records.get_people_for_album(ALBUM_A).await.unwrap();

    let refused = save_crediting_a_new_person(&records, PeopleFillsWrite::default()).await;

    assert!(
        matches!(&refused, Err(WriteError::Refused(ReleaseEditRefusal::PeopleChanged))),
        "{refused:?}"
    );
    assert_eq!(records.get_people_for_album(ALBUM_A).await.unwrap(), before);
}
