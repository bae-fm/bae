//! What an outside service answers, such as a person's sources or the
//! catalogs' search for a typed name, pulled together with a live read of the
//! library: a pull answers once the library read has answered, then after each
//! change of the answer or of the read.

use bae_bridge_shared::BridgeError;
use bae_store::live_query::{CancellableLiveQuery, LiveQueryError, LiveValues, ReadDelivery};
use bae_util::task_failure::Bug;

/// Why a watch ended: it was cancelled or its library read failed, or the
/// asks that publish its outside answer panicked, a bug the asks' task has
/// reported.
#[derive(Debug, thiserror::Error)]
pub enum AnswerWatchError {
    #[error(transparent)]
    Read(#[from] LiveQueryError),
    #[error(transparent)]
    AskPanicked(Bug),
}

/// What the asks' task runs when it panics, and what the watch hears it on:
/// the task's panic handler, and the receiver `AnswerWatch::new` takes.
pub(super) fn ask_panics(
) -> (impl FnOnce(Bug) + Send + 'static, tokio::sync::oneshot::Receiver<Bug>) {
    let (sender, panics) = tokio::sync::oneshot::channel();
    // A watch dropped before the panic hears nothing, which is all a send to
    // it can fail on.
    (move |bug| drop(sender.send(bug)), panics)
}

/// The live read of the library that a watch pulls with an answer `S`: its
/// next value, and a move to what the answer now says when the read depends
/// on it.
pub(super) trait LibraryRead<S, L>: Send {
    /// The read's next value.
    fn next(
        &mut self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<L, LiveQueryError>> + Send + '_>>;

    /// The read's share of its store's count, `None` for a read of no live
    /// query.
    fn delivery(&self) -> Option<&ReadDelivery>;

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

    fn delivery(&self) -> Option<&ReadDelivery> {
        LiveValues::delivery(self)
    }
}

/// No read of the library: a watch of it answers with its outside answer
/// alone.
#[derive(Default)]
pub(super) struct NoLibraryRead {
    answered: bool,
}

impl<S> LibraryRead<S, ()> for NoLibraryRead {
    fn next(
        &mut self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), LiveQueryError>> + Send + '_>>
    {
        Box::pin(async move {
            if std::mem::replace(&mut self.answered, true) {
                std::future::pending().await
            } else {
                Ok(())
            }
        })
    }

    fn delivery(&self) -> Option<&ReadDelivery> {
        None
    }
}

/// A live read of the library asked about what the outside answer says: it
/// moves to the request `request_of` makes of each new answer, and gives no
/// value it read for a request the answer has since replaced.
pub(super) struct AskedRead<S, R, V> {
    query: CancellableLiveQuery<R, V>,
    asked: R,
    request_of: Box<dyn Fn(&S) -> R + Send + Sync>,
}

impl<S, R, V> AskedRead<S, R, V> {
    /// `query`, which starts asking `asked`, moved by `request_of`.
    pub(super) fn new(
        query: CancellableLiveQuery<R, V>,
        asked: R,
        request_of: impl Fn(&S) -> R + Send + Sync + 'static,
    ) -> Self {
        Self { query, asked, request_of: Box::new(request_of) }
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
            let asked = &self.asked;
            let event = self.query.next_answering(|request| request == asked).await?;
            event.result.map_err(LiveQueryError::Query)
        })
    }

    fn delivery(&self) -> Option<&ReadDelivery> {
        Some(self.query.delivery())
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
    stop: bae_app_base::CancellationToken,
    shown: Shown<S, L, V>,
    /// The library read's share of its store's count, kept here because a
    /// waiting pull holds the read itself.
    count: Option<ReadDelivery>,
}

/// What a watch has heard of its asks' panic.
enum AskPanics {
    /// The asks may still panic.
    Running(tokio::sync::oneshot::Receiver<Bug>),
    /// The asks ended without one.
    Ended,
    /// A pull has answered the asks' panic, which ended the watch.
    Reported,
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
    /// What the pulls have heard of the asks' panic.
    panics: AskPanics,
}

impl<S: Clone + Send + Sync + 'static, L: Clone + Send + 'static, V> AnswerWatch<S, L, V> {
    /// The pulls of `snapshots`, which `stop` ends with the asks that publish
    /// them and whose panic arrives on `panics`, and of the live `library`
    /// read, turned into answers by `shown`.
    pub(super) fn new(
        mut snapshots: tokio::sync::watch::Receiver<S>,
        stop: bae_app_base::CancellationToken,
        panics: tokio::sync::oneshot::Receiver<Bug>,
        library: impl LibraryRead<S, L> + 'static,
        shown: impl Fn(&S, &L) -> Option<V> + Send + Sync + 'static,
    ) -> Self {
        snapshots.mark_changed();
        let count = library.delivery().cloned();
        Self {
            count,
            pulls: tokio::sync::Mutex::new(Pull {
                snapshots,
                snapshots_ended: false,
                library: Box::new(library),
                read: None,
                changed: false,
                panics: AskPanics::Running(panics),
            }),
            stop,
            shown: Box::new(shown),
        }
    }

