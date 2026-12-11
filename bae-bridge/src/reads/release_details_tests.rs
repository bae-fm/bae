//! An album's Details and a track's Credits: the sections that have rows, the
//! facts that have values, the tracks each row covers and the page each name
//! opens.

use super::{subscribe_release_details, subscribe_track_credits};
use crate::types::{
    BridgeCoveredTracks, BridgeCreditsSection, BridgeDetailsCredit, BridgeDetailsWork,
    BridgeNameLink, BridgePersonLink, BridgeReleaseDetails, BridgeReleaseFact,
    BridgeReleaseSection, BridgeWorksHeading,
};
use bae_catalogs::catalog::Catalog;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_store::test_fixtures::temp_db;
use bae_types::credit_role::{CreditRole, CreditRoleKind, CreditedAs};
use bae_types::pressing::{MediaCount, Medium, ReleaseArea, ReleaseLabel, ReleaseStatus};

fn id(number: u32) -> String {
    format!("00000000-0000-4000-8000-{number:012}")
}

fn album() -> String {
    id(10)
}

fn release() -> String {
    id(11)
}

fn track(number: u32) -> String {
    id(20 + number)
}

fn performer() -> CreditedAs {
    CreditedAs { role: CreditRole::Performer(None), qualifiers: Vec::new() }
}

fn stated(words: &str) -> CreditedAs {
    CreditedAs { role: CreditRole::Stated(words.to_string()), qualifiers: Vec::new() }
}

const PIA: u32 = 1;
const PRO: u32 = 2;
const ART: u32 = 3;
const LIN: u32 = 4;
const COM: u32 = 5;
const SAM: u32 = 6;

fn fixture() -> RecordsFixture {
    let titles = ["One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight"];
    let tracks: Vec<(String, &str)> =
        titles.iter().zip(1..).map(|(title, number)| (track(number), *title)).collect();
    let tracks: Vec<(&str, &str)> =
        tracks.iter().map(|(id, title)| (id.as_str(), *title)).collect();
    RecordsFixture::new()
        .artist(&id(PIA), "Pia Player")
        .artist(&id(PRO), "Pro Ducer")
        .artist(&id(ART), "Art Ranger")
        .artist(&id(LIN), "Lin Writer")
        .artist(&id(COM), "Com Poser")
        .artist(&id(SAM), "Sam Ple")
        .album(&album(), "Album Title", Some(1992), &[&id(PIA)])
        .release(&album(), &release())
        .tracks(&release(), &tracks)
}

/// The first and last position text of each run of a row's tracks.
type Runs = Vec<(String, String)>;

/// The runs of the tracks a row covers, one track a run of its own.
fn runs_in(tracks: &BridgeCoveredTracks) -> Runs {
    match tracks {
        BridgeCoveredTracks::One { position } => vec![(position.clone(), position.clone())],
        BridgeCoveredTracks::Runs { runs } => {
            runs.iter().map(|run| (run.first.clone(), run.last.clone())).collect()
        }
    }
}

async fn next<P: Clone + PartialEq + Send + 'static>(
    live: &mut coven::ReconfigurableLiveQuery<Option<String>, P, bae_store::DbError>,
) -> P {
    live.next_inline().await.expect("the query stays open").result.expect("the query reads")
}

async fn details_of(db: &bae_store::Store) -> BridgeReleaseDetails {
    next(&mut subscribe_release_details(db, Some(release()))).await.expect("the release")
}

fn runs_of(credit: &BridgeDetailsCredit) -> Option<Runs> {
    credit.tracks.as_ref().map(runs_in)
}

fn names_of(credit: &BridgeDetailsCredit) -> Vec<String> {
    credit.people.iter().map(|person| person.name.clone()).collect()
}

fn run(first: &str, last: &str) -> (String, String) {
    (first.to_string(), last.to_string())
}

/// The sections of `details`' credits as a heading and the rows' people.
fn credit_section_names(sections: &[BridgeCreditsSection]) -> Vec<(&'static str, Vec<String>)> {
    sections
        .iter()
        .map(|section| match section {
            BridgeCreditsSection::Musicians { credits } => {
                ("musicians", credits.iter().flat_map(names_of).collect())
            }
            BridgeCreditsSection::Works { works, .. } => {
                ("works", works.iter().map(|work| work.title.clone()).collect())
            }
            BridgeCreditsSection::Production { credits } => {
                ("production", credits.iter().flat_map(names_of).collect())
            }
            BridgeCreditsSection::Other { credits } => {
                ("other", credits.iter().flat_map(names_of).collect())
            }
        })
        .collect()
}

