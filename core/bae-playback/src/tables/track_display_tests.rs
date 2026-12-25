use super::*;
use crate::tables::tests::*;

/// The display names the release the playing track is on, so a surface that
/// reveals it opens that release.
#[tokio::test]
async fn track_display_names_the_track_s_own_release_not_the_album_s_primary() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let records = test_records(&db);
    let other_release = bae_util::test_ids::test_uuid("other-release");
    let other_track = bae_util::test_ids::test_uuid("other-track");
    person_album_release()
        .release(ALBUM_A, &other_release)
        .tracks(&other_release, &[(&other_track, "Track Title")])
        .write(&records)
        .await;
    records.set_album_primary_release(ALBUM_A, RELEASE_A).await.unwrap();

    let display =
        track_display(&db, &other_track).await.unwrap().expect("the library holds the track");
    assert_eq!(display.album_id, ALBUM_A);
    assert_eq!(display.release_id, other_release);
}

#[tokio::test]
async fn a_track_with_no_credits_displays_no_credit_line() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let track = bae_util::test_ids::test_uuid("track");
    bae_records::test_fixtures::library::RecordsFixture::new()
        .album(ALBUM_A, "Album Title", None, &[])
        .release(ALBUM_A, RELEASE_A)
        .tracks(RELEASE_A, &[(&track, "Track Title")])
        .write(&test_records(&db))
        .await;

    let display = track_display(&db, &track).await.unwrap().expect("the library holds the track");
    assert_eq!(display.artist_line, None);
}

const INFO_ALBUM: &str = "e1a5c9b6-7f83-4a0c-9b42-5d6e7f8a9b01";
const INFO_RECORD: &str = "e1a5c9b6-7f83-4a0c-9b42-5d6e7f8a9b02";
const INFO_DISCS: &str = "e1a5c9b6-7f83-4a0c-9b42-5d6e7f8a9b03";
const INFO_SIDE_A: &str = "e1a5c9b6-7f83-4a0c-9b42-5d6e7f8a9b11";
const INFO_SIDE_B: &str = "e1a5c9b6-7f83-4a0c-9b42-5d6e7f8a9b12";
const INFO_SECOND_DISC: &str = "e1a5c9b6-7f83-4a0c-9b42-5d6e7f8a9b13";
const INFO_SIDE_C: &str = "e1a5c9b6-7f83-4a0c-9b42-5d6e7f8a9b15";
const INFO_GONE: &str = "e1a5c9b6-7f83-4a0c-9b42-5d6e7f8a9b14";

/// The query returns each requested track's medium, side, label and pause
/// boundary in the order of the ids, as one list across releases: it labels
/// each vinyl side with a letter and marks the pause at the side's end as a
/// side pause, it labels each CD with its disc number and marks the pause at
/// its end as a disc pause, and it skips a track the library does not hold.
#[tokio::test]
async fn track_infos_follow_the_ids_asked_across_releases_and_leave_out_the_missing() {
    use bae_types::mediums::ReleaseMedium;
    use bae_types::pressing::Medium;
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let medium = |release: &str, position: u16, carrier, sides: u8| {
        let mut row = bae_records::DbReleaseMedium::new_test(release);
        row.id = format!("{release}-medium-{position}");
        row.position = std::num::NonZeroU16::new(position).unwrap();
        row.medium = ReleaseMedium {
            carrier: Some(carrier),
            sides: std::num::NonZeroU8::new(sides).unwrap(),
        };
        row
    };
    bae_records::test_fixtures::library::RecordsFixture::new()
        .artist(PERSON_A, "Artist Name")
        .album(INFO_ALBUM, "Album Title", None, &[PERSON_A])
        .release(INFO_ALBUM, INFO_RECORD)
        .tracks(
            INFO_RECORD,
            &[
                (INFO_SIDE_A, "Side A Track"),
                (INFO_SIDE_B, "Side B Track"),
                (INFO_SIDE_C, "Side C Track"),
            ],
        )
        .release(INFO_ALBUM, INFO_DISCS)
        .tracks(INFO_DISCS, &[(INFO_SECOND_DISC, "Second Disc Track")])
        .edit(|rows| {
            rows.mediums = vec![
                medium(INFO_RECORD, 1, Medium::Vinyl, 2),
                medium(INFO_RECORD, 2, Medium::Vinyl, 1),
                medium(INFO_DISCS, 1, Medium::Cd, 1),
                medium(INFO_DISCS, 2, Medium::Cd, 1),
            ];
            for track in &mut rows.tracks {
                let (position, side, medium) = match track.id.as_str() {
                    INFO_SIDE_A => (INFO_RECORD, 1, 1),
                    INFO_SIDE_B => (INFO_RECORD, 2, 1),
                    INFO_SIDE_C => (INFO_RECORD, 1, 2),
                    _ => (INFO_DISCS, 1, 2),
                };
                track.medium_id = format!("{position}-medium-{medium}");
                track.side = std::num::NonZeroU8::new(side).unwrap();
            }
        })
        .write(&bae_records::test_fixtures::test_records(&db))
        .await;

    let mut follow = subscribe_playback_track_infos(
        &db,
        vec![
            INFO_SECOND_DISC.to_string(),
            INFO_GONE.to_string(),
            INFO_SIDE_B.to_string(),
            INFO_SIDE_C.to_string(),
            INFO_SIDE_A.to_string(),
        ],
    );
    let infos = follow.next_inline().await.expect("the read runs").result.unwrap();

    let facts: Vec<_> = infos
        .iter()
        .map(|info| (info.track_id.as_str(), info.side.clone().expect("a carrier with sides")))
        .collect();
    use bae_types::mediums::TrackSide;
    let sided = |letter: &str| TrackSide::Sided { side_letter: letter.to_string() };
    assert_eq!(
        facts,
        [
            (INFO_SECOND_DISC, TrackSide::Disc { disc: 2 }),
            (INFO_SIDE_B, sided("B")),
            (INFO_SIDE_C, sided("C")),
            (INFO_SIDE_A, sided("A")),
        ]
    );
}
