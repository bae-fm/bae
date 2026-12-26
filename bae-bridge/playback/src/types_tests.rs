use super::*;
use bae_bridge_shared::{BridgeCountdown, BridgeSideHeading};

#[test]
fn pregap_clock_crosses_the_bridge_in_both_time_modes() {
    let elapsed_mode = bridge_seek_bar(-1_001, Some(100_000), false);
    let remaining_mode = bridge_seek_bar(-1_001, Some(100_000), true);

    assert_eq!(remaining_mode.leading, elapsed_mode.leading);
    assert!(elapsed_mode.leading.negative);
    assert_eq!(elapsed_mode.leading.minutes, 0);
    assert_eq!(elapsed_mode.leading.seconds, 2);
}

#[test]
fn side_pause_prompt_carries_the_ended_disc_and_a_countdown_to_the_next() {
    use bae_playback::{PlaybackSideCountdown, PlaybackSidePausePrompt};

    let resumes_at = bae_util::timestamp::parse_rfc3339("2026-01-01T00:00:05Z").unwrap();
    let prompt = BridgeSidePausePrompt::from_core(PlaybackSidePausePrompt {
        id: "next:disc 1".to_string(),
        ended: bae_types::mediums::SideHeading::Disc { disc: 1 },
        countdown: Some(PlaybackSideCountdown { resumes_at }),
    });

    assert_eq!(
        prompt,
        BridgeSidePausePrompt {
            id: "next:disc 1".to_string(),
            ended: BridgeSideHeading::Disc { disc: 1 },
            countdown: Some(BridgeCountdown {
                key: "core.playback.pause.disc_ended.countdown".to_string(),
                until: std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_767_225_605),
            }),
        }
    );
}

/// What a drag over the queue does.
mod queue_drop {
    use super::*;
    use BridgeQueueLane::{Context, Manual};

    /// A heading, three Up Next rows, a heading, four context rows.
    const LAYOUT: BridgeQueueLayout = BridgeQueueLayout {
        manual: BridgeQueueLaneRows { start: 1, count: 3 },
        context: Some(BridgeQueueLaneRows { start: 5, count: 4 }),
    };

    fn row(lane: BridgeQueueLane) -> BridgeQueuePayload {
        BridgeQueuePayload::Entry { lane }
    }

    fn reorder(lane: BridgeQueueLane, gap: u32, line: u32) -> Option<BridgeQueueDrop> {
        Some(BridgeQueueDrop::Reorder { lane, gap, line })
    }

    fn insert(gap: u32, line: u32) -> Option<BridgeQueueDrop> {
        Some(BridgeQueueDrop::Insert { gap, line })
    }

    /// What `payload` does with the pointer on the upper half of table row
    /// `row`, so that the gap is above that row.
    fn drop_before(payload: BridgeQueuePayload, row: u32) -> Option<BridgeQueueDrop> {
        drop_on(payload, row, 0.25)
    }

    fn drop_on(payload: BridgeQueuePayload, row: u32, share_above: f64) -> Option<BridgeQueueDrop> {
        let under = BridgeQueueRowUnderPointer { row, share_above };
        bridge_queue_drop(LAYOUT, payload, Some(under), false)
    }

    #[test]
    fn manual_reorder() {
        // The line is over the gap before the third row.
        assert_eq!(drop_before(row(Manual), 3), reorder(Manual, 2, 3));
    }

    #[test]
    fn clamps_to_the_lane() {
        assert_eq!(drop_before(row(Context), 100), reorder(Context, 4, 9));
    }

    #[test]
    fn context_row_into_manual() {
        assert_eq!(drop_before(row(Context), 3), insert(2, 3));
        // Past the Up Next rows, over the context heading, it goes last.
        assert_eq!(drop_before(row(Context), 4), insert(3, 4));
    }

    #[test]
    fn manual_row_stays_in_its_lane() {
        assert_eq!(drop_before(row(Manual), 7), reorder(Manual, 3, 4));
    }

    #[test]
    fn external_tracks() {
        assert_eq!(drop_before(BridgeQueuePayload::Tracks, 2), insert(1, 2));
        assert_eq!(drop_before(BridgeQueuePayload::Tracks, 6), None);
    }

    #[test]
    fn the_gap_changes_at_a_rows_middle() {
        assert_eq!(drop_on(row(Manual), 2, 0.49), reorder(Manual, 1, 2));
        assert_eq!(drop_on(row(Manual), 2, 0.5), reorder(Manual, 2, 3));
    }

    #[test]
    fn below_the_last_row_the_gap_is_the_lanes_end() {
        let below = |layout, payload| bridge_queue_drop(layout, payload, None, false);
        assert_eq!(below(LAYOUT, row(Context)), reorder(Context, 4, 9));
        assert_eq!(below(LAYOUT, row(Manual)), reorder(Manual, 3, 4));
        assert_eq!(below(LAYOUT, BridgeQueuePayload::Tracks), None);
        // Without a context lane, Up Next's end is the table's.
        let up_next_alone = BridgeQueueLayout { context: None, ..LAYOUT };
        assert_eq!(below(up_next_alone, BridgeQueuePayload::Tracks), insert(3, 4));
    }

    #[test]
    fn up_next_takes_no_insert_during_its_move() {
        let during = |payload| {
            let under = BridgeQueueRowUnderPointer { row: 2, share_above: 0.25 };
            bridge_queue_drop(LAYOUT, payload, Some(under), true)
        };
        assert_eq!(during(BridgeQueuePayload::Tracks), None);
        assert_eq!(during(row(Context)), None);
        // A reorder is no insert.
        assert_eq!(during(row(Manual)), reorder(Manual, 1, 2));
    }

    fn move_gap(above: Option<&str>, below: Option<&str>) -> Option<BridgeQueueGap> {
        bridge_queue_move_gap("e1".into(), above.map(Into::into), below.map(Into::into))
    }

    #[test]
    fn a_gap_beside_the_dragged_entry_names_no_move() {
        assert_eq!(move_gap(Some("e1"), Some("e2")), None);
        assert_eq!(move_gap(Some("e0"), Some("e1")), None);
    }

    #[test]
    fn a_gap_between_unread_rows_names_no_move() {
        assert_eq!(move_gap(None, None), None);
        // One side that is read names the place.
        assert_eq!(move_gap(Some("e0"), None), bridge_queue_gap(Some("e0".into()), None));
    }
}
