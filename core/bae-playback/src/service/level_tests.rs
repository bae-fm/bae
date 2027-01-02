//! The volume and the mute as the service changes them: what the output and a
//! receiver play at, what the library has, and what a failed write or read
//! leaves.

use super::*;
use crate::service::remote_session_tests::{remote_connect, remote_connect_to};
use crate::service::tests::*;
use crate::tables::{playback_level, PlaybackLevel};

fn at(level: f32) -> crate::Volume {
    crate::Volume::new(level).expect("a level")
}

/// The level the library under `home` has, which the slider shows and the next
/// start plays at.
async fn stored(home: &SeededStore) -> (f32, bool) {
    let PlaybackLevel { volume, is_muted } = playback_level(home.store()).await.unwrap();
    (volume.get(), is_muted)
}

/// A service playing a track on this device at 0.6, and its library.
async fn playing_at_60_percent() -> (SeededStore, PlaybackService, crate::progress::ProgressReceiver)
{
    let (home, mut service, progress_rx) = test_playback_service().await;
    service.slot =
        active_slot(test_prepared_track(TRACK_T, create_sparse_buffer(1_024)), TrackPhase::Playing);
    service.set_volume(at(0.6)).await.expect("the volume is written");
    (home, service, progress_rx)
}

fn is_playing(service: &PlaybackService) -> bool {
    matches!(&service.slot, PlaybackSlot::Active(cur) if matches!(cur.phase, TrackPhase::Playing))
}

/// A volume that can't be written changes nothing: the sound, the slider's row
/// and the next start keep the old level, the caller hears the database
/// failure, and the song plays on. Sabotage: set the output before the write,
/// and it plays at the level the library doesn't have.
#[tokio::test]
async fn a_volume_that_cannot_be_written_leaves_the_old_level_playing() {
    let (home, mut service, mut progress_rx) = playing_at_60_percent().await;
    crate::tables::fail_level_writes_for_test(home.directory());

    let answer = service.set_volume(at(0.2)).await;

    assert!(matches!(answer, Err(SetVolumeError::Level(_))), "{answer:?}");
    assert_eq!(service.audio_output.get_volume(), 0.6);
    assert_eq!(stored(&home).await, (0.6, false));
    assert!(is_playing(&service), "the song plays on");
    assert!(!drained_a_playback_error(&mut progress_rx), "nothing tells playback to halt");
}

/// A mute that can't be written leaves the sound on, and says so.
#[tokio::test]
async fn a_mute_that_cannot_be_written_leaves_the_sound_on() {
    let (home, mut service, mut progress_rx) = playing_at_60_percent().await;
    crate::tables::fail_level_writes_for_test(home.directory());

    let answer = service.set_muted(true).await;

    assert!(matches!(answer, Err(SetVolumeError::Level(_))), "{answer:?}");
    assert_eq!(service.audio_output.get_volume(), 0.6);
    assert_eq!(stored(&home).await, (0.6, false));
    assert!(is_playing(&service), "the song plays on");
    assert!(!drained_a_playback_error(&mut progress_rx), "nothing tells playback to halt");
}

/// A level asked for past full or below silent is held to that range where it
/// is set, so the output and the library have one level in range.
#[tokio::test]
async fn a_level_out_of_range_is_held_to_silent_and_full_where_it_is_set() {
    let (home, mut service, _progress_rx) = test_playback_service().await;
    for (asked, held) in [(1.5, 1.0), (-0.5, 0.0)] {
        service.set_volume(at(asked)).await.unwrap();
        assert_eq!(service.audio_output.get_volume(), held);
        assert_eq!(stored(&home).await, (held, false));
    }
}

/// A slider drag moves the output at every step and writes nothing; the level
/// it ends on is the one write of the row.
#[tokio::test]
async fn a_volume_drag_moves_the_output_and_writes_only_where_it_ends() {
    let (home, mut service, _progress_rx) = test_playback_service().await;
    for step in 1..=20 {
        let level = step as f32 / 20.0 * 0.5;
        service.drag_volume(at(level));
        assert_eq!(service.audio_output.get_volume(), level);
    }
    assert_eq!(stored(&home).await, (1.0, false));
    service.set_volume(at(0.5)).await.unwrap();
    assert_eq!(stored(&home).await, (0.5, false));
}

/// A drag whose drop can't be written puts this device and the receiver back at
/// the level from before it. Sabotage: leave the output where the drag ended,
/// and both play at a level the slider doesn't show.
#[tokio::test]
async fn a_drop_that_cannot_be_written_puts_the_output_and_the_receiver_back() {
    let (home, mut service, device, _progress_rx) = remote_over_fake().await;
    service.set_volume(at(0.6)).await.unwrap();
    crate::tables::fail_level_writes_for_test(home.directory());

    service.drag_volume(at(0.2));
    assert!(wait_until(&device, |s| s.volumes.last() == Some(&0.2)), "the drag is heard");
    let answer = service.set_volume(at(0.25)).await;

    assert!(matches!(answer, Err(SetVolumeError::Level(_))), "{answer:?}");
    assert!(wait_until(&device, |s| s.volumes.last() == Some(&0.6)), "the receiver goes back");
    assert_eq!(service.audio_output.get_volume(), 0.6);
    assert_eq!(stored(&home).await, (0.6, false));
}

