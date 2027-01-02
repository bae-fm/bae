use super::*;

use crate::service::tests::*;

/// What an ended service's parts sent reaches no later service, however late
/// it arrives, while the handle's commands reach it in order. Sabotage: serve
/// own commands whatever their number, and the halt reaches the fresh service.
#[tokio::test]
async fn a_service_reads_none_of_what_an_ended_service_sent_itself() {
    let (ended, mut messages) = OwnCommands::channel();
    let fresh = ended.of_the_next_service();
    dispatch_command(&ended, PlaybackCommand::HaltOnError);
    ended.channel.send(PlaybackMessage::asked(PlaybackCommand::Pause, &ended.changes)).unwrap();
    dispatch_command(&ended, PlaybackCommand::OutputInvalidated);
    dispatch_command(&fresh, PlaybackCommand::Stop);

    let first = next_command(&mut messages, fresh.service).await;
    assert!(matches!(first, Some((PlaybackCommand::Pause, _))), "{first:?}");
    let second = next_command(&mut messages, fresh.service).await;
    assert!(matches!(second, Some((PlaybackCommand::Stop, _))), "{second:?}");
}

/// A decoder left from an ended service can still fail after the restart; its
/// failure reaches no later service, so it does not halt the fresh one.
/// Sabotage: send the failure unnumbered, and the fresh service reads it.
#[tokio::test]
async fn a_decoder_left_by_an_ended_service_does_not_fail_the_fresh_one() {
    let (ended, mut messages) = OwnCommands::channel();
    let fresh = ended.of_the_next_service();
    let leftover = crate::stream_pipeline::DecodeFailureReport::TellService { commands: ended };
    leftover.decode_failed(&std::sync::atomic::AtomicBool::new(false), "the decode broke");
    dispatch_command(&fresh, PlaybackCommand::Stop);

    let first = next_command(&mut messages, fresh.service).await;
    assert!(matches!(first, Some((PlaybackCommand::Stop, _))), "{first:?}");
}

/// A fresh service plays at the level and repeats as the library says, though
/// the resume row is empty, as it is after a stop.
#[tokio::test]
async fn a_fresh_service_plays_at_the_level_and_repeat_mode_of_a_stopped_queue() {
    let (store, mut service, _progress) = seeded_playback_service(&[]).await;
    let db = store.store();
    crate::tables::PlaybackQueueTables::new(db.clone())
        .set_repeat(RepeatMode::Track)
        .await
        .unwrap();
    crate::tables::level::set_volume(db, crate::Volume::new(0.3).unwrap()).await.unwrap();

    service.restore_saved_playback().await;

    assert_eq!(service.playback_queue.repeat_mode().await.unwrap(), RepeatMode::Track);
    assert!(service.take_up_level().await);
    assert_eq!(service.audio_output.get_volume(), 0.3);
    crate::tables::level::set_muted(db, true).await.unwrap();
    assert!(service.take_up_level().await);
    assert_eq!(service.audio_output.get_volume(), 0.0);
}
