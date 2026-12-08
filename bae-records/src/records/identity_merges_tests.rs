use super::*;
use crate::test_fixtures::labels::{add_label, label, library, placed, read_labels, stored_label};
use bae_store::test_fixtures::{empty_db, fixed_now, temp_db_hearing_bugs};

fn artist(seed: &str, discogs: Option<&str>, musicbrainz: Option<&str>) -> DbPerson {
    DbPerson {
        id: bae_util::test_ids::test_uuid(seed),
        name: "Artist Name".to_string(),
        sort_name: None,
        discogs_artist_id: discogs.map(str::to_string),
        musicbrainz_artist_id: musicbrainz.map(str::to_string),
        created_at: fixed_now(),
    }
}

/// Merge `absorbed` into `survivor` in a write of its own, the survivor
/// taking `discogs-1`, `mb-1` and `sort_name`.
async fn merge_person(
    store: &Store,
    survivor: &str,
    absorbed: &str,
    sort_name: Option<&str>,
) -> Result<(), DbError> {
    let (survivor, absorbed) = (survivor.to_string(), absorbed.to_string());
    let sort_name = sort_name.map(str::to_string);
    store
        .call(move |sql| {
            merge_person_on(
                sql,
                &PersonMerge {
                    survivor: &survivor,
                    absorbed: &absorbed,
                    discogs_artist_id: Some("discogs-1"),
                    musicbrainz_artist_id: Some("mb-1"),
                    sort_name: sort_name.as_deref(),
                },
            )
        })
        .await
}

/// The artist each artist merge row was absorbed into, by absorbed id.
async fn person_merges(store: &Store) -> Vec<(String, String)> {
    let rows = store
        .read_rows(crate::test_fixtures::library_rows::EveryPersonMergeParams {})
        .await
        .unwrap();
    rows.into_iter().map(|row| (row.id, row.into_person_id)).collect()
}

/// The label each label merge row was absorbed into, by absorbed id.
async fn label_merges(store: &Store) -> Vec<(String, String)> {
    let rows =
        store.read_rows(crate::records::identity_merges::LabelMergeRowsParams {}).await.unwrap();
    rows.into_iter().map(|row| (row.id, row.into_label_id)).collect()
}

async fn store_person_image(db: &Records, person_id: &str, bytes: &[u8]) {
    let image = DbPersonImage::stored_jpeg(person_id);
    db.write_person_image(&image, bytes).await.unwrap();
}

async fn person_image_file(db: &Records, person_id: &str) -> Option<coven::FileRef> {
    db.library_image_file(person_id, &LibraryImageType::Artist).await.unwrap()
}

/// The survivor takes the absorbed artist's catalog ids and the sort name
/// it lacks; the absorbed artist stays, recorded as merged; and a credit
/// naming the absorbed artist stays as written and reads as the survivor.
#[tokio::test]
async fn the_survivor_takes_the_absorbed_artists_ids_and_its_credits_read_as_the_survivor() {
    let (db, _tmp) = empty_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    let survivor = artist("survivor", Some("discogs-1"), None);
    let absorbed = artist("absorbed", None, Some("mb-1"));
    records.insert_person(&survivor).await.unwrap();
    records.insert_person(&absorbed).await.unwrap();
    let album = DbAlbum::new_test("Album Title", &coven::UuidIds);
    records.insert_album(&album).await.unwrap();
    records
        .insert_album_person(&DbAlbumPerson::new(
            &coven::UuidIds,
            &album.id,
            &survivor.id,
            0,
            fixed_now(),
        ))
        .await
        .unwrap();
    records
        .insert_album_person(&DbAlbumPerson::new(
            &coven::UuidIds,
            &album.id,
            &absorbed.id,
            1,
            fixed_now(),
        ))
        .await
        .unwrap();

    merge_person(&db, &survivor.id, &absorbed.id, Some("Artist Name, The")).await.unwrap();

    let merged = records.find_person_by_id(&survivor.id).await.unwrap().unwrap();
    assert_eq!(merged.discogs_artist_id.as_deref(), Some("discogs-1"));
    assert_eq!(merged.musicbrainz_artist_id.as_deref(), Some("mb-1"));
    assert_eq!(merged.sort_name.as_deref(), Some("Artist Name, The"));
    assert!(records.find_person_by_id(&absorbed.id).await.unwrap().is_some());
    assert_eq!(person_merges(&db).await, [(absorbed.id.clone(), survivor.id.clone())]);
    let statement = crate::records::album::AlbumCreditPersonIdsParams { album: album.id.clone() };
    let written: Vec<String> =
        db.read_rows(statement).await.unwrap().into_iter().map(|row| row.person_id).collect();
    assert_eq!(written, [survivor.id.clone(), absorbed.id.clone()], "credits stay as written");
    let shown = records.get_people_for_album(&album.id).await.unwrap();
    assert_eq!(
        shown.into_iter().map(|credit| credit.artist.id).collect::<Vec<_>>(),
        [survivor.id.clone(), survivor.id.clone()]
    );
}

