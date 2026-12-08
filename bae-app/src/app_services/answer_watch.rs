//! What an outside service answers, such as a person's sources or the
//! catalogs' search for a typed name, pulled together with a live read of the
//! library: a pull answers once the library read has answered, then after each
//! change of the answer or of the read.

use bae_store::live_query::{CancellableLiveQuery, LiveQueryError, LiveValues};

/// The live read of the library that a watch pulls with an answer `S`: its
/// next value, and a move to what the answer now says when the read depends
/// on it.
pub(super) trait LibraryRead<S, L>: Send {
    /// The read's next value.
    fn next(
        &mut self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<L, LiveQueryError>> + Send + '_>>;

    /// Point the read at what `answer` says. Returns whether the read now
    /// answers a different question, so that its value so far is stale.
    fn retarget(&mut self, _answer: &S) -> Result<bool, LiveQueryError> {
        Ok(false)
    }
}

impl<S, L: Clone + PartialEq + Send + 'static> LibraryRead<S, L> for LiveValues<L> {
    fn next(
        &mut self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<L, LiveQueryError>> + Send + '_>>
    {
        Box::pin(LiveValues::next(self))
    }
}

/// A live read of the library asked about what the outside answer says: it
/// moves to the request `request_of` makes of each new answer, and gives no
/// value it read for a request the answer has since replaced.
pub(super) struct AskedRead<S, R, V> {
    query: CancellableLiveQuery<R, V>,
    asked: R,
    request_of: fn(&S) -> R,
}

impl<S, R, V> AskedRead<S, R, V> {
    /// `query`, which starts asking `asked`, moved by `request_of`.
    pub(super) fn new(
        query: CancellableLiveQuery<R, V>,
        asked: R,
        request_of: fn(&S) -> R,
    ) -> Self {
        Self { query, asked, request_of }
    }
}

impl<S, R, V> LibraryRead<S, V> for AskedRead<S, R, V>
where
    S: Send,
    R: Clone + PartialEq + Send + Sync + 'static,
    V: Clone + PartialEq + Send + 'static,
{
    fn next(
        &mut self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<V, LiveQueryError>> + Send + '_>>
    {
        Box::pin(async move {
            loop {
                let event = self.query.next().await?;
                if event.request == self.asked {
                    return event.result.map_err(LiveQueryError::Query);
                }
            }
        })
    }

    fn retarget(&mut self, answer: &S) -> Result<bool, LiveQueryError> {
        let request = (self.request_of)(answer);
        if request == self.asked {
            return Ok(false);
        }
        self.query.set(request.clone())?;
        self.asked = request;
        Ok(true)
    }
}

/// How a pull turns the answer and the library read's value into what it
/// answers; none while they give nothing to answer with.
type Shown<S, L, V> = Box<dyn Fn(&S, &L) -> Option<V> + Send + Sync>;

/// The pulls of an outside answer `S` as it changes and of a live read `L` of
/// the library, which end when cancelled or dropped, and end the asks.
pub struct AnswerWatch<S, L, V> {
    pulls: tokio::sync::Mutex<Pull<S, L>>,
    stop: bae_library::CancellationToken,
    shown: Shown<S, L, V>,
}

/// What a pull has seen of its two inputs.
struct Pull<S, L> {
    snapshots: tokio::sync::watch::Receiver<S>,
    /// Whether the answer is final, so the snapshots change no more.
    snapshots_ended: bool,
    library: Box<dyn LibraryRead<S, L>>,
    /// The library read's latest value, once read.
    read: Option<L>,
    /// Whether an input changed since the last pull answered.
    changed: bool,
}

impl<S: Clone + Send + Sync + 'static, L: Clone + Send + 'static, V> AnswerWatch<S, L, V> {
    /// The pulls of `snapshots`, which `stop` ends with the asks that publish
    /// them, and of the live `library` read, turned into answers by `shown`.
    pub(super) fn new(
        mut snapshots: tokio::sync::watch::Receiver<S>,
        stop: bae_library::CancellationToken,
        library: impl LibraryRead<S, L> + 'static,
        shown: impl Fn(&S, &L) -> Option<V> + Send + Sync + 'static,
    ) -> Self {
        snapshots.mark_changed();
        Self {
            pulls: tokio::sync::Mutex::new(Pull {
                snapshots,
                snapshots_ended: false,
                library: Box::new(library),
                read: None,
                changed: false,
            }),
            stop,
            shown: Box::new(shown),
        }
    }

    /// The next answer: the first once the library read has answered, then
    /// one after each change of the outside answer or of the read.
    pub async fn next(&self) -> Result<V, LiveQueryError> {
        let mut pull = self.pulls.lock().await;
        let pull = &mut *pull;
        loop {
            if pull.changed {
                // The read answers for the outside answer as it is now: a
                // read that depends on it moves first, and its value for what
                // it said before is dropped.
                let snapshot = pull.snapshots.borrow().clone();
                if pull.library.retarget(&snapshot)? {
                    pull.read = None;
                }
                if let Some(read) = &pull.read {
                    pull.changed = false;
                    if let Some(answer) = (self.shown)(&snapshot, read) {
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

impl<S, L, V> Drop for AnswerWatch<S, L, V> {
    fn drop(&mut self) {
        self.stop.cancel();
    }
}