/// A role sorts into Musicians, Production or Other; a section with no row is
/// left out; the rows of a section keep the order of their first credit; a
/// row names the tracks it covers only when fewer than every track, as runs
/// of consecutive tracks.
#[tokio::test]
async fn credits_sort_into_the_sections_that_have_rows_and_name_the_tracks_they_cover() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let source = Catalog::MusicBrainz;
    let arranger = CreditedAs::of(CreditRoleKind::Arranger);
    let mut library = fixture()
        .release_role(&id(41), &release(), &id(PIA), (source, performer()))
        .release_role(
            &id(42),
            &release(),
            &id(PRO),
            (source, CreditedAs::of(CreditRoleKind::Producer)),
        )
        .release_role(&id(43), &release(), &id(LIN), (source, stated("Liner notes")))
        .track_role(&id(44), &track(1), &id(ART), (source, arranger.clone()))
        .track_role(&id(45), &track(3), &id(ART), (source, arranger.clone()))
        .track_role(&id(46), &track(7), &id(ART), (source, arranger));
    for number in 1..=6 {
        library =
            library.track_role(&id(50 + number), &track(number), &id(SAM), (source, performer()));
    }
    library.write(&bae_records::test_fixtures::test_records(&db)).await;

    let details = details_of(&db).await;
    assert_eq!(
        credit_section_names(&details.credit_sections),
        vec![
            ("musicians", vec!["Pia Player".to_string(), "Sam Ple".to_string()]),
            ("production", vec!["Pro Ducer".to_string(), "Art Ranger".to_string()]),
            ("other", vec!["Lin Writer".to_string()]),
        ]
    );
    let BridgeCreditsSection::Musicians { credits: musicians } = &details.credit_sections[0] else {
        panic!("the first section is Musicians");
    };
    assert_eq!(runs_of(&musicians[0]), None);
    assert_eq!(runs_of(&musicians[1]), Some(vec![run("1", "6")]));
    let Some(BridgeCoveredTracks::Runs { runs }) = &musicians[1].tracks else {
        panic!("six tracks are several tracks");
    };
    assert_eq!(runs[0].count, 6);
    let BridgeCreditsSection::Production { credits: production } = &details.credit_sections[1]
    else {
        panic!("the second section is Production");
    };
    assert_eq!(runs_of(&production[0]), None);
    assert_eq!(runs_of(&production[1]), Some(vec![run("1", "1"), run("3", "3"), run("7", "7")]));
}

/// A name links to the artist's page, or to the composer's page when only the
/// composer list has the person.
#[tokio::test]
async fn every_name_links_to_a_page() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let source = Catalog::MusicBrainz;
    fixture()
        .release_role(&id(41), &release(), &id(PIA), (source, performer()))
        .release_role(
            &id(42),
            &release(),
            &id(PRO),
            (source, CreditedAs::of(CreditRoleKind::Producer)),
        )
        .work(&id(31), "Work Title")
        .composer(&id(31), &id(COM))
        .performs(&track(1), &id(31))
        .write(&bae_records::test_fixtures::test_records(&db))
        .await;

    let details = details_of(&db).await;
    let BridgeCreditsSection::Musicians { credits: musicians } = &details.credit_sections[0] else {
        panic!("the first section is Musicians");
    };
    assert_eq!(musicians[0].people[0].link, BridgePersonLink::Artist { id: id(PIA) });
    let BridgeCreditsSection::Production { credits: production } = &details.credit_sections[2]
    else {
        panic!("the third section is Production");
    };
    assert_eq!(production[0].people[0].link, BridgePersonLink::Artist { id: id(PRO) });
    let BridgeCreditsSection::Works { works, .. } = &details.credit_sections[1] else {
        panic!("the second section is Works");
    };
    assert_eq!(
        works[0].composers.as_ref().unwrap().people,
        vec![BridgeNameLink {
            name: "Com Poser".to_string(),
            link: BridgePersonLink::Composer { id: id(COM) },
            picture: None,
        }]
    );
}

