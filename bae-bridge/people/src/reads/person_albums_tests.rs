//! The cards of a person page's *Albums* and role sections: each section's
//! window, count and keys.

use super::*;
use crate::reads::person_page::tests::{
    seeded, ALBUM_GUEST, ALBUM_NEW, ALBUM_OLD, PERSON, RELEASE_GUEST, RELEASE_OLD,
};
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::{delete_release, library_rows, test_records, PERSON_A};
use bae_types::credit_role::CreditRole;
use bae_util::test_channels::HANG_GUARD;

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
        .read
        .rows
        .into_iter()
        .map(|(card, _key)| card)
        .collect()
}

/// The albums of a window by id, and how many albums its section has.
fn ids_and_count(window: SectionWindow<BridgeAlbumAppearance>) -> (Vec<String>, u64) {
    let ids = window.read.rows.into_iter().map(|(card, _key)| card.album.id).collect();
    (ids, window.count)
}

/// Read a window of one row of the section `kind`, delete `release`, the
/// release of its album, and give back the window before and after.
async fn around_the_first_album_leaving(
    db: &Store,
    kind: &PersonSectionKind,
    release: &str,
) -> [(Vec<String>, u64); 2] {
    let mut live =
        subscribe_person_album_window(db, PERSON, kind, ListWindow { from: None, limit: 1 });
    let first = live.next_inline().await.expect("the query stays open").result.unwrap();
    delete_release(&test_records(db), release).await;
    let after = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("an album that leaves wakes the window")
        .expect("the query stays open")
        .result
        .unwrap();
    [ids_and_count(first), ids_and_count(after)]
}

#[tokio::test]
async fn an_album_that_leaves_changes_a_short_window_and_its_count_together() {
    let (db, _tmp) = seeded().await;
    assert_eq!(
        around_the_first_album_leaving(&db, &PersonSectionKind::Albums, RELEASE_OLD).await,
        [(vec![ALBUM_OLD.into()], 2), (vec![ALBUM_NEW.into()], 1)]
    );
}

#[tokio::test]
async fn a_role_section_s_window_and_count_change_together() {
    let (db, _tmp) = seeded().await;
    let piano = PersonSectionKind::Role(CreditRole::Performer(None));
    assert_eq!(
        around_the_first_album_leaving(&db, &piano, RELEASE_GUEST).await,
        [(vec![ALBUM_GUEST.into()], 2), (vec![ALBUM_NEW.into()], 1)]
    );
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
async fn a_window_from_a_key_starts_at_the_key_s_position() {
    let (db, _tmp) = seeded().await;
    let kind = PersonSectionKind::Albums;
    let key = person_album_key_at(&db, PERSON, &kind, 1).await.unwrap().expect("a key");
    let from = ListWindow { from: Some(key), limit: 5 };
    let read = subscribe_person_album_window(&db, PERSON, &kind, from)
        .next_inline()
        .await
        .unwrap()
        .result
        .unwrap();
    assert_eq!(read.read.before.row, 1);
    assert_eq!(ids_and_count(read), (vec![ALBUM_NEW.into()], 2));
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
