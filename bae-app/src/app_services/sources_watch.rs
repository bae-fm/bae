//! What a person's sources say, pulled together with a live read of the
//! library: a pull answers once the library read has answered, then after each
//! change of the sources or of the read.

use bae_catalogs::person_sources::SourcesSnapshot;
use bae_store::live_query::{LiveQueryError, LiveValues};

/// How a pull turns the sources' snapshot and the library read's value into
/// what it answers; none while they give nothing to answer with.
type Shown<L, V> = Box<dyn Fn(&SourcesSnapshot, &L) -> Option<V> + Send + Sync>;

/// The pulls of the answers of the sources of a person and of a live read `L`
/// of the library, which end when cancelled or dropped, and end the asks.
pub struct SourcesWatch<L, V> {
    pulls: tokio::sync::Mutex<Pull<L>>,
    stop: bae_library::CancellationToken,
    shown: Shown<L, V>,
}

/// What a pull has seen of its two inputs.
struct Pull<L> {
    snapshots: tokio::sync::watch::Receiver<SourcesSnapshot>,
    /// Whether every source has answered, so the snapshots change no more.
    snapshots_ended: bool,
    library: LiveValues<L>,
    /// The library read's latest value, once read.
    read: Option<L>,
    /// Whether an input changed since the last pull answered.
    changed: bool,
}

impl<L: Clone + PartialEq + Send + 'static, V> SourcesWatch<L, V> {
    /// The pulls of `snapshots`, which `stop` ends with the asks that publish
    /// them, and of the live `library` read, turned into answers by `shown`.
    pub(super) fn new(
        mut snapshots: tokio::sync::watch::Receiver<SourcesSnapshot>,
        stop: bae_library::CancellationToken,
        library: LiveValues<L>,
        shown: impl Fn(&SourcesSnapshot, &L) -> Option<V> + Send + Sync + 'static,
    ) -> Self {
        snapshots.mark_changed();
        Self {
            pulls: tokio::sync::Mutex::new(Pull {
                snapshots,
                snapshots_ended: false,
                library,
                read: None,
                changed: false,
            }),
            stop,
            shown: Box::new(shown),
        }
    }

    /// The next answer: the first once the library read has answered, then
    /// one after each change of the sources or of the read.
    pub async fn next(&self) -> Result<V, LiveQueryError> {
        let mut pull = self.pulls.lock().await;
        let pull = &mut *pull;
        loop {
            if pull.changed {
                if let Some(read) = &pull.read {
                    pull.changed = false;
                    if let Some(answer) = (self.shown)(&pull.snapshots.borrow(), read) {
                        return Ok(answer);
                    }
                }
            }
            tokio::select! {
                biased;
                () = self.stop.cancelled() => return Err(LiveQueryError::Cancelled),
                changed = pull.snapshots.changed(), if !pull.snapshots_ended => {
                    pull.snapshots_ended = changed.is_err();
                    pull.changed |= changed.is_ok();
                }
                read = pull.library.next() => {
                    pull.read = Some(read?);
                    pull.changed = true;
                }
            }
        }
    }

    /// End the pulls and the asks.
    pub fn cancel(&self) {
        self.stop.cancel();
    }
}

impl<L, V> Drop for SourcesWatch<L, V> {
    fn drop(&mut self) {
        self.stop.cancel();
    }
}