/// A work with parts lists the parts indented under it, in the work's order,
/// each with the tracks that perform it; a work every track performs, or one
/// with no composer, has no tracks or composers to name.
#[tokio::test]
async fn works_list_their_parts_under_them_with_the_tracks_that_perform_each() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    fixture()
        .work(&id(32), "Symphony")
        .work(&id(33), "First Movement")
        .work(&id(34), "Second Movement")
        .part(&id(32), &id(33))
        .part(&id(32), &id(34))
        .composer(&id(32), &id(COM))
        .performs(&track(1), &id(33))
        .performs(&track(2), &id(34))
        .performs(&track(3), &id(34))
        .write(&bae_records::test_fixtures::test_records(&db))
        .await;

    let details = details_of(&db).await;
    let [BridgeCreditsSection::Works { heading, works }] = details.credit_sections.as_slice()
    else {
        panic!("only Works has rows: {:?}", details.credit_sections);
    };
    assert_eq!(*heading, BridgeWorksHeading::Works);
    let rows: Vec<(String, u32, Option<Runs>, bool)> = works
        .iter()
        .map(|work: &BridgeDetailsWork| {
            (
                work.title.clone(),
                work.depth,
                work.tracks.as_ref().map(runs_in),
                work.composers.is_some(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        vec![
            ("Symphony".to_string(), 0, None, true),
            ("First Movement".to_string(), 1, Some(vec![run("1", "1")]), false),
            ("Second Movement".to_string(), 1, Some(vec![run("2", "3")]), false),
        ]
    );
    let pages: Vec<&str> = works.iter().map(|work| work.page_work_id.as_str()).collect();
    assert_eq!(pages, [id(32).as_str(), id(32).as_str(), id(32).as_str()]);
}

/// A track's credits are its works, then the Musicians and Production credits
/// that cover it: the release's, its own and its works'. Only a section with
/// rows is there, no Other credit is, and one work is headed *Work*.
#[tokio::test]
async fn a_tracks_credits_list_its_works_then_the_credits_that_cover_it() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let source = Catalog::MusicBrainz;
    fixture()
        .release_role(
            &id(41),
            &release(),
            &id(PRO),
            (source, CreditedAs::of(CreditRoleKind::Producer)),
        )
        .release_role(&id(42), &release(), &id(LIN), (source, stated("Liner notes")))
        .track_role(&id(43), &track(2), &id(SAM), (source, performer()))
        .track_role(&id(44), &track(3), &id(PIA), (source, performer()))
        .work(&id(31), "Work Title")
        .composer(&id(31), &id(COM))
        .work_credit(&id(31), &id(ART), CreditedAs::of(CreditRoleKind::Arranger))
        .performs(&track(2), &id(31))
        .write(&bae_records::test_fixtures::test_records(&db))
        .await;

    let mut live = subscribe_track_credits(&db, Some(track(2)));
    let credits = next(&mut live).await.expect("the track's credits");

    assert_eq!(credits.title, "Two");
    assert_eq!(credits.position_text, "2");
    assert_eq!(
        credit_section_names(&credits.sections),
        vec![
            ("works", vec!["Work Title".to_string()]),
            ("musicians", vec!["Sam Ple".to_string()]),
            ("production", vec!["Pro Ducer".to_string(), "Art Ranger".to_string()]),
        ]
    );
    let BridgeCreditsSection::Works { heading, works } = &credits.sections[0] else {
        panic!("the first section is Works");
    };
    assert_eq!(*heading, BridgeWorksHeading::Work);
    assert_eq!(works[0].composers.as_ref().unwrap().people[0].name, "Com Poser");
    assert!(works[0].tracks.is_none());
}

/// A track that performs two works heads them *Works*; a track with no work
/// and no credit has no section.
#[tokio::test]
async fn a_tracks_works_are_headed_by_their_count() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    fixture()
        .work(&id(31), "First Work")
        .work(&id(32), "Second Work")
        .performs(&track(1), &id(31))
        .performs(&track(1), &id(32))
        .write(&bae_records::test_fixtures::test_records(&db))
        .await;

    let one = next(&mut subscribe_track_credits(&db, Some(track(1)))).await.unwrap();
    let BridgeCreditsSection::Works { heading, works } = &one.sections[0] else {
        panic!("the first section is Works");
    };
    assert_eq!((*heading, works.len()), (BridgeWorksHeading::Works, 2));
    let none = next(&mut subscribe_track_credits(&db, Some(track(2)))).await.unwrap();
    assert!(none.sections.is_empty());
}

