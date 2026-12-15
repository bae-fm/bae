//! Each field holds its credits, each with its artist's standing: a picked
//! artist stands in the library and a credit as its stored answer says, and
//! the field counts them.

use super::*;
use crate::tables::import_state::tests::*;
use crate::{Credited, PersonAssignment, RawTrackEdit, TrackPersonAssignments};
use bae_records::{DbPerson, ExistingPerson};
use bae_store::test_fixtures::empty_db;
use bae_store::test_fixtures::fixed_now;

fn artist(id: &str, name: &str, discogs: Option<&str>, musicbrainz: Option<&str>) -> DbPerson {
    DbPerson {
        id: id.to_string(),
        name: name.to_string(),
        sort_name: id.len().is_multiple_of(2).then_some(format!("{name}, sorted")),
        discogs_artist_id: discogs.map(str::to_string),
        musicbrainz_artist_id: musicbrainz.map(str::to_string),
        created_at: fixed_now(),
    }
}

/// The pane's album artists of the candidate `stored_pane_candidate` stores,
/// and its first track's own artists, each with its standing.
async fn fields_of(db: &bae_store::Store) -> (Option<ArtistField>, Option<ArtistField>) {
    let (_, draft) = crate::tables::import_list::ImportList::new(db.clone())
        .load_pane_reads(&crate::tables::import_state::tests::pane_candidate_key())
        .await
        .unwrap();
    let draft = draft.expect("the candidate holds a draft");
    let track =
        draft.mapping.track_sides.iter().flatten().flat_map(|side| side.rows()).find_map(|row| {
            match &row.artist {
                crate::TrackArtistDisplay::Own(field) => Some(field.clone()),
                _ => None,
            }
        });
    (draft.album_people.clone(), track)
}

/// The field `standing` of `credits`, each beside its artist's standing.
fn field_of(standing: PeopleStanding, credits: Vec<(Credited, PersonStanding)>) -> ArtistField {
    ArtistField {
        standing,
        credits: credits
            .into_iter()
            .map(|(credited, standing)| StandingCredit { credited, standing })
            .collect(),
    }
}

/// A picked artist stands in the library; each credit stands as it
/// resolved, beside its credit in the field's order, and only a catalog id a
/// library artist holds puts a credit in the library: a credit that prints
/// the name of library artists is new and suggests them. The field counts its
/// artists: all in the library, the one new artist of a field of one, or the
/// number of new artists of a field of several.
#[tokio::test]
async fn each_field_counts_how_its_artists_stand() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    for artist in [
        artist("library-artist", "Library Name", None, None),
        artist("held-artist", "Held Name", None, Some("held-musicbrainz-id")),
        artist("shared-1", "Shared Name", None, None),
        artist("shared-2", "Shared Name", None, None),
    ] {
        records.insert_person(&artist).await.unwrap();
    }
    let (_, hash) = stored_pane_candidate(&db).await;
    let controls = PaneControls::of_pane_candidate(&db);
    let picked = || {
        Credited::plain(PersonAssignment::picked(ExistingPerson {
            person_id: "library-artist".to_string(),
            name: "Library Name".to_string(),
            sort_name: Some("Library Name, sorted".to_string()),
            musicbrainz_artist_id: None,
            discogs_artist_id: None,
        }))
    };
    let named = |name: &str| Credited::plain(PersonAssignment::named(name));
    let held_by_id = || {
        Credited::plain(PersonAssignment::Credit {
            credit: bae_catalogs::credits::ArtistCredit {
                musicbrainz_artist_id: Some("held-musicbrainz-id".to_string()),
                ..bae_catalogs::credits::ArtistCredit::named("Another Name")
            },
        })
    };
    let suggest = |ids: &[&str]| PersonStanding::New {
        suggested: (!ids.is_empty()).then(|| {
            ids.iter()
                .map(|id| SuggestedPerson {
                    artist: ExistingPerson {
                        person_id: id.to_string(),
                        name: if id.starts_with("shared") { "Shared Name" } else { "Library Name" }
                            .to_string(),
                        sort_name: id.len().is_multiple_of(2).then_some(format!(
                            "{}, sorted",
                            if id.starts_with("shared") { "Shared Name" } else { "Library Name" }
                        )),
                        musicbrainz_artist_id: None,
                        discogs_artist_id: None,
                    },
                    image: None,
                })
                .collect()
        }),
    };
    let new = || suggest(&[]);

    let library = || PersonStanding::Library { image: None };
    for (standing, credits) in [
        (PeopleStanding::Library, vec![(picked(), library()), (held_by_id(), library())]),
        (PeopleStanding::New, vec![(named("New One"), new())]),
        (
            PeopleStanding::SomeNew { count: 2 },
            vec![(named("New One"), new()), (named("New Two"), new())],
        ),
        (
            PeopleStanding::SomeNew { count: 2 },
            vec![
                (named("library name"), suggest(&["library-artist"])),
                (named("Shared Name"), suggest(&["shared-1", "shared-2"])),
            ],
        ),
        (
            PeopleStanding::SomeNew { count: 1 },
            vec![(picked(), library()), (named("New One"), new())],
        ),
    ] {
        let album: Vec<Credited> = credits.iter().map(|(credited, _)| credited.clone()).collect();
        controls.set_album_people(&hash, &album).await.unwrap();
        let (album_field, track_field) = fields_of(&db).await;
        assert_eq!(album_field, Some(field_of(standing, credits)));
        assert_eq!(track_field, None, "the track takes its album's artists");
    }
}

