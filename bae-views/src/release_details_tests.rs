//! An album's Details and a track's Credits: their credits by section, their
//! works, the tracks each row covers and the page each name opens.

use crate::album_detail::{NameLink, PersonLink};

use bae_catalogs::catalog::Catalog;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_store::test_fixtures::temp_db;
use bae_types::credit_role::{CreditRole, CreditRoleKind, CreditedAs};

const ALBUM: &str = "00000000-0000-4000-8000-000000000010";
const RELEASE: &str = "00000000-0000-4000-8000-000000000011";
/// A run of tracks as its first and last position texts.
type Run = (String, String);

const TRACKS: [&str; 8] = [
    "00000000-0000-4000-8000-000000000021",
    "00000000-0000-4000-8000-000000000022",
    "00000000-0000-4000-8000-000000000023",
    "00000000-0000-4000-8000-000000000024",
    "00000000-0000-4000-8000-000000000025",
    "00000000-0000-4000-8000-000000000026",
    "00000000-0000-4000-8000-000000000027",
    "00000000-0000-4000-8000-000000000028",
];

fn performer() -> CreditedAs {
    CreditedAs { role: CreditRole::Performer(None), qualifiers: Vec::new() }
}

fn stated(words: &str) -> CreditedAs {
    CreditedAs { role: CreditRole::Stated(words.to_string()), qualifiers: Vec::new() }
}

fn fixture() -> RecordsFixture {
    RecordsFixture::new()
        .artist("00000000-0000-4000-8000-000000000001", "Pia Player")
        .artist("00000000-0000-4000-8000-000000000002", "Pro Ducer")
        .artist("00000000-0000-4000-8000-000000000003", "Art Ranger")
        .artist("00000000-0000-4000-8000-000000000004", "Lin Writer")
        .artist("00000000-0000-4000-8000-000000000005", "Com Poser")
        .artist("00000000-0000-4000-8000-000000000006", "Sam Ple")
        .album(ALBUM, "Album Title", None, &["00000000-0000-4000-8000-000000000001"])
        .release(ALBUM, RELEASE)
        .tracks(
            RELEASE,
            &[
                (TRACKS[0], "One"),
                (TRACKS[1], "Two"),
                (TRACKS[2], "Three"),
                (TRACKS[3], "Four"),
                (TRACKS[4], "Five"),
                (TRACKS[5], "Six"),
                (TRACKS[6], "Seven"),
                (TRACKS[7], "Eight"),
            ],
        )
}

async fn next<P: Clone + PartialEq + Send + 'static>(
    live: &mut coven::ReconfigurableLiveQuery<Option<String>, P, bae_store::DbError>,
) -> P {
    live.next_inline().await.expect("the query stays open").result.expect("the query reads")
}

async fn details_of(db: &bae_store::Store) -> crate::album_detail::ReleaseDetails {
    let views = crate::LibraryViews::new(db.clone());
    let mut live = views.subscribe_release_details(Some(RELEASE.to_string()));
    let projection = next(&mut live).await;
    crate::release_details::resolve_release_details_projection(RELEASE, projection)
        .expect("the release's details")
}

fn runs(row: &crate::album_detail::DetailsCredit) -> Vec<(String, String)> {
    row.tracks.iter().map(|run| (run.first.clone(), run.last.clone())).collect()
}