#[tokio::test]
async fn a_survivor_keeps_the_sort_name_it_has() {
    let (db, _tmp) = empty_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    let mut survivor = artist("survivor", Some("discogs-1"), None);
    survivor.sort_name = Some("Name, Artist".to_string());
    let absorbed = artist("absorbed", None, Some("mb-1"));
    records.insert_person(&survivor).await.unwrap();
    records.insert_person(&absorbed).await.unwrap();

    merge_person(&db, &survivor.id, &absorbed.id, Some("Artist Name, The")).await.unwrap();

    let merged = records.find_person_by_id(&survivor.id).await.unwrap().unwrap();
    assert_eq!(merged.sort_name.as_deref(), Some("Name, Artist"));
}

/// A survivor with an image of its own keeps it; the absorbed artist's
/// image row goes.
#[tokio::test]
async fn a_survivor_with_an_image_keeps_it_and_the_absorbed_artists_goes() {
    let (db, _tmp) = empty_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    let survivor = artist("survivor", Some("discogs-1"), None);
    let absorbed = artist("absorbed", None, Some("mb-1"));
    records.insert_person(&survivor).await.unwrap();
    records.insert_person(&absorbed).await.unwrap();
    store_person_image(&records, &survivor.id, b"survivor").await;
    store_person_image(&records, &absorbed.id, b"absorbed").await;
    let own = person_image_file(&records, &survivor.id).await.unwrap().id();

    merge_person(&db, &survivor.id, &absorbed.id, None).await.unwrap();

    let kept = person_image_file(&records, &survivor.id).await.unwrap();
    assert_eq!(kept.id(), own);
    assert_eq!(
        db.read_file(&kept, &bae_store::lease_one(db.test_sources().files()).await).await.unwrap(),
        b"survivor"
    );
    assert!(records.person_picture(&absorbed.id).await.unwrap().is_none());
}

/// When only the absorbed artist has an image, the survivor takes it: its
/// row references the absorbed artist's coven file, which nothing stages or
/// uploads again. One write moves the reference, whichever artist's id
/// sorts first.
#[tokio::test]
async fn a_survivor_without_an_image_takes_the_absorbed_artists_file() {
    const LOW: &str = "00000000-0000-4000-8000-000000000001";
    const HIGH: &str = "00000000-0000-4000-8000-000000000002";
    for (survivor_id, absorbed_id) in [(LOW, HIGH), (HIGH, LOW)] {
        let (db, _tmp) = empty_db(crate::test_fixtures::TEST_SCHEMA).await;
        let records = crate::test_fixtures::test_records(&db);
        let mut survivor = artist("survivor", Some("discogs-1"), None);
        survivor.id = survivor_id.to_string();
        let mut absorbed = artist("absorbed", None, Some("mb-1"));
        absorbed.id = absorbed_id.to_string();
        records.insert_person(&survivor).await.unwrap();
        records.insert_person(&absorbed).await.unwrap();
        store_person_image(&records, &absorbed.id, b"absorbed").await;
        let file = person_image_file(&records, &absorbed.id).await.unwrap().id();

        merge_person(&db, &survivor.id, &absorbed.id, None).await.unwrap_or_else(|error| {
            panic!("survivor {survivor_id}, absorbed {absorbed_id}: {error}")
        });

        let taken = person_image_file(&records, &survivor.id).await.unwrap();
        assert_eq!(taken.id(), file);
        assert_eq!(
            db.read_file(&taken, &bae_store::lease_one(db.test_sources().files()).await)
                .await
                .unwrap(),
            b"absorbed"
        );
        assert_eq!(
            db.queued_upload_count_in_namespace_for_test(crate::synced::PERSON_IMAGES_NAMESPACE)
                .await
                .unwrap(),
            1,
            "the merge stages no second copy"
        );
        assert!(records.person_picture(&absorbed.id).await.unwrap().is_none());
    }
}