/// A credit in the library carries the picture of the artist it names, and a
/// suggested artist its own; an artist without a picture carries none.
#[tokio::test]
async fn credits_and_suggestions_carry_their_artists_pictures() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    for artist in [
        artist("pictured", "Pictured Name", None, None),
        artist("plain", "Plain Name", None, None),
        artist("suggested", "Suggested Name", None, None),
    ] {
        records.insert_person(&artist).await.unwrap();
    }
    for id in ["pictured", "suggested"] {
        records
            .write_person_image(&bae_records::DbPersonImage::stored_jpeg(id), b"picture")
            .await
            .unwrap();
    }
    let (_, hash) = stored_pane_candidate(&db).await;
    let picked = |id: &str, name: &str| {
        Credited::plain(PersonAssignment::picked(ExistingPerson {
            person_id: id.to_string(),
            name: name.to_string(),
            sort_name: None,
            musicbrainz_artist_id: None,
            discogs_artist_id: None,
        }))
    };
    PaneControls::of_pane_candidate(&db)
        .set_album_people(
            &hash,
            &[
                picked("pictured", "Pictured Name"),
                picked("plain", "Plain Name"),
                Credited::plain(PersonAssignment::named("suggested name")),
            ],
        )
        .await
        .unwrap();

    let (album, _) = fields_of(&db).await;
    let credits = album.expect("the album has artists").credits;
    let images: Vec<_> = credits
        .iter()
        .map(|credit| match &credit.standing {
            PersonStanding::Library { image } => image.as_ref().map(|image| image.id.as_str()),
            PersonStanding::New { .. } => None,
        })
        .collect();
    assert_eq!(images, [Some("pictured"), None, None]);
    let PersonStanding::New { suggested: Some(suggested) } = &credits[2].standing else {
        panic!("the typed name suggests the library artist, got {:?}", credits[2].standing);
    };
    assert_eq!(
        suggested
            .iter()
            .map(|person| person.image.as_ref().map(|image| image.id.as_str()))
            .collect::<Vec<_>>(),
        [Some("suggested")]
    );
}

/// A track's own artists are a field of their own, apart from the album's.
#[tokio::test]
async fn a_track_s_own_artists_stand_apart_from_the_album_s() {
    let (db, _tmp) = empty_db(crate::TEST_SCHEMA).await;
    let (_, hash) = stored_pane_candidate(&db).await;
    let controls = PaneControls::of_pane_candidate(&db);
    controls
        .set_album_people(&hash, &[Credited::plain(PersonAssignment::named("Album Artist"))])
        .await
        .unwrap();
    let stored =
        ImportTables::new(db.clone()).load_import_candidate_pane_rows(&hash).await.unwrap();
    controls
        .edit_track(
            &hash,
            &RawTrackEdit {
                id: stored.draft.tracks[0].edit.id.clone(),
                title: stored.draft.tracks[0].edit.title.clone(),
                person_assignments: TrackPersonAssignments::Explicit(Credited::plain_list([
                    PersonAssignment::named("Guest One"),
                    PersonAssignment::named("Guest Two"),
                ])),
                file: Some(stored.draft.tracks[0].edit.file.clone()),
            },
        )
        .await
        .unwrap();

    let (album, track) = fields_of(&db).await;
    let named = |name: &str| Credited::plain(PersonAssignment::named(name));
    assert_eq!(
        album,
        Some(field_of(
            PeopleStanding::New,
            vec![(named("Album Artist"), PersonStanding::New { suggested: None })]
        ))
    );
    assert_eq!(
        track,
        Some(field_of(
            PeopleStanding::SomeNew { count: 2 },
            vec![
                (named("Guest One"), PersonStanding::New { suggested: None }),
                (named("Guest Two"), PersonStanding::New { suggested: None })
            ]
        ))
    );
}

/// A credit's JSON must say whether it suggests anyone: a credit without the
/// key is unreadable rather than read as no suggestions.
#[test]
fn a_credit_without_its_suggestions_key_is_unreadable() {
    let field = |credit: &str| {
        format!(
            r#"{{"kind":"new","count":null,"credits":[{{"credit":{{"kind":"credit","person_id":null,"name":"Artist Name","sort_name":null,"musicbrainz_artist_id":null,"discogs_artist_id":null,"credit_key":null,"credit_name":null,"credited_as":null,"join_phrase":null}},{credit}}}]}}"#
        )
    };
    assert!(artist_field_of_json(&field(r#""kind":"new","suggested":null"#)).is_ok());
    assert!(artist_field_of_json(&field(r#""kind":"new""#)).is_err());
}

/// A credit in the library names the artist it is in the library as: a library
/// credit with no artist is unreadable rather than a credit with no picture.
#[test]
fn a_library_credit_without_its_artist_is_unreadable() {
    let field = |credit: &str| {
        format!(
            r#"{{"kind":"library","count":null,"credits":[{{"credit":{{"kind":"credit","person_id":null,"name":"Artist Name","sort_name":null,"musicbrainz_artist_id":null,"discogs_artist_id":null,"credit_key":null,"credit_name":null,"credited_as":null,"join_phrase":null}},{credit}}}]}}"#
        )
    };
    assert!(artist_field_of_json(&field(
        r#""kind":"library","suggested":null,"library_person_id":"library-artist","image_version":null"#
    ))
    .is_ok());
    assert!(artist_field_of_json(&field(
        r#""kind":"library","suggested":null,"library_person_id":null,"image_version":null"#
    ))
    .is_err());
}
