//! The values a screen pulls from a watch channel: what the channel holds
//! once there is a value to answer with, then each change.

use bae_app_base::CancellationToken;
use tokio::sync::watch;

/// How a pull turns what a channel holds into the value it answers with.
type Shown<W, V> = Box<dyn Fn(&W) -> Option<V> + Send + Sync>;

/// One subscriber's pulls of what a channel holds as `W`: each value `V` it
/// has not answered with.
pub struct WatchedValues<W, V> {
    values: tokio::sync::Mutex<watch::Receiver<W>>,
    stop: CancellationToken,
    /// The value a pull answers with, `None` while the channel holds nothing
    /// to answer with.
    shown: Shown<W, V>,
}

/// Nothing more is pulled: the values were cancelled, or every sender of the
/// channel is gone.
#[derive(Debug, thiserror::Error)]
#[error("the watched values ended")]
pub struct WatchEnded;

impl<W, V> WatchedValues<W, V> {
    /// The values of `values`, the first pull answering with what it holds
    /// now. Cancelling `stop`, which cancelling or dropping these does, ends
    /// them, and whatever else `stop` stops.
    pub fn new(
        mut values: watch::Receiver<W>,
        stop: CancellationToken,
        shown: impl Fn(&W) -> Option<V> + Send + Sync + 'static,
    ) -> Self {
        values.mark_changed();
        Self { values: tokio::sync::Mutex::new(values), stop, shown: Box::new(shown) }
    }

    /// The next value this subscriber has not been answered with.
    pub async fn next(&self) -> Result<V, WatchEnded> {
        tokio::select! {
            biased;
            () = self.stop.cancelled() => Err(WatchEnded),
            value = async {
                let mut values = self.values.lock().await;
                loop {
                    // Once every sender is gone, nothing more will be said.
                    if values.changed().await.is_err() {
                        return Err(WatchEnded);
                    }
                    if let Some(value) = (self.shown)(&values.borrow_and_update()) {
                        return Ok(value);
                    }
                }
            } => value,
        }
    }

    /// End the pulls.
    pub fn cancel(&self) {
        self.stop.cancel();
    }
}

impl<W, V> Drop for WatchedValues<W, V> {
    fn drop(&mut self) {
        self.stop.cancel();
    }
}