    /// The next answer: the first once the library read has answered, then
    /// one after each change of the outside answer or of the read. A panic
    /// of the asks ends the watch: one pull answers the bug, and each later
    /// one that the watch was cancelled, so a reader that pulls again after a
    /// failure stops.
    pub async fn next(&self) -> Result<V, AnswerWatchError> {
        let mut pull = self.pulls.lock().await;
        let pull = &mut *pull;
        if matches!(pull.panics, AskPanics::Reported) {
            return Err(LiveQueryError::Cancelled.into());
        }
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
                () = self.stop.cancelled() => return Err(LiveQueryError::Cancelled.into()),
                panicked = Self::panicked(&mut pull.panics) => {
                    return Err(AnswerWatchError::AskPanicked(panicked));
                }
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

    /// The bug the asks panicked with, once they do; never when they end
    /// without one.
    async fn panicked(panics: &mut AskPanics) -> Bug {
        if let AskPanics::Running(receiver) = panics {
            // A pull dropped while it waits here leaves the receiver to the
            // next.
            match receiver.await {
                Ok(bug) => {
                    *panics = AskPanics::Reported;
                    return bug;
                }
                Err(_ended) => *panics = AskPanics::Ended,
            }
        }
        std::future::pending().await
    }

    /// Wait until the asks have ended.
    #[cfg(test)]
    pub(super) async fn asks_ended(&self) {
        let mut pull = self.pulls.lock().await;
        while pull.snapshots.changed().await.is_ok() {}
    }

    /// The library read's share of its store's count.
    pub fn delivery(&self) -> Option<&ReadDelivery> {
        self.count.as_ref()
    }

    /// End the pulls and the asks.
    pub fn cancel(&self) {
        self.stop.cancel();
        // The read stays until the watch drops, and delivers nothing more.
        if let Some(read) = &self.count {
            read.end();
        }
    }
}

impl<S, L, V> Drop for AnswerWatch<S, L, V> {
    fn drop(&mut self) {
        self.stop.cancel();
    }
}

/// A watch of an outside answer ends as its library read does, or with the
/// bug its asks panicked with, which their task has reported.
impl From<crate::AnswerWatchError> for BridgeError {
    fn from(error: crate::AnswerWatchError) -> Self {
        match error {
            crate::AnswerWatchError::Read(error) => error.into(),
            crate::AnswerWatchError::AskPanicked(bug) => {
                Self::unfinished(bae_util::task_failure::TaskFailed::Panicked(bug))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A library read that answers once, then waits.
    struct AnsweredOnce(Option<u32>);

    impl LibraryRead<u32, u32> for AnsweredOnce {
        fn delivery(&self) -> Option<&ReadDelivery> {
            None
        }

        fn next(
            &mut self,
        ) -> std::pin::Pin<
            Box<dyn std::future::Future<Output = Result<u32, LiveQueryError>> + Send + '_>,
        > {
            // Taken when polled, so a pull that drops the future unpolled
            // keeps the answer, as a live read does.
            Box::pin(async move {
                match self.0.take() {
                    Some(answer) => Ok(answer),
                    None => std::future::pending().await,
                }
            })
        }
    }

    fn watch() -> (
        AnswerWatch<u32, u32, u32>,
        tokio::sync::watch::Sender<u32>,
        impl FnOnce(Bug) + Send + 'static,
    ) {
        let (sender, snapshots) = tokio::sync::watch::channel(1);
        let (on_panic, panics) = ask_panics();
        let watch = AnswerWatch::new(
            snapshots,
            bae_app_base::CancellationToken::new(),
            panics,
            AnsweredOnce(Some(10)),
            |snapshot: &u32, read: &u32| Some(snapshot + read),
        );
        (watch, sender, on_panic)
    }

    const HANG_GUARD: std::time::Duration = std::time::Duration::from_secs(5);

    /// Asks that panic end the watch with their bug, so the screen shows an
    /// error instead of waiting, and the pulls after it say the watch ended,
    /// so the screen stops pulling.
    #[tokio::test]
    async fn a_panic_of_the_asks_ends_the_watch_with_its_bug() {
        let (watch, _sender, on_panic) = watch();
        assert_eq!(tokio::time::timeout(HANG_GUARD, watch.next()).await.unwrap().unwrap(), 11);

        let bug = Bug::new("ask the catalogs", "the parse panicked");
        on_panic(bug.clone());

        let ended = tokio::time::timeout(HANG_GUARD, watch.next()).await.unwrap();
        assert!(matches!(ended, Err(AnswerWatchError::AskPanicked(panicked)) if panicked == bug));
        let later = tokio::time::timeout(HANG_GUARD, watch.next()).await.unwrap();
        assert!(matches!(later, Err(AnswerWatchError::Read(LiveQueryError::Cancelled))));
    }

    /// Asks that end without a panic leave the watch answering.
    #[tokio::test]
    async fn asks_that_end_leave_the_watch_answering() {
        let (watch, sender, on_panic) = watch();
        drop(on_panic);
        assert_eq!(tokio::time::timeout(HANG_GUARD, watch.next()).await.unwrap().unwrap(), 11);

        sender.send_replace(2);
        assert_eq!(tokio::time::timeout(HANG_GUARD, watch.next()).await.unwrap().unwrap(), 12);
    }
}
