//! What two devices apart leave of an artist: one artist row a catalog id
//! names, written under different names, and artists a write on each gave
//! one catalog id, which the next write naming it merges.

use super::{credit, test_records};
use crate::{DbPerson, Records};
use bae_store::test_devices::TwoStores;

/// The library artist a credit naming MusicBrainz artist `musicbrainz` is,
/// on every device.
pub fn musicbrainz_artist(musicbrainz: &str) -> String {
    crate::identity::person_id(Some(musicbrainz), None).expect("a catalog artist's id")
}

/// Meet MusicBrainz artist `musicbrainz` on a credit printing `name`, sorted
/// as `sort_name`, as an import does; on a device that doesn't hold the
/// artist yet, that writes its row under the id every device gives it.
pub async fn meet_musicbrainz_artist(
    records: &Records,
    musicbrainz: &str,
    name: &str,
    sort_name: Option<&str>,
) {
    let met = records
        .find_or_create_people(&[DbPerson {
            sort_name: sort_name.map(str::to_string),
            musicbrainz_artist_id: Some(musicbrainz.to_string()),
            ..credit(name)
        }])
        .await
        .unwrap();
    assert_eq!(met, [musicbrainz_artist(musicbrainz)]);
}

coven::read!(
    writer PersonIdByName(name: String),
    r#"SELECT artist.id FROM people AS artist WHERE artist.name = :name"#
);

async fn person_named(db: &bae_store::Store, name: &str) -> String {
    db.read_row(PersonIdByNameParams { name: name.to_string() })
        .await
        .unwrap_or_else(|error| {
            panic!("the library holds exactly one artist named {name}: {error}")
        })
        .id
}

/// Give the artist named `first` on device A and the one named `second` on
/// device B the Discogs id `discogs`, each by linking it to that catalog
/// record while the devices are apart; once both hold both, the next write
/// naming the id on A merges them into the smaller id. Returns once both
/// devices hold the merge.
pub async fn merge_apart(devices: &TwoStores, (first, second): (&str, &str), discogs: &str) {
    let crediting =
        |name: &str| DbPerson { discogs_artist_id: Some(discogs.to_string()), ..credit(name) };
    let (first_id, second_id) =
        (person_named(devices.a(), first).await, person_named(devices.b(), second).await);
    devices.pause().await;
    for (device, id) in [(devices.a(), &first_id), (devices.b(), &second_id)] {
        test_records(device)
            .link_person_catalog_record_for_test(
                id,
                bae_catalogs::catalog::LookupCatalog::Discogs,
                discogs,
            )
            .await
            .unwrap();
    }
    devices.resume().await;
    devices
        .settle("both artists holding the id", async |_, db| {
            let statement = crate::records::identity_merges::ArtistsHoldingDiscogsIdParams {
                discogs: discogs.to_string(),
            };
            db.read_row(statement).await.unwrap().holding == 2
        })
        .await;
    test_records(devices.a()).find_or_create_people(&[crediting(first)]).await.unwrap();
    devices
        .settle("the merge", async |_, db| {
            db.read_row(crate::records::identity_merges::PersonMergeCountParams {})
                .await
                .unwrap()
                .merges
                == 1
        })
        .await;
}
