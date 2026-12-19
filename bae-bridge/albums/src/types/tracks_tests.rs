use super::*;

fn track_row(
    position: bae_types::mediums::TrackPosition,
    duration_ms: u64,
) -> bae_records::DbTrackWithPeople {
    bae_records::DbTrackWithPeople {
        id: "track-1".to_string(),
        title: "Track".to_string(),
        duration_ms,
        position,
        artists: Vec::new(),
        shown_people: Vec::new(),
        rating: bae_views::album_detail::TrackRating::Hidden,
    }
}

/// A group of one track three minutes and seven seconds long carries
/// `heading` and its total in whole minutes.
fn group_carries_heading_and_time(
    source_heading: Option<bae_types::mediums::SideHeading>,
    position: bae_types::mediums::TrackPosition,
    heading: Option<bae_bridge_shared::BridgeSideHeading>,
) {
    let group = BridgeTrackGroup::from_raw(
        bae_records::DbTrackGroup {
            heading: source_heading,
            tracks: vec![track_row(position, 187_000)],
            total_duration_ms: 187_000,
            displayed_duration_ms: Some(187_000),
            second_column_start: None,
        },
        false,
        None,
    );
    assert_eq!(group.heading, heading);
    assert_eq!(
        group.total_duration,
        Some(bae_bridge_shared::BridgeDurationUnits::MinutesOnly { minutes: 3 })
    );
}

#[test]
fn a_sided_track_group_carries_its_side_and_time() {
    use bae_types::mediums::{SideHeading, TrackPosition};

    group_carries_heading_and_time(
        Some(SideHeading::Sided { side_letter: "A".to_string() }),
        TrackPosition::Sided { side_letter: "A".to_string(), number: 1 },
        Some(bae_bridge_shared::BridgeSideHeading::Sided { side_letter: "A".to_string() }),
    );
}

#[test]
fn a_disc_track_group_carries_its_disc_and_time() {
    use bae_types::mediums::{SideHeading, TrackPosition};

    group_carries_heading_and_time(
        Some(SideHeading::Disc { disc: 2 }),
        TrackPosition::Disc { disc: 2, number: 1 },
        Some(bae_bridge_shared::BridgeSideHeading::Disc { disc: 2 }),
    );
}

#[test]
fn a_flat_track_group_carries_its_time_and_no_heading() {
    use bae_types::mediums::TrackPosition;

    group_carries_heading_and_time(None, TrackPosition::Flat { number: 1 }, None);
}

#[test]
fn track_precomputes_duration_clock() {
    use bae_types::mediums::TrackPosition;

    // A track's length renders as a clock.
    let present =
        BridgeTrack::from_raw(track_row(TrackPosition::Flat { number: 1 }, 187_000), false, None);
    let clock = present.duration_clock;
    assert_eq!((clock.minutes, clock.seconds), (3, 7));
}