/// An artist merged earlier into the one now absorbed is then recorded as
/// merged into the survivor, so its credits read as the survivor directly.
#[tokio::test]
async fn a_merge_chain_ending_at_the_absorbed_artist_ends_at_the_survivor() {
    let (db, _tmp) = empty_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    let earlier = artist("earlier", None, None);
    let absorbed = artist("absorbed", None, Some("mb-1"));
    let survivor = artist("survivor", Some("discogs-1"), None);
    for artist in [&earlier, &absorbed, &survivor] {
        records.insert_person(artist).await.unwrap();
    }
    let (earlier_id, absorbed_id) = (earlier.id.clone(), absorbed.id.clone());
    db.call(move |sql| {
        merge_person_on(
            sql,
            &PersonMerge {
                survivor: &absorbed_id,
                absorbed: &earlier_id,
                discogs_artist_id: Some("discogs-earlier"),
                musicbrainz_artist_id: Some("mb-1"),
                sort_name: None,
            },
        )
    })
    .await
    .unwrap();

    merge_person(&db, &survivor.id, &absorbed.id, None).await.unwrap();

    let mut expected =
        vec![(earlier.id.clone(), survivor.id.clone()), (absorbed.id.clone(), survivor.id.clone())];
    expected.sort();
    assert_eq!(person_merges(&db).await, expected);
}

/// Each merged artist and the artist it shows as, by merged id.
async fn person_survivors(store: &Store) -> Vec<(String, String)> {
    let rows = store
        .read_rows(crate::records::identity_merges::MergedPersonSurvivorsParams {})
        .await
        .unwrap();
    rows.into_iter().map(|row| (row.person_id, row.survivor_id)).collect()
}

/// Each merged label and the label it shows as, by merged id.
async fn label_survivors(store: &Store) -> Vec<(String, String)> {
    let rows = store
        .read_rows(crate::records::identity_merges::MergedLabelSurvivorsParams {})
        .await
        .unwrap();
    rows.into_iter().map(|row| (row.label_id, row.survivor_id)).collect()
}

/// Each label and the label it shows as, by label id.
async fn labels_shown_as(store: &Store) -> Vec<(String, String)> {
    let rows =
        store.read_rows(crate::records::identity_merges::LabelsShownAsParams {}).await.unwrap();
    rows.into_iter().map(|row| (row.label_id, row.shown_label_id)).collect()
}

/// `ids` from the smallest to the largest.
fn ordered<const N: usize>(mut ids: [String; N]) -> [String; N] {
    ids.sort();
    ids
}

/// Two devices apart each merge one artist of three into the next smaller
/// one: the middle into the smallest on one, the largest into the middle on
/// the other. Once both hold both merges, the chain shows its last artist
/// on each.
#[test]
fn a_synced_chain_of_two_artist_merges_shows_its_last_artist() {
    bae_store::test_devices::run_two_store_test(
        crate::test_fixtures::TEST_SCHEMA,
        check_synced_person_merge_chain,
    );
}

async fn check_synced_person_merge_chain(devices: &bae_store::test_devices::TwoStores) {
    let artists = ["a", "b", "c"].map(|seed| artist(seed, None, None));
    for artist in &artists {
        crate::test_fixtures::test_records(devices.a()).insert_person(artist).await.unwrap();
    }
    let [smallest, middle, largest] = ordered(artists.map(|artist| artist.id));
    devices.converge_rows(|| crate::records::person::PersonIdsParams {}).await;

    devices.pause().await;
    merge_person(devices.a(), &smallest, &middle, None).await.unwrap();
    merge_person(devices.b(), &middle, &largest, None).await.unwrap();
    devices.resume().await;
    devices.converge_rows(|| crate::test_fixtures::library_rows::EveryPersonMergeParams {}).await;

    for device in [devices.a(), devices.b()] {
        assert_eq!(
            person_survivors(device).await,
            [(middle.clone(), smallest.clone()), (largest.clone(), smallest.clone())]
        );
    }
}

/// Two devices apart each merge one label of three into the next smaller
/// one. Once both hold both merges, the chain shows its last label on each.
#[test]
fn a_synced_chain_of_two_label_merges_shows_its_last_label() {
    bae_store::test_devices::run_two_store_test(
        crate::test_fixtures::TEST_SCHEMA,
        check_synced_label_merge_chain,
    );
}

