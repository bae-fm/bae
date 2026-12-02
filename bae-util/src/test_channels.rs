//! Waiting on a channel of events for the one a test is after.

/// How long a test waits on an event before failing instead of hanging.
/// Every wait it bounds ends on the code's own event, so only code that never
/// sends it reaches this. It is not a measure of speed, so it sits far above
/// what any step takes on a loaded machine. It sits under the 120 seconds
/// after which nextest ends a test by default (`.config/nextest.toml`), so a wait that
/// fails here names itself in the run's output instead of being cut off.
pub const HANG_GUARD: std::time::Duration = std::time::Duration::from_secs(90);

/// What a test reads events off one at a time: a channel's receiving end,
/// or an owner's handle over one.
pub trait EventReader<E> {
    /// The next event, or `None` once no more can come.
    fn recv(&mut self) -> impl std::future::Future<Output = Option<E>>;
}

impl<E> EventReader<E> for tokio::sync::mpsc::UnboundedReceiver<E> {
    fn recv(&mut self) -> impl std::future::Future<Output = Option<E>> {
        tokio::sync::mpsc::UnboundedReceiver::recv(self)
    }
}

/// Read events off `rx` until `matches` returns a value, discarding the ones it
/// declines, and give up after `timeout_duration` (or when the channel closes)
/// with `None`.
///
/// `matches` takes each event by value, so it can move data out of the one it
/// accepts, and it is `FnMut`, so it can also accumulate across the events it
/// declines — which is what a "watch the whole crossing, then report what was
/// seen" wait needs.
pub async fn next_matching<E, T>(
    rx: &mut impl EventReader<E>,
    timeout_duration: std::time::Duration,
    mut matches: impl FnMut(E) -> Option<T>,
) -> Option<T> {
    let deadline = std::time::Instant::now() + timeout_duration;
    loop {
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        if remaining.is_zero() {
            return None;
        }
        match tokio::time::timeout(remaining, rx.recv()).await {
            Ok(Some(event)) => {
                if let Some(found) = matches(event) {
                    return Some(found);
                }
            }
            // The channel closed: no later event can arrive, so waiting out the
            // deadline would only spin.
            Ok(None) => return None,
            Err(_) => return None,
        }
    }
}
