use super::{OnePlacedTrackParams, PlacedMediumsOfReleaseParams, PlacedTracksOfReleaseParams};
use crate::test_fixtures::library::RecordsFixture;
use crate::test_fixtures::{person_album_release, test_records, RELEASE_A, TRACK_A, TRACK_B};
use bae_store::test_fixtures::query_plan::query_plan;
use bae_types::mediums::ReleaseMedium;
use bae_types::pressing::Medium;

const RELEASE: &str = "6a1e0c52-9f3d-4b27-8e64-1d5c7b9a0e01";

/// Each track's place as [`super::Track`] states it: its side's kind and
/// ordinal, its number among its medium's tracks, and its disc.
type Place = (String, i64, i64, Option<i64>);

async fn places(db: &bae_store::Store, release: &str) -> Vec<Place> {
    db.read_rows(PlacedTracksOfReleaseParams { release: release.to_string() })
        .await
        .unwrap()
        .into_iter()
        .map(|row| {
            let track = row.placed;
            (track.side_kind, track.side_ordinal, track.medium_track_number, track.disc)
        })
        .collect()
}

/// Writes `RELEASE` with a CD, then a record, a download, a cassette and a
/// three-sided record, a track on each side.
async fn write_release_of_five_mediums(db: &bae_store::Store) {
    let carriers = [
        (Medium::Cd, 1u8),
        (Medium::Vinyl, 2),
        (Medium::Digital, 1),
        (Medium::Cassette, 2),
        (Medium::Vinyl, 3),
    ];
    let medium_id = |position: usize| format!("{RELEASE}-medium-{position}");
    let mut ids = Vec::new();
    for (position, (_, sides)) in carriers.iter().enumerate() {
        for side in 1..=*sides {
            ids.push((
                bae_util::test_ids::test_uuid(&format!("placed-track-{position}-{side}")),
                position,
                side,
            ));
        }
    }
    let tracks: Vec<(&str, &str)> =
        ids.iter().map(|(id, ..)| (id.as_str(), "Track Title")).collect();
    RecordsFixture::new()
        .artist("6a1e0c52-9f3d-4b27-8e64-1d5c7b9a0e02", "Artist Name")
        .album(
            "6a1e0c52-9f3d-4b27-8e64-1d5c7b9a0e03",
            "Album Title",
            None,
            &["6a1e0c52-9f3d-4b27-8e64-1d5c7b9a0e02"],
        )
        .release("6a1e0c52-9f3d-4b27-8e64-1d5c7b9a0e03", RELEASE)
        .tracks(RELEASE, &tracks)
        .edit(|rows| {
            rows.mediums = carriers
                .iter()
                .enumerate()
                .map(|(position, (carrier, sides))| {
                    let mut row = crate::DbReleaseMedium::new_test(RELEASE);
                    row.id = medium_id(position);
                    row.position = std::num::NonZeroU16::new(position as u16 + 1).unwrap();
                    row.medium = ReleaseMedium {
                        carrier: Some(*carrier),
                        sides: std::num::NonZeroU8::new(*sides).unwrap(),
                    };
                    row
                })
                .collect();
            for (track, (_, position, side)) in rows.tracks.iter_mut().zip(&ids) {
                track.medium_id = medium_id(*position);
                track.side = std::num::NonZeroU8::new(*side).unwrap();
            }
        })
        .write(&test_records(db))
        .await;
}

/// The record's and the cassette's sides are lettered across the release's
/// sided mediums, a CD and a download are discs by their position, and every
/// track numbers among its own medium's tracks under its medium's position.
#[tokio::test]
async fn a_track_states_its_side_and_its_number_on_its_medium() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    write_release_of_five_mediums(&db).await;

    let place = |kind: &str, ordinal, number, disc| (kind.to_string(), ordinal, number, Some(disc));
    assert_eq!(
        places(&db, RELEASE).await,
        [
            place("disc", 1, 1, 1),
            place("sided", 1, 1, 2),
            place("sided", 2, 2, 2),
            place("disc", 3, 1, 3),
            place("sided", 3, 1, 4),
            place("sided", 4, 2, 4),
            place("sided", 5, 1, 5),
            place("sided", 6, 2, 5),
            place("sided", 7, 3, 5),
        ]
    );
}

/// The tracks of a release of one CD are numbered in order on no side and no
/// disc, and each shows its album's credits while it has none of its own.
#[tokio::test]
async fn a_track_of_one_cd_states_only_its_number_and_its_albums_credits() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    person_album_release()
        .tracks(RELEASE_A, &[(TRACK_A, "Track Title A"), (TRACK_B, "Track Title B")])
        .write(&test_records(&db))
        .await;

    assert_eq!(
        places(&db, RELEASE_A).await,
        [("flat".to_string(), 0, 1, None), ("flat".to_string(), 0, 2, None)]
    );
    let rows = db.read_rows(PlacedTracksOfReleaseParams { release: RELEASE_A.to_string() }).await;
    let track = rows.unwrap().remove(0).placed;
    assert_eq!((track.track_id.as_str(), track.title.as_str()), (TRACK_A, "Track Title A"));
    assert_eq!(track.own_credits, "[]");
    let shown: Vec<serde_json::Value> =
        serde_json::from_str(&track.shown_credits.unwrap().credits).unwrap();
    assert_eq!(shown[0]["id"], crate::test_fixtures::PERSON_PRIMARY);
}

#[tokio::test]
async fn a_medium_states_its_sides_and_its_releases_mediums() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    write_release_of_five_mediums(&db).await;

    let mediums: Vec<(bool, i64, i64)> = db
        .read_rows(PlacedMediumsOfReleaseParams { release: RELEASE.to_string() })
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.sided, row.sides_before, row.medium_count))
        .collect();
    assert_eq!(mediums, [(false, 0, 5), (true, 0, 5), (false, 2, 5), (true, 2, 5), (true, 4, 5)]);
}

#[tokio::test]
async fn one_tracks_place_reads_only_its_release() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    person_album_release()
        .tracks(RELEASE_A, &[(TRACK_A, "Track Title A"), (TRACK_B, "Track Title B")])
        .write(&test_records(&db))
        .await;

    let rows = db.read_rows(OnePlacedTrackParams { track: TRACK_B.to_string() }).await.unwrap();
    let place: Vec<_> = rows
        .into_iter()
        .map(|row| (row.side_kind, row.side_ordinal, row.medium_track_number, row.disc))
        .collect();
    assert_eq!(place, [("flat".to_string(), 0, 2, None)]);
    let plan = query_plan(&db, OnePlacedTrackParams { track: TRACK_A.to_string() }).await;
    for table in ["release_medium", "release_track"] {
        assert!(
            plan.iter().any(|step| step.starts_with(&format!("SEARCH {table} "))),
            "{table} is not found by an index: {plan:?}"
        );
        assert!(
            !plan.iter().any(|step| step.starts_with(&format!("SCAN {table}"))),
            "{table} is scanned: {plan:?}"
        );
    }
}
