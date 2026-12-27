//! A band's members: stored with what they play, replaced as a whole, kept
//! as artists while a membership names them, and shown through merges.

use super::*;
use crate::test_fixtures::library::RecordsFixture;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::person_fill::{FilledMemberships, PersonFill};

const BAND: &str = "1a000000-0000-4000-8000-000000000001";
const OTHER_BAND: &str = "2b000000-0000-4000-8000-000000000002";

async fn library() -> (Records, bae_util::test_files::TestFolder) {
    let (db, temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    RecordsFixture::new()
        .artist(BAND, "Band Name")
        .artist(OTHER_BAND, "Other Band")
        .write(&records)
        .await;
    (records, temp)
}

/// A credit as MusicBrainz names an artist: by an id, which is what finds the
/// same artist again (a credit with no catalog id is always a new artist).
fn credit(name: &str) -> DbPerson {
    DbPerson {
        musicbrainz_artist_id: Some(format!("mb-{}", name.to_lowercase().replace(' ', "-"))),
        ..crate::test_fixtures::credit(name)
    }
}

fn member(name: &str, instruments: &[&str]) -> CatalogMembership {
    CatalogMembership {
        catalog: LookupCatalog::MusicBrainz,
        id: credit(name).musicbrainz_artist_id.expect("a credit with a MusicBrainz id"),
        name: name.to_string(),
        instruments: instruments.iter().map(|instrument| instrument.to_string()).collect(),
    }
}

async fn people(records: &Records) -> i64 {
    records.store.read_row(PeopleCountParams {}).await.unwrap().people
}

/// Store `members` as the members of the band `band`, as its fill does.
async fn set_band_members(records: &Records, band: &str, members: Vec<CatalogMembership>) {
    let memberships = FilledMemberships { members: Some(members), bands: None };
    let fill = PersonFill { memberships: Some(memberships), ..PersonFill::default() };
    records.fill_person_for_test(band, fill).await;
}

/// Store `bands` as the bands of the member `member`, as its fill does.
async fn set_member_bands(records: &Records, member: &str, bands: Vec<CatalogMembership>) {
    let memberships = FilledMemberships { members: None, bands: Some(bands) };
    let fill = PersonFill { memberships: Some(memberships), ..PersonFill::default() };
    records.fill_person_for_test(member, fill).await;
}

async fn entries(records: &Records, artist: &str, as_band: bool) -> Vec<(String, Vec<String>)> {
    records
        .store
        .read_rows(EntriesOfParams { artist: artist.to_string(), as_band })
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.name, row.entry.into_instruments().unwrap()))
        .collect()
}

/// Each entry's name, and whether Discogs named the membership.
async fn from_discogs(records: &Records, artist: &str) -> Vec<(String, bool)> {
    records
        .store
        .read_rows(EntriesOfParams { artist: artist.to_string(), as_band: true })
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.name, row.entry.entry_from_discogs))
        .collect()
}

#[tokio::test]
async fn a_membership_keeps_the_catalog_of_the_lookup_that_wrote_it_last() {
    let (records, _temp) = library().await;
    let both = DbPerson { discogs_artist_id: Some("11".to_string()), ..credit("Both Catalogs") };
    records.find_or_create_people(&[both]).await.unwrap();
    let from_musicbrainz = member("Both Catalogs", &[]);
    let from_discogs_catalog = CatalogMembership {
        catalog: LookupCatalog::Discogs,
        id: "11".to_string(),
        name: "Both Catalogs".to_string(),
        instruments: vec![],
    };
    set_band_members(&records, BAND, vec![from_musicbrainz]).await;
    assert_eq!(from_discogs(&records, BAND).await, [("Both Catalogs".to_string(), false)]);
    set_band_members(&records, BAND, vec![from_discogs_catalog]).await;
    assert_eq!(from_discogs(&records, BAND).await, [("Both Catalogs".to_string(), true)]);
}

fn named(name: &str, instruments: &[&str]) -> (String, Vec<String>) {
    (name.to_string(), instruments.iter().map(|instrument| instrument.to_string()).collect())
}

#[tokio::test]
async fn a_band_shows_its_members_and_a_member_shows_its_bands() {
    let (records, _temp) = library().await;
    set_band_members(
        &records,
        BAND,
        vec![member("Zed Member", &["bass", " bass ", ""]), member("Amy Member", &[])],
    )
    .await;
    assert_eq!(
        entries(&records, BAND, true).await,
        [named("Amy Member", &[]), named("Zed Member", &["bass"])]
    );
    let zed = records.find_or_create_people(&[credit("Zed Member")]).await.unwrap().remove(0);
    assert_eq!(entries(&records, &zed, false).await, [named("Band Name", &["bass"])]);
    assert_eq!(entries(&records, &zed, true).await, []);
}

