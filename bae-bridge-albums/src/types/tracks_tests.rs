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

#[test]
fn track_group_carries_its_side_and_time() {
    use bae_types::mediums::{SideHeading, TrackPosition};

    use bae_bridge_shared::BridgeSideHeading;

    let cases = [
        (
            Some(SideHeading::Sided { side_letter: "A".to_string() }),
            TrackPosition::Sided { side_letter: "A".to_string(), number: 1 },
            Some(BridgeSideHeading::Sided { side_letter: "A".to_string() }),
        ),
        (
            Some(SideHeading::Disc { disc: 2 }),
            TrackPosition::Disc { disc: 2, number: 1 },
            Some(BridgeSideHeading::Disc { disc: 2 }),
        ),
        (None, TrackPosition::Flat { number: 1 }, None),
    ];

    for (source_heading, position, heading) in cases {
        let group = BridgeTrackGroup::from_raw(
            bae_records::DbTrackGroup {
                heading: source_heading,
                tracks: vec![track_row(position, 187_000)],
                total_duration_ms: 187_000,
                displayed_duration_ms: Some(187_000),
                second_column_start: None,
            },
            false,
        );
        assert_eq!(group.heading, heading);
        assert_eq!(
            group.total_duration,
            Some(bae_bridge_shared::BridgeDurationUnits::MinutesOnly { minutes: 3 })
        );
    }
}

#[test]
fn track_precomputes_duration_clock() {
    use bae_types::mediums::TrackPosition;

    // A track's length renders as a clock.
    let present =
        BridgeTrack::from_raw(track_row(TrackPosition::Flat { number: 1 }, 187_000), false);
    let clock = present.duration_clock;
    assert_eq!((clock.minutes, clock.seconds), (3, 7));
}
