//! A device's position and its play in history between its statuses: worked
//! out from the last status, its rate and when it arrived.

use std::time::Duration;

use super::*;
use crate::renderer::{ReceiverRate, ReceiverStatus, RendererPlayerState, RendererSessionEvent};
use crate::service::tests::*;
use crate::PlaybackClock;

fn playing_at(seconds: u64, rate: Option<f64>) -> ReceiverStatus {
    ReceiverStatus {
        player_state: RendererPlayerState::Playing,
        position: Some(Duration::from_secs(seconds)),
        duration: None,
        volume: Some(1.0),
        rate: rate.map(|rate| ReceiverRate::new(rate).unwrap()),
    }
}

/// A service playing remotely over a fake device, on a clock only the test
/// moves.
async fn on_a_manual_clock() -> (
    SeededStore,
    PlaybackService,
    Arc<crate::ManualPlaybackClock>,
    tokio_mpsc::UnboundedReceiver<PlaybackProgress>,
) {
    let (home, mut service, _device, rx) = remote_over_fake().await;
    let clock = Arc::new(crate::ManualPlaybackClock::new(test_clock_start()));
    service.clock = clock.clone();
    (home, service, clock, rx)
}

async fn hear(service: &mut PlaybackService, status: ReceiverStatus) {
    let observed_at = service.clock.now();
    let session = super::remote_session_tests::live_session(service);
    service
        .handle_remote_event(RendererSessionEvent::Status { session, status, observed_at })
        .await;
}

/// The position updates `rx` holds, in track time, each with how it moves on.
fn updates(rx: &mut tokio_mpsc::UnboundedReceiver<PlaybackProgress>) -> Vec<(i64, PositionMotion)> {
    let mut shown = Vec::new();
    while let Ok(progress) = rx.try_recv() {
        if let PlaybackProgress::PositionUpdate { position_ms, motion, .. } = progress {
            shown.push((position_ms, motion));
        }
    }
    shown
}

/// A status is a position the device moves on from only while it plays and
/// states how fast.
#[tokio::test]
async fn a_status_moves_on_only_while_the_device_plays_at_a_stated_rate() {
    let (_home, mut service, _clock, mut rx) = on_a_manual_clock().await;
    updates(&mut rx);

    hear(&mut service, playing_at(30, Some(1.0))).await;
    assert_eq!(updates(&mut rx), [(30_000, PositionMotion::Receiver)]);

    hear(&mut service, playing_at(31, None)).await;
    assert_eq!(updates(&mut rx), [(31_000, PositionMotion::Held)]);

    hear(
        &mut service,
        ReceiverStatus { player_state: RendererPlayerState::Paused, ..playing_at(32, Some(1.0)) },
    )
    .await;
    assert_eq!(updates(&mut rx), [(32_000, PositionMotion::Held)]);
}

/// A device may send no status for minutes while it plays, so a pause says
/// where it has got to since the last one.
#[tokio::test]
async fn a_pause_between_statuses_says_where_the_device_has_got_to() {
    let (_home, mut service, clock, mut rx) = on_a_manual_clock().await;
    hear(&mut service, playing_at(30, Some(1.0))).await;
    updates(&mut rx);
    clock.advance(Duration::from_secs(5));

    service.pause().await;

    assert_eq!(updates(&mut rx), [(35_000, PositionMotion::Held)]);
    clock.advance(Duration::from_secs(60));
    service.resume().await;
    assert_eq!(
        service.current_track_position().expect("a current track").1,
        StreamPosition::from_millis(35_000),
        "the status from before the pause counts none of the pause"
    );
}

#[tokio::test]
async fn a_seek_works_nothing_out_from_the_status_before_it() {
    let (_home, mut service, clock, _rx) = on_a_manual_clock().await;
    hear(&mut service, playing_at(30, Some(1.0))).await;
    service.seek(StreamPosition::from_millis(90_000)).await;
    clock.advance(Duration::from_secs(2));

    assert_eq!(
        service.current_track_position().expect("a current track").1,
        StreamPosition::from_millis(90_000),
        "the old status would pull the position back to before the seek"
    );
}

/// How long after `start` the play is due to count as played, from the
/// service's deadline.
fn due_after(service: &PlaybackService, start: time::UtcDateTime) -> Duration {
    Duration::try_from(service.audible_deadline().expect("the play is due to count") - start)
        .expect("after the start")
}

#[tokio::test]
async fn a_play_counts_when_the_clock_reaches_its_deadline_and_not_before() {
    let (_home, mut service, clock, _rx) = on_a_manual_clock().await;
    hear(&mut service, playing_at(0, Some(1.0))).await;
    let start = clock.now();
    let wait = due_after(&service, start);
    assert!(wait > Duration::ZERO);
    assert!(service.profiles.history().await.unwrap().is_empty());

    clock.advance(wait - Duration::from_millis(1));
    service.observe_remote_now();
    service.checkpoint_listening().await;
    assert!(service.profiles.history().await.unwrap().is_empty(), "a millisecond early");
    assert_eq!(service.audible_deadline(), Some(start + time::Duration::try_from(wait).unwrap()));

    clock.advance(Duration::from_millis(1));
    service.observe_remote_now();
    service.checkpoint_listening().await;
    assert_eq!(service.profiles.history().await.unwrap().len(), 1, "at the deadline");
    assert_eq!(service.audible_deadline(), None);
}

#[tokio::test]
async fn at_half_speed_a_play_takes_twice_as_long_to_count() {
    let (_home, mut service, clock, _rx) = on_a_manual_clock().await;
    hear(&mut service, playing_at(0, Some(1.0))).await;
    let full = due_after(&service, clock.now());

    hear(&mut service, playing_at(0, Some(0.5))).await;
    assert_eq!(due_after(&service, clock.now()), full * 2);
}

#[tokio::test]
async fn a_play_that_starts_in_the_pregap_counts_once_the_track_body_has_played() {
    let (_home, mut service, clock, _rx) = on_a_manual_clock().await;
    hear(&mut service, playing_at(0, Some(1.0))).await;
    let without_pregap = due_after(&service, clock.now());

    if let PlaybackSlot::Active(cur) = &mut service.slot {
        cur.prepared.timeline =
            TrackTimeline::new(cur.prepared.timeline.duration(), Duration::from_secs(6));
    }
    hear(&mut service, playing_at(4, Some(1.0))).await;
    assert_eq!(
        due_after(&service, clock.now()),
        Duration::from_secs(2) + without_pregap,
        "two seconds to the body, then what a play needs"
    );
}

#[tokio::test]
async fn stopping_between_statuses_saves_what_was_heard_up_to_the_stop() {
    let (_home, mut service, clock, _rx) = on_a_manual_clock().await;
    hear(&mut service, playing_at(0, Some(1.0))).await;
    clock.advance(Duration::from_secs(40));

    service.stop().await;

    let rows = service.profiles.history().await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].played, Duration::from_secs(40));
}
