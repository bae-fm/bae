use super::timeline::TimelineFold;
use super::{PlaybackPositions, PlaybackProgress, ProgressReceiver};
use bae_util::task_failure::caught_sync;
use std::sync::{Arc, Mutex, PoisonError};
use tokio::sync::mpsc as tokio_mpsc;
#[cfg(any(test, feature = "test-utils"))]
use tokio::sync::watch;
use tracing::{error, info};
/// Fans one progress stream out to every subscriber, puts what playback is
/// doing into the device's `playback_now` row, and folds the stream into the
/// positions and the timeline they make, which it puts into the device's
/// `playback_timeline` row as it changes.
#[derive(Clone)]
pub struct PlaybackProgressHandle {
    subscriptions: Arc<Mutex<Vec<tokio_mpsc::UnboundedSender<PlaybackProgress>>>>,
    #[cfg(any(test, feature = "test-utils"))]
    positions: watch::Receiver<PlaybackPositions>,
}

/// Every progress event playback reports from the moment it was asked for,
/// none dropped, from the [`PlaybackProgressHandle`] that made it. Dropping
/// it unsubscribes.
pub struct PlaybackProgressFeed(tokio_mpsc::UnboundedReceiver<PlaybackProgress>);

impl PlaybackProgressFeed {
    /// The next event, or `None` once playback has stopped running.
    pub async fn recv(&mut self) -> Option<PlaybackProgress> {
        self.0.recv().await
    }

    /// The next event already reported, without waiting.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn try_recv(&mut self) -> Result<PlaybackProgress, tokio_mpsc::error::TryRecvError> {
        self.0.try_recv()
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl bae_util::test_channels::EventReader<PlaybackProgress> for PlaybackProgressFeed {
    fn recv(&mut self) -> impl std::future::Future<Output = Option<PlaybackProgress>> {
        self.0.recv()
    }
}

/// The positions the fan-out folds, as a test watches them, from the
/// [`PlaybackProgressHandle`] that made it.
#[cfg(any(test, feature = "test-utils"))]
pub struct PlaybackPositionsWatch(watch::Receiver<PlaybackPositions>);

#[cfg(any(test, feature = "test-utils"))]
impl PlaybackPositionsWatch {
    /// The positions now; the value seen from here on.
    pub fn positions(&mut self) -> PlaybackPositions {
        self.0.borrow_and_update().clone()
    }

    /// Whether the positions changed since they were last seen; an error
    /// once playback has stopped running.
    #[cfg(test)]
    pub(crate) fn has_changed(&self) -> Result<bool, watch::error::RecvError> {
        self.0.has_changed()
    }

