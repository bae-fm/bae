use bae_records::test_fixtures::album_listing::{write_listed, ALBUM_THREE, ALPHA, BRAVO};
use bae_records::test_fixtures::people_apart::merge_apart;
use bae_records::test_fixtures::test_records;
use bae_views::person_page::PersonSectionKind;

/// The surviving person's page includes the absorbed person's albums.
#[test]
fn a_merge_moves_the_absorbed_artists_albums_to_the_survivors_page() {
    bae_store::test_devices::run_two_store_test(bae_app_base::SCHEMA, async |devices| {
        let db = devices.a();
        write_listed(&test_records(db)).await;
        devices
            .settle("the library", async |_, db| {
                test_records(db).find_album_by_id(ALBUM_THREE).await.unwrap().is_some()
            })
            .await;

        merge_apart(devices, ("Artist Name Alpha", "Artist Name Bravo"), "discogs-listed").await;
        let albums = bae_bridge_people::reads::person_listing::subscribe_person_listing_count(
            db,
            ALPHA,
            &PersonSectionKind::Albums,
        )
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap();
        assert_eq!(albums, (3, 3));
        let mut head = bae_bridge_people::reads::person_page::subscribe_person_head(db);
        head.requests().set(Some(BRAVO.into())).unwrap();
        let mut event = head.next_inline().await.expect("the query stays open");
        while event.request.as_deref() != Some(BRAVO) {
            event = head.next_inline().await.expect("the query stays open");
        }
        assert_eq!(event.result.unwrap().expect("shown as Alpha").person_id, ALPHA);
    });
}