/// A track's Credits name the track's position as its release's tracks do:
/// a track on a record's side is lettered among the sides of all its
/// release's records, and a track on a CD is only numbered.
#[tokio::test]
async fn a_tracks_credits_name_its_position_on_its_release() {
    use bae_types::mediums::ReleaseMedium;
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let medium = |position: u16, carrier, sides: u8| {
        let mut row = bae_records::DbReleaseMedium::new_test(&release());
        row.id = format!("{}-medium-{position}", release());
        row.position = std::num::NonZeroU16::new(position).unwrap();
        row.medium = ReleaseMedium {
            carrier: Some(carrier),
            sides: std::num::NonZeroU8::new(sides).unwrap(),
        };
        row
    };
    fixture()
        .edit(|rows| {
            rows.mediums = vec![medium(1, Medium::Cd, 1), medium(2, Medium::Vinyl, 2)];
            // (medium position, side, number on the side)
            let places = [(1, 1, 1), (1, 1, 2), (2, 1, 1), (2, 2, 1)];
            for (track, (position, side, number)) in rows.tracks.iter_mut().zip(places) {
                track.medium_id = format!("{}-medium-{position}", release());
                track.side = std::num::NonZeroU8::new(side).unwrap();
                track.track_number = std::num::NonZeroU32::new(number).unwrap();
            }
            rows.tracks.truncate(4);
        })
        .write(&bae_records::test_fixtures::test_records(&db))
        .await;

    let mut labels = Vec::new();
    for number in 1..=4 {
        let credits = next(&mut subscribe_track_credits(&db, Some(track(number)))).await;
        labels.push(credits.expect("the track's credits").position_text);
    }
    assert_eq!(labels, ["1", "2", "A1", "B1"]);
}

/// The title, the artist and the facts come from the Details read: the album's
/// title and artist line; the year shown is the release's own, else the
/// album's; and each fact is there only when the release states it.
#[tokio::test]
async fn the_header_and_the_facts_that_have_values_come_from_the_read() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    fixture()
        .edit(|rows| {
            let pressing = &mut rows.releases[0].pressing;
            pressing.typed.year = Some(2001);
            pressing.typed.labels = vec![
                ReleaseLabel::of(Some("Label One"), Some("CAT-1")),
                ReleaseLabel::of(Some("Label Two"), Some("CAT-1")),
            ];
            pressing.facts.area = Some(ReleaseArea::Country(
                bae_types::pressing::Country::from_code("US").expect("a country code"),
            ));
            pressing.facts.media = vec![MediaCount { medium: Medium::Cd, count: 1 }];
            pressing.facts.status = Some(ReleaseStatus::Official);
        })
        .write(&bae_records::test_fixtures::test_records(&db))
        .await;

    let details = details_of(&db).await;
    assert_eq!(details.title, "Album Title");
    let names: Vec<&str> =
        details.artist_line.names.iter().map(|credited| credited.name.as_str()).collect();
    assert_eq!(names, vec!["Pia Player"]);
    assert_eq!(
        details.artist_line.names.iter().map(|credited| credited.link.clone()).collect::<Vec<_>>(),
        vec![Some(BridgePersonLink::Artist { id: id(PIA) })]
    );
    let [BridgeReleaseSection::Release { facts }] = details.release_sections.as_slice() else {
        panic!("only Release has rows: {:?}", details.release_sections);
    };
    let kinds: Vec<&str> = facts
        .iter()
        .map(|fact| match fact {
            BridgeReleaseFact::Label { .. } => "label",
            BridgeReleaseFact::CatalogNumber { .. } => "catalog number",
            BridgeReleaseFact::Country { .. } => "country",
            BridgeReleaseFact::Released { .. } => "released",
            BridgeReleaseFact::Medium { .. } => "medium",
            BridgeReleaseFact::Length { .. } => "length",
            BridgeReleaseFact::Audio { .. } => "audio",
        })
        .collect();
    assert_eq!(kinds, vec!["label", "catalog number", "country", "released", "medium", "length"]);
    assert_eq!(line_texts(&facts[0]), ["Label One", "Label Two"]);
    assert_eq!(line_texts(&facts[1]), ["CAT-1"]);
    assert!(matches!(facts[3], BridgeReleaseFact::Released { year: 2001 }));
}

