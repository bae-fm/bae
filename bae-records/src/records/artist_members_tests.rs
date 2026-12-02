//! A band's members: stored with what they play, replaced as a whole, kept
//! as artists while a membership names them, and shown through merges.

use super::*;
use crate::test_fixtures::library::RecordsFixture;

const BAND: &str = "1a000000-0000-4000-8000-000000000001";
const OTHER_BAND: &str = "2b000000-0000-4000-8000-000000000002";
const ABSENT: &str = "9f000000-0000-4000-8000-000000000009";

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
fn credit(name: &str) -> DbArtist {
    DbArtist {
        musicbrainz_artist_id: Some(format!("mb-{}", name.to_lowercase().replace(' ', "-"))),
        ..crate::test_fixtures::credit(name)
    }
}

fn member(name: &str, instruments: &[&str]) -> CatalogMembership {
    CatalogMembership {
        artist: credit(name),
        instruments: instruments.iter().map(|instrument| instrument.to_string()).collect(),
    }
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

fn named(name: &str, instruments: &[&str]) -> (String, Vec<String>) {
    (name.to_string(), instruments.iter().map(|instrument| instrument.to_string()).collect())
}

#[tokio::test]
async fn a_band_shows_its_members_and_a_member_shows_its_bands() {
    let (records, _temp) = library().await;
    records
        .set_band_members(
            BAND,
            vec![member("Zed Member", &["bass", " bass ", ""]), member("Amy Member", &[])],
        )
        .await
        .unwrap();
    assert_eq!(
        entries(&records, BAND, true).await,
        [named("Amy Member", &[]), named("Zed Member", &["bass"])]
    );
    let zed = records.find_or_create_artists(&[credit("Zed Member")]).await.unwrap().remove(0);
    assert_eq!(entries(&records, &zed, false).await, [named("Band Name", &["bass"])]);
    assert_eq!(entries(&records, &zed, true).await, []);
}

#[tokio::test]
async fn a_member_with_no_other_credit_is_an_artist_while_a_membership_names_them() {
    let (records, _temp) = library().await;
    records.set_band_members(BAND, vec![member("Kept Member", &["drums"])]).await.unwrap();
    let kept = records.find_or_create_artists(&[credit("Kept Member")]).await.unwrap().remove(0);
    let held = |id: String| super::super::emptied::ArtistIdHeldParams { id };
    assert!(records.store.read_row(held(kept.clone())).await.unwrap().held);
    records.set_band_members(BAND, vec![]).await.unwrap();
    assert!(!records.store.read_row(held(kept)).await.unwrap().held);
    assert_eq!(entries(&records, BAND, true).await, []);
}

#[tokio::test]
async fn storing_members_replaces_the_ones_stored_before() {
    let (records, _temp) = library().await;
    records
        .set_band_members(BAND, vec![member("Old Member", &["flute"]), member("Stays", &["oboe"])])
        .await
        .unwrap();
    records
        .set_band_members(BAND, vec![member("Stays", &["oboe", "cor anglais"]), member("New", &[])])
        .await
        .unwrap();
    assert_eq!(
        entries(&records, BAND, true).await,
        [named("New", &[]), named("Stays", &["cor anglais", "oboe"])]
    );
    let old = records.find_or_create_artists(&[credit("Old Member")]).await.unwrap().remove(0);
    assert_eq!(entries(&records, &old, false).await, []);
}

#[tokio::test]
async fn a_member_of_two_bands_stays_when_one_replaces_its_members() {
    let (records, _temp) = library().await;
    records.set_band_members(BAND, vec![member("Both", &["piano"])]).await.unwrap();
    let both = records.find_or_create_artists(&[credit("Both")]).await.unwrap().remove(0);
    records.set_band_members(OTHER_BAND, vec![member("Both", &["organ"])]).await.unwrap();
    assert_eq!(
        entries(&records, &both, false).await,
        [named("Band Name", &["piano"]), named("Other Band", &["organ"])]
    );
    records.set_band_members(BAND, vec![]).await.unwrap();
    assert_eq!(entries(&records, &both, false).await, [named("Other Band", &["organ"])]);
    assert_eq!(entries(&records, OTHER_BAND, true).await, [named("Both", &["organ"])]);
}

#[tokio::test]
async fn a_member_stores_its_bands() {
    let (records, _temp) = library().await;
    records.set_band_members(BAND, vec![member("Solo", &["piano"])]).await.unwrap();
    let solo = records.find_or_create_artists(&[credit("Solo")]).await.unwrap().remove(0);
    records
        .set_member_bands(
            &solo,
            vec![CatalogMembership {
                artist: credit("Third Band"),
                instruments: vec!["organ".to_string()],
            }],
        )
        .await
        .unwrap();
    let band = records.find_or_create_artists(&[credit("Third Band")]).await.unwrap().remove(0);
    assert_eq!(entries(&records, &solo, false).await, [named("Third Band", &["organ"])]);
    assert_eq!(entries(&records, &band, true).await, [named("Solo", &["organ"])]);
    assert_eq!(entries(&records, BAND, true).await, []);
}

#[tokio::test]
async fn an_artist_named_as_its_own_member_is_no_member() {
    let (records, _temp) = library().await;
    let band = records.find_or_create_artists(&[credit("Self Band")]).await.unwrap().remove(0);
    records.set_band_members(&band, vec![member("Self Band", &["voice"])]).await.unwrap();
    assert_eq!(entries(&records, &band, true).await, []);
}

#[tokio::test]
async fn memberships_of_merged_artists_show_as_one_with_both_their_instruments() {
    let (records, _temp) = library().await;
    records
        .set_band_members(
            BAND,
            vec![member("First Name", &["guitar"]), member("Second Name", &["voice", "guitar"])],
        )
        .await
        .unwrap();
    let ids = records
        .find_or_create_artists(&[credit("First Name"), credit("Second Name")])
        .await
        .unwrap();
    assert_eq!(entries(&records, BAND, true).await.len(), 2);
    records.merge_artists(&ids[0], &ids[1], super::artist_edits::KeptName::This).await.unwrap();
    assert_eq!(entries(&records, BAND, true).await, [named("First Name", &["guitar", "voice"])]);
    let survivor = ids.iter().min().unwrap();
    assert_eq!(
        entries(&records, survivor, false).await,
        [named("Band Name", &["guitar", "voice"])]
    );
}

#[tokio::test]
async fn a_band_the_library_lacks_is_refused() {
    let (records, _temp) = library().await;
    let error = records.set_band_members(ABSENT, vec![member("Anyone", &[])]).await.unwrap_err();
    assert!(matches!(error, WriteError::Refused(ArtistEditRefusal::ArtistMissing(_))));
}