/// A role sorts into Musicians, Production or Other; the rows of a section
/// keep the order of their first credit; a row names the tracks it covers
/// only when fewer than every track, as runs of consecutive tracks.
#[tokio::test]
async fn credits_sort_into_sections_and_name_the_tracks_they_cover() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let source = Catalog::MusicBrainz;
    fixture()
        .release_role(
            "00000000-0000-4000-8000-000000000041",
            RELEASE,
            "00000000-0000-4000-8000-000000000001",
            (source, performer()),
        )
        .release_role(
            "00000000-0000-4000-8000-000000000042",
            RELEASE,
            "00000000-0000-4000-8000-000000000002",
            (source, CreditedAs::of(CreditRoleKind::Producer)),
        )
        .release_role(
            "00000000-0000-4000-8000-000000000043",
            RELEASE,
            "00000000-0000-4000-8000-000000000004",
            (source, stated("Liner notes")),
        )
        .track_role(
            "00000000-0000-4000-8000-000000000044",
            TRACKS[0],
            "00000000-0000-4000-8000-000000000003",
            (source, CreditedAs::of(CreditRoleKind::Arranger)),
        )
        .track_role(
            "00000000-0000-4000-8000-000000000045",
            TRACKS[2],
            "00000000-0000-4000-8000-000000000003",
            (source, CreditedAs::of(CreditRoleKind::Arranger)),
        )
        .track_role(
            "00000000-0000-4000-8000-000000000046",
            TRACKS[6],
            "00000000-0000-4000-8000-000000000003",
            (source, CreditedAs::of(CreditRoleKind::Arranger)),
        )
        .track_role(
            "00000000-0000-4000-8000-000000000047",
            TRACKS[0],
            "00000000-0000-4000-8000-000000000006",
            (source, performer()),
        )
        .track_role(
            "00000000-0000-4000-8000-000000000048",
            TRACKS[1],
            "00000000-0000-4000-8000-000000000006",
            (source, performer()),
        )
        .track_role(
            "00000000-0000-4000-8000-000000000049",
            TRACKS[2],
            "00000000-0000-4000-8000-000000000006",
            (source, performer()),
        )
        .track_role(
            "00000000-0000-4000-8000-000000000050",
            TRACKS[3],
            "00000000-0000-4000-8000-000000000006",
            (source, performer()),
        )
        .track_role(
            "00000000-0000-4000-8000-000000000051",
            TRACKS[4],
            "00000000-0000-4000-8000-000000000006",
            (source, performer()),
        )
        .track_role(
            "00000000-0000-4000-8000-000000000052",
            TRACKS[5],
            "00000000-0000-4000-8000-000000000006",
            (source, performer()),
        )
        .track_role(
            "00000000-0000-4000-8000-000000000053",
            TRACKS[7],
            "00000000-0000-4000-8000-000000000004",
            (source, CreditedAs::of(CreditRoleKind::Mixer)),
        )
        .write(&bae_records::test_fixtures::test_records(&db))
        .await;

    let details = details_of(&db).await;
    let names = |rows: &[crate::album_detail::DetailsCredit]| -> Vec<(String, Vec<String>)> {
        rows.iter()
            .map(|row| {
                (
                    format!("{:?}", row.role.role),
                    row.people.iter().map(|person| person.name.clone()).collect(),
                )
            })
            .collect()
    };
    assert_eq!(
        names(&details.credits.musicians),
        vec![
            ("Performer(None)".to_string(), vec!["Pia Player".to_string()]),
            ("Performer(None)".to_string(), vec!["Sam Ple".to_string()]),
        ]
    );
    assert_eq!(runs(&details.credits.musicians[0]), vec![]);
    assert_eq!(runs(&details.credits.musicians[1]), vec![("1".to_string(), "6".to_string())]);
    assert_eq!(details.credits.musicians[1].tracks[0].count, 6);

    assert_eq!(
        names(&details.credits.production)
            .into_iter()
            .map(|(_, people)| people)
            .collect::<Vec<_>>(),
        vec![
            vec!["Pro Ducer".to_string()],
            vec!["Art Ranger".to_string()],
            vec!["Lin Writer".to_string()]
        ]
    );
    assert_eq!(
        runs(&details.credits.production[1]),
        vec![
            ("1".to_string(), "1".to_string()),
            ("3".to_string(), "3".to_string()),
            ("7".to_string(), "7".to_string()),
        ]
    );
    assert_eq!(runs(&details.credits.production[2]), vec![("8".to_string(), "8".to_string())]);

    assert_eq!(
        names(&details.credits.other),
        vec![("Stated(\"Liner notes\")".to_string(), vec!["Lin Writer".to_string()])]
    );
}

/// A name links to the artist's page when the artist list has the artist, to
/// the composer's page when only the composer list has them, and to nothing
/// when neither does.
#[tokio::test]
async fn a_name_links_to_the_page_the_library_has_for_it() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let source = Catalog::MusicBrainz;
    fixture()
        .release_role(
            "00000000-0000-4000-8000-000000000041",
            RELEASE,
            "00000000-0000-4000-8000-000000000001",
            (source, performer()),
        )
        .release_role(
            "00000000-0000-4000-8000-000000000042",
            RELEASE,
            "00000000-0000-4000-8000-000000000002",
            (source, CreditedAs::of(CreditRoleKind::Producer)),
        )
        .work("00000000-0000-4000-8000-000000000031", "Work Title")
        .composer("00000000-0000-4000-8000-000000000031", "00000000-0000-4000-8000-000000000005")
        .performs(TRACKS[0], "00000000-0000-4000-8000-000000000031")
        .write(&bae_records::test_fixtures::test_records(&db))
        .await;

    let details = details_of(&db).await;
    let link_of = |person: &NameLink| person.link.clone();
    assert_eq!(
        link_of(&details.credits.musicians[0].people[0]),
        Some(PersonLink::Artist("00000000-0000-4000-8000-000000000001".to_string()))
    );
    assert_eq!(link_of(&details.credits.production[0].people[0]), None);
    assert_eq!(
        details.works[0].composers,
        vec![NameLink {
            name: "Com Poser".to_string(),
            link: Some(PersonLink::Composer("00000000-0000-4000-8000-000000000005".to_string()))
        }]
    );
}

