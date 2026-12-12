//! The cards of a person page's *Albums* and role sections: each section's
//! window, count and keys.

use super::*;
use crate::reads::person_page::tests::{seeded, ALBUM_GUEST, ALBUM_NEW, ALBUM_OLD, PERSON};
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::{library_rows, test_records, PERSON_A};
use bae_types::credit_role::CreditRole;

/// The albums of a section from its top, at most `limit`, by id.
async fn album_ids(db: &Store, kind: &PersonSectionKind, limit: u64) -> Vec<String> {
    cards(db, PERSON, kind, ListWindow { from: None, limit })
        .await
        .into_iter()
        .map(|card| card.album.id)
        .collect()
}

/// The cards of the section `kind` of `person`'s page in `window`.
async fn cards(
    db: &Store,
    person: &str,
    kind: &PersonSectionKind,
    window: ListWindow,
) -> Vec<BridgeAlbumAppearance> {
    subscribe_person_album_window(db, person, kind, window)
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
        .rows
        .into_iter()
        .map(|(card, _key)| card)
        .collect()
}

#[tokio::test]
async fn the_albums_window_runs_by_year_and_cuts_at_its_limit() {
    let (db, _tmp) = seeded().await;
    assert_eq!(album_ids(&db, &PersonSectionKind::Albums, 1).await, [ALBUM_OLD]);
    assert_eq!(album_ids(&db, &PersonSectionKind::Albums, 5).await, [ALBUM_OLD, ALBUM_NEW]);
    let count = subscribe_person_album_count(&db, PERSON, &PersonSectionKind::Albums)
        .next_inline()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(count, 2);
}

#[tokio::test]
async fn a_window_from_a_key_and_the_position_of_a_key_agree() {
    let (db, _tmp) = seeded().await;
    let kind = PersonSectionKind::Albums;
    let key = person_album_key_at(&db, PERSON, &kind, 1).await.unwrap().expect("a key");
    let from = ListWindow { from: Some(key.clone()), limit: 5 };
    let ids: Vec<_> =
        cards(&db, PERSON, &kind, from).await.into_iter().map(|card| card.album.id).collect();
    assert_eq!(ids, [ALBUM_NEW]);
    let before = subscribe_person_album_position(&db, PERSON, &kind, key)
        .next_inline()
        .await
        .unwrap()
        .result
        .unwrap();
    assert_eq!(before, 1);
}

#[tokio::test]
async fn a_role_section_lists_each_album_once_whichever_credit_holds_the_role() {
    let (db, _tmp) = seeded().await;
    let piano = PersonSectionKind::Role(CreditRole::Performer(None));
    assert_eq!(album_ids(&db, &piano, 5).await, [ALBUM_GUEST, ALBUM_NEW]);
}

/// An artist's page marks an album whose primary release has audio that
/// another device alone holds, and stops marking it once that device is the
/// one reading.
#[test]
fn person_albums_follow_the_primary_releases_audio_location() {
    use bae_records::test_fixtures::storage_listing::import_file;
    use bae_util::content_type::ContentType::Flac;

    const AUDIO_RELEASE: &str = "5b2f7f4d-1d58-4a1c-9c60-0c0f1c0b7a11";
    bae_store::test_devices::run_two_store_test(bae_app_base::SCHEMA, async |devices| {
        let (a, b) = (devices.a(), devices.b());
        let folder = bae_util::test_files::TestFolder::new();
        RecordsFixture::new()
            .artist(PERSON_A, "Artist Name A")
            .album(ALBUM_OLD, "Album Title 1999", Some(1999), &[PERSON_A])
            .release(ALBUM_OLD, AUDIO_RELEASE)
            .write(&test_records(a))
            .await;
        devices.converge_rows(library_rows::every_release).await;
        let unplayable = |store: Store| async move {
            let top = ListWindow { from: None, limit: 10 };
            cards(&store, PERSON_A, &PersonSectionKind::Albums, top)
                .await
                .iter()
                .map(|card| card.primary_release_unplayable)
                .collect::<Vec<_>>()
        };
        assert_eq!(unplayable(b.clone()).await, vec![false]);

        import_file(a, &folder, AUDIO_RELEASE, "track.flac", Flac).await;
        devices.converge_rows(library_rows::every_release_file).await;
        devices.converge_rows(bae_store::test_devices::every_coven_file).await;

        assert_eq!(unplayable(b.clone()).await, vec![true]);
        assert_eq!(unplayable(a.clone()).await, vec![false]);
    });
}