/// A drag that raises a muted output is heard at once, and the drop's one write
/// lifts the mute.
#[tokio::test]
async fn a_drag_of_a_muted_output_is_heard_at_once_and_unmutes_at_the_drop() {
    let (home, mut service, _progress_rx) = playing_at_60_percent().await;
    service.set_muted(true).await.unwrap();
    assert_eq!(service.audio_output.get_volume(), 0.0);

    service.drag_volume(at(0.3));
    assert_eq!(service.audio_output.get_volume(), 0.3);
    assert_eq!(stored(&home).await, (0.6, true), "the drag has written nothing");

    service.set_volume(at(0.35)).await.unwrap();
    assert_eq!(service.audio_output.get_volume(), 0.35);
    assert_eq!(stored(&home).await, (0.35, false));
}

/// A drag that ends with no drop leaves a muted player silent, here and on a
/// receiver. Sabotage: go back to the row's volume without its mute, and the
/// muted player is heard.
#[tokio::test]
async fn a_cancelled_drag_of_a_muted_output_leaves_it_silent() {
    let (home, mut service, device, _progress_rx) = remote_over_fake().await;
    service.set_volume(at(0.6)).await.unwrap();
    service.set_muted(true).await.unwrap();

    service.drag_volume(at(0.3));
    assert!(wait_until(&device, |s| s.volumes.last() == Some(&0.3)), "the drag is heard");
    service.end_volume_drag().await;

    assert!(wait_until(&device, |s| s.volumes.last() == Some(&0.0)), "the receiver is silent");
    assert_eq!(service.audio_output.get_volume(), 0.0);
    assert_eq!(stored(&home).await, (0.6, true));

    service.set_muted(false).await.unwrap();
    assert_eq!(service.audio_output.get_volume(), 0.6);
}

/// A track that starts during a drag plays where the slider is, not at the
/// level from before the drag.
#[tokio::test]
async fn a_play_during_a_drag_plays_where_the_slider_is() {
    let (_home, mut service, _progress_rx) = playing_at_60_percent().await;
    service.drag_volume(at(0.1));

    assert!(service.take_up_level().await);

    assert_eq!(service.audio_output.get_volume(), 0.1);
}

/// A receiver that takes no volume takes the slider's place, which ends a drag
/// under way. Sabotage: keep the drag, and playback that comes back to this
/// device plays where the drag was.
#[tokio::test]
async fn a_receiver_that_takes_no_volume_ends_a_drag() {
    let (home, mut service, _cast, _progress_rx) = remote_over_fake().await;
    service.set_volume(at(0.6)).await.unwrap();
    service.drag_volume(at(0.3));
    let channel = crate::renderer::channel::FakeChannel::new();
    let receiver = crate::renderer::CastReceiver { takes_volume: false, ..test_device() };

    service.handle_play_on(remote_connect_to(receiver, channel)).await;
    service.handle_stop_remote().await;

    assert_eq!(service.audio_output.get_volume(), 0.6);
    assert_eq!(stored(&home).await, (0.6, false));
}

/// When the level from before a cancelled drag can't be read, the song plays on
/// where the drag left it, and nothing tells playback to halt.
#[tokio::test]
async fn a_cancelled_drag_with_no_level_to_read_plays_on() {
    let (home, mut service, mut progress_rx) = playing_at_60_percent().await;
    service.drag_volume(at(0.3));
    crate::tables::lose_playback_level_for_test(home.directory());

    service.end_volume_drag().await;

    assert!(is_playing(&service), "the song plays on");
    assert!(!drained_a_playback_error(&mut progress_rx), "nothing tells playback to halt");
    assert_eq!(service.audio_output.get_volume(), 0.3);
}

/// Playback that comes back from a receiver needs the level for this device's
/// output: when it can't be read, playback stops with the error and the output
/// is not at full volume. Sabotage: come back without reading the level, and
/// the track loads.
#[tokio::test]
async fn coming_back_from_a_receiver_with_no_level_to_read_stops_playback() {
    let (home, mut service, _device, mut progress_rx) = remote_over_fake().await;
    service.set_volume(at(0.2)).await.unwrap();
    crate::tables::lose_playback_level_for_test(home.directory());

    service.handle_stop_remote().await;

    assert!(matches!(service.slot, PlaybackSlot::Stopped), "nothing is loaded");
    assert!(drained_a_playback_error(&mut progress_rx), "the failure reaches the person");
    assert_eq!(service.audio_output.get_volume(), 0.2);
}

/// A receiver starts at the level the person hears, so with none to read
/// playback doesn't go to it.
#[tokio::test]
async fn a_receiver_gets_no_playback_while_the_level_cannot_be_read() {
    let (home, mut service, mut progress_rx) = playing_at_60_percent().await;
    crate::tables::lose_playback_level_for_test(home.directory());
    let channel = crate::renderer::channel::FakeChannel::new();
    let device = channel.state.clone();

    service.handle_play_on(remote_connect(channel)).await;

    assert!(!service.renderer.is_remote());
    assert!(matches!(service.slot, PlaybackSlot::Stopped), "playback stops");
    assert!(device.lock().unwrap().volumes.is_empty(), "the receiver is set to no level");
    assert!(drained_a_playback_error(&mut progress_rx), "the failure reaches the person");
}