/// A work with parts lists the parts indented under it, in the work's order,
/// each with the tracks that perform it; a work every track performs names no
/// tracks.
#[tokio::test]
async fn works_list_their_parts_under_them_with_the_tracks_that_perform_each() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    fixture()
        .work("00000000-0000-4000-8000-000000000032", "Symphony")
        .work("00000000-0000-4000-8000-000000000033", "First Movement")
        .work("00000000-0000-4000-8000-000000000034", "Second Movement")
        .part("00000000-0000-4000-8000-000000000032", "00000000-0000-4000-8000-000000000033")
        .part("00000000-0000-4000-8000-000000000032", "00000000-0000-4000-8000-000000000034")
        .composer("00000000-0000-4000-8000-000000000032", "00000000-0000-4000-8000-000000000005")
        .performs(TRACKS[0], "00000000-0000-4000-8000-000000000033")
        .performs(TRACKS[1], "00000000-0000-4000-8000-000000000034")
        .performs(TRACKS[2], "00000000-0000-4000-8000-000000000034")
        .write(&bae_records::test_fixtures::test_records(&db))
        .await;

    let details = details_of(&db).await;
    let rows: Vec<(String, u32, Vec<Run>)> = details
        .works
        .iter()
        .map(|work| {
            (
                work.title.clone(),
                work.depth,
                work.tracks.iter().map(|run| (run.first.clone(), run.last.clone())).collect(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        vec![
            ("Symphony".to_string(), 0, vec![]),
            ("First Movement".to_string(), 1, vec![("1".to_string(), "1".to_string())]),
            ("Second Movement".to_string(), 1, vec![("2".to_string(), "3".to_string())]),
        ]
    );
    assert_eq!(details.works[0].composers[0].name, "Com Poser");
}

/// A track's credits are its work with the work's composers, then the
/// Musicians and Production credits that cover it: the release's, its own
/// and its work's, with no Other section and no tracks.
#[tokio::test]
async fn a_tracks_credits_list_its_works_then_the_credits_that_cover_it() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let source = Catalog::MusicBrainz;
    fixture()
        .release_role(
            "00000000-0000-4000-8000-000000000041",
            RELEASE,
            "00000000-0000-4000-8000-000000000002",
            (source, CreditedAs::of(CreditRoleKind::Producer)),
        )
        .release_role(
            "00000000-0000-4000-8000-000000000042",
            RELEASE,
            "00000000-0000-4000-8000-000000000004",
            (source, stated("Liner notes")),
        )
        .track_role(
            "00000000-0000-4000-8000-000000000043",
            TRACKS[1],
            "00000000-0000-4000-8000-000000000006",
            (source, performer()),
        )
        .track_role(
            "00000000-0000-4000-8000-000000000044",
            TRACKS[2],
            "00000000-0000-4000-8000-000000000001",
            (source, performer()),
        )
        .work("00000000-0000-4000-8000-000000000031", "Work Title")
        .composer("00000000-0000-4000-8000-000000000031", "00000000-0000-4000-8000-000000000005")
        .work_credit(
            "00000000-0000-4000-8000-000000000031",
            "00000000-0000-4000-8000-000000000003",
            CreditedAs::of(CreditRoleKind::Arranger),
        )
        .performs(TRACKS[1], "00000000-0000-4000-8000-000000000031")
        .write(&bae_records::test_fixtures::test_records(&db))
        .await;

    let views = crate::LibraryViews::new(db.clone());
    let mut live = views.subscribe_track_credits(Some(TRACKS[1].to_string()));
    let projection = next(&mut live).await;
    let credits = crate::release_details::resolve_track_credits_projection(projection)
        .expect("the track's credits");

    assert_eq!(credits.title, "Two");
    assert_eq!(credits.works.len(), 1);
    assert_eq!(credits.works[0].title, "Work Title");
    assert_eq!(credits.works[0].composers[0].name, "Com Poser");
    let people = |rows: &[crate::album_detail::DetailsCredit]| -> Vec<String> {
        rows.iter().flat_map(|row| row.people.iter().map(|p| p.name.clone())).collect()
    };
    assert_eq!(people(&credits.musicians), vec!["Sam Ple"]);
    assert_eq!(people(&credits.production), vec!["Pro Ducer", "Art Ranger"]);
    assert!(credits.musicians.iter().chain(&credits.production).all(|row| row.tracks.is_empty()));
}

/// A release or a track the library does not hold has no Details or Credits.
#[tokio::test]
async fn a_missing_release_or_track_has_no_details() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    fixture().write(&bae_records::test_fixtures::test_records(&db)).await;
    let views = crate::LibraryViews::new(db.clone());
    let projection = next(&mut views.subscribe_release_details(Some("nope".to_string()))).await;
    assert!(
        crate::release_details::resolve_release_details_projection("nope", projection).is_none()
    );
    let projection = next(&mut views.subscribe_track_credits(Some("nope".to_string()))).await;
    assert!(crate::release_details::resolve_track_credits_projection(projection).is_none());
}