async fn check_synced_label_merge_chain(devices: &bae_store::test_devices::TwoStores) {
    let mut added = Vec::new();
    for name in ["Label Name A", "Label Name B", "Label Name C"] {
        added.push(add_label(devices.a(), name, None, None).await);
    }
    let [smallest, middle, largest] = ordered(added.try_into().unwrap());
    devices.converge_rows(|| crate::records::label_resolution::LabelIdsParams {}).await;

    devices.pause().await;
    merge_label(devices.a(), &smallest, &middle).await.unwrap();
    merge_label(devices.b(), &middle, &largest).await.unwrap();
    devices.resume().await;
    devices.converge_rows(|| crate::records::identity_merges::LabelMergeRowsParams {}).await;

    for device in [devices.a(), devices.b()] {
        assert_eq!(
            label_survivors(device).await,
            [(middle.clone(), smallest.clone()), (largest.clone(), smallest.clone())]
        );
        let mut shown = [
            (smallest.clone(), smallest.clone()),
            (middle.clone(), smallest.clone()),
            (largest.clone(), smallest.clone()),
        ];
        shown.sort();
        assert_eq!(labels_shown_as(device).await, shown);
    }
}

/// The one bug `heard` was reported, which `failed` carries back from the
/// panic that failed its write: its message.
fn reported_bug(heard: &coven::task::HeardBugs, failed: &DbError) -> String {
    let reported = heard.take();
    assert_eq!(reported.len(), 1, "{reported:?}");
    assert_eq!(coven::task::CarriesBug::bug(failed), Some(&reported[0]));
    reported[0].message.clone()
}

