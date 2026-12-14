//! Playback's progress channel, from the service and its preview player to
//! the task that writes what they report into the rows the screens read.
//! Each event counts as a change on its way from the send until that task
//! drops its part of the count, once it has written what the event changes.

use super::PlaybackProgress;
use bae_store::live_results::{Counted, UndeliveredChanges};
use tokio::sync::mpsc as tokio_mpsc;

/// The channel's two ends, its events counted in `undelivered`.
pub(crate) fn progress_channel(
    undelivered: UndeliveredChanges,
) -> (ProgressSender, ProgressReceiver) {
    let (channel, events) = tokio_mpsc::unbounded_channel();
    (ProgressSender { channel, undelivered }, ProgressReceiver(events))
}

/// The sending end.
#[derive(Clone)]
pub(crate) struct ProgressSender {
    channel: tokio_mpsc::UnboundedSender<Counted<PlaybackProgress>>,
    undelivered: UndeliveredChanges,
}

impl ProgressSender {
    /// Send `event`, or hand it back once the receiving end is gone.
    pub(crate) fn send(
        &self,
        event: PlaybackProgress,
    ) -> Result<(), Box<tokio_mpsc::error::SendError<PlaybackProgress>>> {
        let count = Some(self.undelivered.start());
        self.channel
            .send(Counted { value: event, count })
            .map_err(|unsent| Box::new(tokio_mpsc::error::SendError(unsent.0.value)))
    }
}

/// The receiving end.
pub(crate) struct ProgressReceiver(tokio_mpsc::UnboundedReceiver<Counted<PlaybackProgress>>);

impl ProgressReceiver {
    /// The next event with its part of the count, or `None` once every
    /// sender is gone.
    pub(crate) async fn recv_counted(&mut self) -> Option<Counted<PlaybackProgress>> {
        self.0.recv().await
    }

    /// The next event, for a test that stands in for the writing task.
    #[cfg(test)]
    pub(crate) async fn recv(&mut self) -> Option<PlaybackProgress> {
        self.recv_counted().await.map(|counted| counted.value)
    }

    /// The next event already sent, for a test that stands in for the
    /// writing task.
    #[cfg(test)]
    pub(crate) fn try_recv(&mut self) -> Result<PlaybackProgress, tokio_mpsc::error::TryRecvError> {
        self.0.try_recv().map(|counted| counted.value)
    }
}