    /// Wait until the positions satisfy `done`, and return them; an error
    /// once playback has stopped running.
    pub async fn wait_for(
        &mut self,
        done: impl FnMut(&PlaybackPositions) -> bool,
    ) -> Result<PlaybackPositions, watch::error::RecvError> {
        Ok(self.0.wait_for(done).await?.clone())
    }
}

impl PlaybackProgressHandle {
    /// Spawn the fan-out task that takes each event from `progress_rx` in
    /// order: it puts the change the event makes to what playback is doing
    /// into `row`, folds the event into the positions and, read at `clock`'s
    /// now, the timeline, putting a timeline that changed into
    /// `timeline_row`, then forwards it to every live subscriber. A changed
    /// volume or mute is also kept for the next start. A panic folding one
    /// event, a level that can't be kept, or a failed put of the timeline is
    /// reported through `diagnostics`, and the fan-out forwards that event and
    /// serves the next. A failed put of `row` is a playback failure: it is
    /// reported through `diagnostics`, put as the failure when that works, and
    /// forwarded as a `PlaybackError` after the event it could not put, which
    /// halts the service as any playback error does.
    pub(crate) fn new(
        mut progress_rx: ProgressReceiver,
        runtime_handle: tokio::runtime::Handle,
        clock: crate::PlaybackClockRef,
        mut row: crate::tables::PlaybackNowRow,
        timeline_row: crate::tables::PlaybackTimelineRow,
        diagnostics: bae_diagnostics::Diagnostics,
    ) -> Self {
        let subscriptions: Arc<Mutex<Vec<tokio_mpsc::UnboundedSender<PlaybackProgress>>>> =
            Arc::new(Mutex::new(Vec::new()));
        let subscriptions_clone = subscriptions.clone();
        #[cfg(any(test, feature = "test-utils"))]
        let (positions_tx, positions_watch) = watch::channel(PlaybackPositions::initial());
        let fan_out_diagnostics = diagnostics.clone();
        let fan_out = async move {
            let mut positions = PlaybackPositions::initial();
            let mut fold = TimelineFold::new();
            loop {
                match progress_rx.recv_counted().await {
                    // The event's part of the count drops at the end of this
                    // arm, once the rows it changes are written.
                    Some(counted) => {
                        let (progress, _on_its_way) = counted.into_parts();
                        let mut write_failure = None;
                        let folded = caught_sync("fold a playback event", || {
                            let change = row.values().change_for(&progress);
                            if let Some(next) = positions.applying(&progress) {
                                if next != positions {
                                    positions = next;
                                    #[cfg(any(test, feature = "test-utils"))]
                                    positions_tx.send_replace(positions.clone());
                                }
                            }
                            change
                        });
                        match folded {
                            Ok(change) => {
                                if let Some(change) = change {
                                    match row.apply(&change).await {
                                        Ok(()) => {
                                            if matches!(
                                                change,
                                                super::PlaybackChange::Volume(_)
                                                    | super::PlaybackChange::Muted(_)
                                            ) {
                                                // The song goes on: it needs
                                                // no disk for its level.
                                                if let Err(e) = row.keep_level().await {
                                                    diagnostics.report_failure(
                                                        "keep the volume for the next start",
                                                        &e,
                                                    );
                                                }
                                            }
                                        }
                                        Err(e) => {
                                            error!(
                                                "couldn't write what playback is doing ({change:?}): {e}"
                                            );
                                            diagnostics
                                                .report_failure("write what playback is doing", &e);
                                            diagnostics.event(
                                                bae_diagnostics::TelemetryEvent::PlaybackFailed {
                                                    operation:
                                                        bae_diagnostics::PlaybackOperation::Write,
                                                },
                                            );
                                            // The change is told below, then this failure, which
                                            // the screens read from its row when it can be put.
                                            // Playback halts on hearing it, so the row, the audio
                                            // and the screens agree.
                                            let reason = crate::PlaybackErrorReason::of_error(
                                                &e,
                                                format!("write what playback is doing: {e}"),
                                            );
                                            if let Err(e) = row
                                                .apply(&super::PlaybackChange::Failed(
                                                    reason.clone(),
                                                ))
                                                .await
                                            {
                                                error!("couldn't write why playback failed: {e}");
                                                diagnostics.report_failure(
                                                    "write why playback failed",
                                                    &e,
                                                );
                                            }
                                            write_failure =
                                                Some(PlaybackProgress::PlaybackError { reason });
                                        }
                                    }
                                }
                                match caught_sync("fold a playback event", || {
                                    fold.next(&positions, row.values(), clock.now())
                                }) {
                                    Ok(Some(timeline)) => {
                                        if let Err(e) = timeline_row.write(&timeline).await {
                                            error!(
                                                "couldn't write where playback is ({timeline:?}): {e}"
                                            );
                                            diagnostics
                                                .report_failure("write where playback is", &e);
                                        }
                                    }
                                    Ok(None) => {}
                                    Err(bug) => {
                                        diagnostics.panicked(bug);
                                    }
                                }
                            }
                            Err(bug) => {
                                diagnostics.panicked(bug);
                            }
                        }
                        let mut subs = subscriptions_clone.lock().unwrap();
                        subs.retain(|tx| tx.send(progress.clone()).is_ok());
                        if let Some(failure) = write_failure {
                            subs.retain(|tx| tx.send(failure.clone()).is_ok());
                        }
                    }
                    None => {
                        info!("Playback progress channel closed, exiting");
                        break;
                    }
                }
            }
        };
        // Each event's fold catches its own panic. A panic outside them ends
        // the fan-out, and its subscribers' feeds end with it.
        let ended_subscriptions = subscriptions.clone();
        drop(fan_out_diagnostics.spawn_reported(
            &runtime_handle,
            "fan out playback progress",
            fan_out,
            move |_| ended_subscriptions.lock().unwrap_or_else(PoisonError::into_inner).clear(),
        ));
        Self {
            subscriptions,
            #[cfg(any(test, feature = "test-utils"))]
            positions: positions_watch,
        }
    }
    /// Every progress update from now on. Dropping the feed unsubscribes
    /// (the fan-out prunes closed senders).
    pub fn subscribe_all(&self) -> PlaybackProgressFeed {
        let (tx, rx) = tokio_mpsc::unbounded_channel();
        self.subscriptions.lock().unwrap().push(tx);
        PlaybackProgressFeed(rx)
    }

    /// The playback positions, which change as playback reports them.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe_positions(&self) -> PlaybackPositionsWatch {
        PlaybackPositionsWatch(self.positions.clone())
    }
}

#[cfg(test)]
#[path = "handle_tests.rs"]
mod tests;