/// A merge's survivor is an artist its write just read, and no write deletes
/// an artist, so a merge naming no artist is a bug of the code that built
/// it: the write fails with that bug and records no merge.
#[tokio::test]
async fn an_artist_merge_into_a_missing_survivor_is_a_bug() {
    let (db, _tmp, heard) = temp_db_hearing_bugs(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    let absorbed = artist("absorbed", None, Some("mb-1"));
    records.insert_person(&absorbed).await.unwrap();
    let missing = bae_util::test_ids::test_uuid("missing");

    let failed = merge_person(&db, &missing, &absorbed.id, None).await.unwrap_err();

    let bug = reported_bug(&heard, &failed);
    assert!(bug.contains("exactly its surviving artist"), "{bug}");
    assert_eq!(person_merges(&db).await, []);
}

/// Merge `absorbed` into `survivor` in a write of its own, the survivor
/// taking `7190` and `mb-label`.
async fn merge_label(store: &Store, survivor: &str, absorbed: &str) -> Result<(), DbError> {
    let (survivor, absorbed) = (survivor.to_string(), absorbed.to_string());
    store
        .call(move |sql| {
            merge_label_on(
                sql,
                &LabelMerge {
                    survivor: &survivor,
                    absorbed: &absorbed,
                    discogs_label_id: Some("7190"),
                    musicbrainz_label_id: Some("mb-label"),
                },
            )
        })
        .await
}

/// The surviving label takes the catalog id it lacks and keeps its own; the
/// absorbed label stays, recorded as merged; and a release naming the
/// absorbed label keeps naming it and reads the survivor.
#[tokio::test]
async fn the_surviving_label_takes_the_absorbed_ones_id_and_its_releases_read_the_survivor() {
    let (db, _tmp) = library(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    let by_discogs = add_label(&db, "Label Name", None, Some("7190")).await;
    let by_musicbrainz = add_label(&db, "Other Label Name", Some("mb-label"), None).await;
    crate::test_fixtures::labels::write(
        &db,
        vec![crate::test_fixtures::labels::with_ids(
            label(Some("Other Label Name"), None),
            Some("mb-label"),
            None,
        )],
    )
    .await
    .unwrap();

    merge_label(&db, &by_discogs, &by_musicbrainz).await.unwrap();

    let survivor = stored_label(&db, &by_discogs).await;
    assert_eq!(survivor.musicbrainz_label_id.as_deref(), Some("mb-label"));
    assert_eq!(survivor.discogs_label_id.as_deref(), Some("7190"));
    assert_eq!(stored_label(&db, &by_musicbrainz).await.id, by_musicbrainz);
    assert_eq!(label_merges(&db).await, [(by_musicbrainz.clone(), by_discogs.clone())]);
    assert_eq!(placed(&db).await[0].0, Some(by_musicbrainz), "stays as written");
    assert_eq!(read_labels(&records).await, vec![label(Some("Label Name"), None)]);
}

#[tokio::test]
async fn a_label_merge_chain_ending_at_the_absorbed_label_ends_at_the_survivor() {
    let (db, _tmp) = library(crate::test_fixtures::TEST_SCHEMA).await;
    let earlier = add_label(&db, "Label Name First", None, None).await;
    let by_musicbrainz = add_label(&db, "Label Name Second", Some("mb-label"), None).await;
    let by_discogs = add_label(&db, "Label Name Third", None, Some("7190")).await;
    merge_label(&db, &by_musicbrainz, &earlier).await.unwrap();

    merge_label(&db, &by_discogs, &by_musicbrainz).await.unwrap();

    let mut expected = vec![(by_musicbrainz, by_discogs.clone()), (earlier, by_discogs)];
    expected.sort();
    assert_eq!(label_merges(&db).await, expected);
}

/// A merge's survivor is a label its write just read, and no write deletes a
/// label, so a merge naming no label is a bug of the code that built it.
#[tokio::test]
async fn a_label_merge_into_a_missing_survivor_is_a_bug() {
    let (db, _tmp, heard) = temp_db_hearing_bugs(crate::test_fixtures::TEST_SCHEMA).await;
    let by_musicbrainz = add_label(&db, "Label Name", Some("mb-label"), None).await;

    let failed = merge_label(&db, "missing", &by_musicbrainz).await.unwrap_err();

    let bug = reported_bug(&heard, &failed);
    assert!(bug.contains("exactly its surviving label"), "{bug}");
    assert_eq!(label_merges(&db).await, []);
}

/// A live read of a release's labels, with the label each shows as, reruns
/// for a write that adds or merges other labels only if it names a label of
/// the release: the write alone is not a cause.
#[tokio::test]
async fn a_releases_labels_do_not_rerun_for_a_write_to_another_label() {
    use bae_store::test_fixtures::live_query::next_run_is_only_the_request;
    let (db, _tmp) = library(crate::test_fixtures::TEST_SCHEMA).await;
    crate::test_fixtures::labels::write(&db, vec![label(Some("Label Name"), None)]).await.unwrap();
    let mut live: coven::ReconfigurableLiveQuery<_, _, DbError> = db
        .subscribe_reconfigurable(0_u8, |_| {
            Ok(crate::records::test_capabilities::ShownLabelsParams {
                release: crate::test_fixtures::labels::RELEASE.to_string(),
            })
        })
        .process(|_, rows| {
            Ok(bae_store::exactly_one::<crate::records::test_capabilities::ShownLabelsParams, _>(
                rows,
            )?
            .labels
            .labels)
        });
    let shown = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert!(shown.contains("Label Name"), "{shown}");

    let other = add_label(&db, "Other Label Name", None, None).await;
    let another = add_label(&db, "Another Label Name", None, None).await;
    let (survivor, absorbed) =
        if other < another { (&other, &another) } else { (&another, &other) };
    merge_label(&db, survivor, absorbed).await.unwrap();

    let moved = next_run_is_only_the_request(&mut live, 1).await;
    assert_eq!(moved.result.unwrap(), shown);
}

/// A survivor of whom MusicBrainz says nothing takes what it says of the
/// absorbed artist, and the absorbed artist keeps nothing said.
#[tokio::test]
async fn a_survivor_takes_what_musicbrainz_says_of_the_absorbed() {
    let (db, _tmp) = empty_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    let survivor = artist("survivor", Some("discogs-1"), None);
    let absorbed = artist("absorbed", None, Some("mb-1"));
    records.insert_person(&survivor).await.unwrap();
    records.insert_person(&absorbed).await.unwrap();
    let says = bae_catalogs::musicbrainz::MbArtistSays {
        disambiguation: Some("the test group".to_string()),
        ..Default::default()
    };
    records
        .fill_person_for_test(
            &absorbed.id,
            bae_catalogs::person_fill::PersonFill {
                says: Some(says.clone()),
                ..Default::default()
            },
        )
        .await;

    merge_person(&db, &survivor.id, &absorbed.id, None).await.unwrap();

    use crate::test_fixtures::person_fills::description_of;
    assert_eq!(description_of(&db, &survivor.id).await, Some(says));
    assert_eq!(description_of(&db, &absorbed.id).await, None);
}