#[tokio::test]
async fn a_member_with_no_other_credit_is_an_artist_while_a_membership_names_them() {
    let (records, _temp) = library().await;
    set_band_members(&records, BAND, vec![member("Kept Member", &["drums"])]).await;
    let kept = records.find_or_create_people(&[credit("Kept Member")]).await.unwrap().remove(0);
    let held = |id: String| super::super::emptied::PersonIdHeldParams { id };
    assert!(records.store.read_row(held(kept.clone())).await.unwrap().held);
    set_band_members(&records, BAND, vec![]).await;
    assert!(!records.store.read_row(held(kept)).await.unwrap().held);
    assert_eq!(entries(&records, BAND, true).await, []);
}

#[tokio::test]
async fn storing_members_replaces_the_ones_stored_before() {
    let (records, _temp) = library().await;
    set_band_members(
        &records,
        BAND,
        vec![member("Old Member", &["flute"]), member("Stays", &["oboe"])],
    )
    .await;
    set_band_members(
        &records,
        BAND,
        vec![member("Stays", &["oboe", "cor anglais"]), member("New", &[])],
    )
    .await;
    assert_eq!(
        entries(&records, BAND, true).await,
        [named("New", &[]), named("Stays", &["cor anglais", "oboe"])]
    );
    let old = records.find_or_create_people(&[credit("Old Member")]).await.unwrap().remove(0);
    assert_eq!(entries(&records, &old, false).await, []);
}

#[tokio::test]
async fn a_member_of_two_bands_stays_when_one_replaces_its_members() {
    let (records, _temp) = library().await;
    set_band_members(&records, BAND, vec![member("Both", &["piano"])]).await;
    let both = records.find_or_create_people(&[credit("Both")]).await.unwrap().remove(0);
    set_band_members(&records, OTHER_BAND, vec![member("Both", &["organ"])]).await;
    assert_eq!(
        entries(&records, &both, false).await,
        [named("Band Name", &["piano"]), named("Other Band", &["organ"])]
    );
    set_band_members(&records, BAND, vec![]).await;
    assert_eq!(entries(&records, &both, false).await, [named("Other Band", &["organ"])]);
    assert_eq!(entries(&records, OTHER_BAND, true).await, [named("Both", &["organ"])]);
}

#[tokio::test]
async fn a_member_stores_its_bands() {
    let (records, _temp) = library().await;
    set_band_members(&records, BAND, vec![member("Solo", &["piano"])]).await;
    let solo = records.find_or_create_people(&[credit("Solo")]).await.unwrap().remove(0);
    set_member_bands(&records, &solo, vec![member("Third Band", &["organ"])]).await;
    let band = records.find_or_create_people(&[credit("Third Band")]).await.unwrap().remove(0);
    assert_eq!(entries(&records, &solo, false).await, [named("Third Band", &["organ"])]);
    assert_eq!(entries(&records, &band, true).await, [named("Solo", &["organ"])]);
    assert_eq!(entries(&records, BAND, true).await, []);
}

#[tokio::test]
async fn an_artist_named_as_its_own_member_is_no_member() {
    let (records, _temp) = library().await;
    let band = records.find_or_create_people(&[credit("Self Band")]).await.unwrap().remove(0);
    set_band_members(&records, &band, vec![member("Self Band", &["voice"])]).await;
    assert_eq!(entries(&records, &band, true).await, []);
}

#[tokio::test]
async fn memberships_of_merged_artists_show_as_one_with_both_their_instruments() {
    let (records, _temp) = library().await;
    set_band_members(
        &records,
        BAND,
        vec![member("First Name", &["guitar"]), member("Second Name", &["voice", "guitar"])],
    )
    .await;
    let ids = records
        .find_or_create_people(&[credit("First Name"), credit("Second Name")])
        .await
        .unwrap();
    assert_eq!(entries(&records, BAND, true).await.len(), 2);
    records.merge_people(&ids[0], &ids[1], super::person_edits::KeptName::This).await.unwrap();
    assert_eq!(entries(&records, BAND, true).await, [named("First Name", &["guitar", "voice"])]);
    let survivor = ids.iter().min().unwrap();
    assert_eq!(
        entries(&records, survivor, false).await,
        [named("Band Name", &["guitar", "voice"])]
    );
}

/// A catalog names each member by its id, so a fill that names the members
/// again finds the artists the last one stored, Discogs' as MusicBrainz'.
#[tokio::test]
async fn storing_the_same_members_again_adds_no_artist() {
    let (records, _temp) = library().await;
    let from_discogs = CatalogMembership {
        catalog: LookupCatalog::Discogs,
        id: "11".to_string(),
        name: "Discogs Member".to_string(),
        instruments: vec![],
    };
    let members = vec![from_discogs.clone(), member("MusicBrainz Member", &["drums"])];
    set_band_members(&records, BAND, members.clone()).await;
    let first = people(&records).await;
    set_band_members(&records, BAND, members).await;
    assert_eq!(people(&records).await, first);
    assert_eq!(
        entries(&records, BAND, true).await,
        [named("Discogs Member", &[]), named("MusicBrainz Member", &["drums"])]
    );
}
