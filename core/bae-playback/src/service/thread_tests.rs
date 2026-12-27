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

/// A fresh service says that it isn't muted when the kept level isn't: the row
/// still says muted when a full disk kept the ended service's unmute from being
/// stored. Sabotage: announce only a mute, and the screens show one while the
/// sound plays.
#[tokio::test]
async fn a_fresh_service_says_the_kept_level_is_unmuted() {
    let (_store, mut service, mut progress_rx) = seeded_playback_service(&[]).await;

    service.restore_saved_playback().await;

    let announced = std::iter::from_fn(|| progress_rx.try_recv().ok()).find_map(|p| match p {
        PlaybackProgress::MuteChanged { is_muted } => Some(is_muted),
        _ => None,
    });
    assert_eq!(announced, Some(false));
}

/// A fresh service takes up the repeat mode and the level the tables and rows
/// hold though the resume row is empty, as it is after a stop. Sabotage: read
/// them only with a resume row, and it plays at full volume under a screen
/// showing the person's level.
#[tokio::test]
async fn a_fresh_service_takes_up_the_repeat_mode_and_level_of_a_stopped_queue() {
    let (store, mut service, _progress) = seeded_playback_service(&[]).await;
    let db = store.store();
    crate::tables::PlaybackQueueTables::new(db.clone())
        .set_repeat(RepeatMode::Track)
        .await
        .unwrap();
    let mut row = crate::tables::PlaybackNowRow::new(db.clone()).await.unwrap();
    row.apply(&crate::progress::PlaybackChange::Volume(0.3)).await.unwrap();
    row.apply(&crate::progress::PlaybackChange::Muted(true)).await.unwrap();
    row.keep_level().await.unwrap();

    service.restore_saved_playback().await;

    assert_eq!(service.playback_queue.repeat_mode(), RepeatMode::Track);
    assert_eq!(
        service.volume,
        OutputVolume::Muted { level: crate::Volume::new(0.3).expect("a level") }
    );
}