/// The words of a fact that is a line of names.
fn line_texts(fact: &BridgeReleaseFact) -> Vec<String> {
    let (BridgeReleaseFact::Label { line } | BridgeReleaseFact::CatalogNumber { line }) = fact
    else {
        panic!("{fact:?} is no line of names");
    };
    line.terms
        .iter()
        .map(|term| match term {
            crate::types::BridgeFactTerm::Worded {
                label: crate::types::BridgeTermLabel::Verbatim { text },
            } => text.clone(),
            other => panic!("{other:?} is no name"),
        })
        .collect()
}

/// A release that states nothing shows the album's year, and no Release,
/// Catalogs section beyond what it has.
#[tokio::test]
async fn a_release_that_states_no_year_shows_the_albums() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    fixture().write(&bae_records::test_fixtures::test_records(&db)).await;

    let details = details_of(&db).await;
    let [BridgeReleaseSection::Release { facts }] = details.release_sections.as_slice() else {
        panic!("only Release has rows: {:?}", details.release_sections);
    };
    assert!(facts.iter().any(|fact| matches!(fact, BridgeReleaseFact::Released { year: 1992 })));
    assert!(!facts.iter().any(|fact| matches!(
        fact,
        BridgeReleaseFact::Label { .. }
            | BridgeReleaseFact::CatalogNumber { .. }
            | BridgeReleaseFact::Country { .. }
            | BridgeReleaseFact::Medium { .. }
            | BridgeReleaseFact::Audio { .. }
    )));
    assert!(details.credit_sections.is_empty());
}

/// A release or a track the library does not hold has no Details or Credits.
#[tokio::test]
async fn a_missing_release_or_track_has_no_details() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    fixture().write(&bae_records::test_fixtures::test_records(&db)).await;
    assert!(next(&mut subscribe_release_details(&db, Some("nope".to_string()))).await.is_none());
    assert!(next(&mut subscribe_track_credits(&db, Some("nope".to_string()))).await.is_none());
}

/// Details carry the release's own cover, and none for a release without one.
#[tokio::test]
async fn details_carry_the_releases_own_cover() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    fixture().write(&records).await;
    assert_eq!(details_of(&db).await.cover, None);

    let version =
        bae_records::test_fixtures::write_cover(&records, &release(), "release cover bytes").await;
    let cover = details_of(&db).await.cover.expect("the release's cover");
    assert_eq!((cover.id, cover.version), (release(), version));
}

/// A name carries the main picture of the artist it names.
#[tokio::test]
async fn a_name_carries_the_artists_main_picture() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    fixture()
        .release_role(&id(41), &release(), &id(PIA), (Catalog::MusicBrainz, performer()))
        .write(&records)
        .await;
    let musician = |details: &BridgeReleaseDetails| {
        let BridgeCreditsSection::Musicians { credits } = &details.credit_sections[0] else {
            panic!("the first section is Musicians");
        };
        credits[0].people[0].clone()
    };
    assert_eq!(musician(&details_of(&db).await).picture, None);

    let version = bae_records::test_fixtures::live_query::write_person_image(
        &records,
        &id(PIA),
        "artist image bytes",
    )
    .await;
    let picture = musician(&details_of(&db).await).picture.expect("the artist's picture");
    assert_eq!((picture.id, picture.version), (id(PIA), version));
}

/// The head says what the release states, and has no line for a line it
/// states no value of.
#[tokio::test]
async fn the_head_has_a_line_only_when_the_release_states_a_value_of_it() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    fixture().write(&bae_records::test_fixtures::test_records(&db)).await;
    let head = details_of(&db).await.head;
    assert_eq!(head.year, Some(1992));
    assert!(head.edition.is_none() && head.audio.is_none());
    assert!(head.catalogs.is_empty());
}

/// The edition line starts with the release's own year when it is not the
/// album's year.
#[tokio::test]
async fn the_edition_line_has_the_releases_own_year_when_it_is_not_the_albums() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    fixture()
        .edit(|rows| rows.releases[0].pressing.typed.year = Some(2001))
        .write(&bae_records::test_fixtures::test_records(&db))
        .await;
    assert_eq!(details_of(&db).await.head.edition_year, Some(2001));
}

/// The edition line leaves out a year that is the album's.
#[tokio::test]
async fn the_edition_line_leaves_out_a_year_that_is_the_albums() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    fixture()
        .edit(|rows| rows.releases[0].pressing.typed.year = Some(1992))
        .write(&bae_records::test_fixtures::test_records(&db))
        .await;
    assert_eq!(details_of(&db).await.head.edition_year, None);
}

/// A credit row draws the picture of the first of its people who has one.
#[tokio::test]
async fn a_credit_carries_the_picture_of_its_first_person_who_has_one() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    fixture()
        .release_role(&id(41), &release(), &id(PIA), (Catalog::MusicBrainz, performer()))
        .write(&records)
        .await;
    let credit = |details: &BridgeReleaseDetails| {
        let BridgeCreditsSection::Musicians { credits } = &details.credit_sections[0] else {
            panic!("the first section is Musicians");
        };
        credits[0].clone()
    };
    assert_eq!(credit(&details_of(&db).await).picture, None);

    let version = bae_records::test_fixtures::live_query::write_person_image(
        &records,
        &id(PIA),
        "artist image bytes",
    )
    .await;
    let picture = credit(&details_of(&db).await).picture.expect("the person's picture");
    assert_eq!((picture.id, picture.version), (id(PIA), version));
}

const MANY_CREDITS_ALBUM: &str = "c9e3a7f4-5d61-4e8a-9f20-000000000001";
const MANY_CREDITS_RELEASE: &str = "c9e3a7f4-5d61-4e8a-9f20-000000000002";

fn long_id(kind: u32, number: u32) -> String {
    format!("c9e3a7f4-5d61-4e8a-9f20-{kind:04}{number:08}")
}

/// A release of `count` tracks, each with its own audio file, a performer of
/// its own and a work of its own.
async fn long_release(count: u32) -> (bae_store::Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
    let tracks: Vec<(String, String)> =
        (0..count).map(|number| (long_id(1, number), format!("Track Title {number}"))).collect();
    let titled: Vec<(&str, &str)> =
        tracks.iter().map(|(id, title)| (id.as_str(), title.as_str())).collect();
    let mut fixture = RecordsFixture::new();
    for number in 0..count {
        fixture = fixture.artist(&long_id(2, number), &format!("Performer Name {number}"));
    }
    fixture = fixture
        .album(MANY_CREDITS_ALBUM, "Album Title", None, &[&long_id(2, 0)])
        .release(MANY_CREDITS_ALBUM, MANY_CREDITS_RELEASE)
        .tracks(MANY_CREDITS_RELEASE, &titled);
    for number in 0..count {
        let track = long_id(1, number);
        let work = long_id(3, number);
        fixture = fixture
            .track_role(
                &long_id(4, number),
                &track,
                &long_id(2, number),
                (
                    bae_catalogs::catalog::Catalog::MusicBrainz,
                    CreditedAs::of(CreditRoleKind::Arranger),
                ),
            )
            .work(&work, &format!("Work Title {number}"))
            .performs(&track, &work);
    }
    let records = bae_records::test_fixtures::test_records(&db);
    fixture.write(&records).await;
    for (track, _) in &tracks {
        bae_records::test_fixtures::audio::store_audio(
            &records,
            &tmp,
            MANY_CREDITS_RELEASE,
            track,
            false,
        )
        .await;
    }
    (db, tmp)
}

/// Reading the Details of a long release takes work in proportion to its
/// tracks and files. The bound is a few times the steps the read takes on 40
/// tracks, and far under what a read that goes over every file or credit once
/// for each of them takes.
#[tokio::test]
async fn a_long_releases_details_read_in_proportion_to_its_length() {
    let (db, _tmp) = long_release(40).await;
    let work = db.track_work_for_test().await.unwrap();

    work.take();
    let mut details = subscribe_release_details(&db, Some(MANY_CREDITS_RELEASE.to_string()));
    next(&mut details).await.expect("the release");
    let steps = work.take().app_read_steps;

    assert!(steps < 250_000, "Details took {steps} steps");
}
