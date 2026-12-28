//! The read of the releases a queued import's draft links, which starts at
//! the Import click, so that the imports ahead of it in the queue hold none
//! of its calls back.

use bae_catalogs::rate_limiter::{CallClass, CallPriority, CallWork};
use bae_catalogs::source_release::SourceRelease;
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;
use tracing::debug;

/// The read of the releases one queued import's draft links.
pub(crate) struct LinkRead {
    /// The work the read's calls are part of.
    pub(crate) work: CallWork,
    releases: oneshot::Receiver<Result<Vec<SourceRelease>, crate::ImportError>>,
}

impl LinkRead {
    /// Read the releases `link` claims, as the calls of `work`, on `tasks`,
    /// until the read ends or `cancelled` is cancelled with its import.
    ///
    /// Each release a linked pressing claims is read in full, from storage
    /// where it was read that far and from its catalog otherwise. A link to
    /// an album claims none.
    pub(crate) fn start(
        reads: crate::ReleaseReads,
        tasks: &bae_diagnostics::OwnedTasks,
        link: crate::ReleaseLink,
        work: CallWork,
        cancelled: CancellationToken,
    ) -> Result<Self, bae_diagnostics::TasksClosed> {
        let (send, releases) = oneshot::channel();
        let class = CallClass::of_work(CallPriority::Requested, work);
        let read = async move {
            match link {
                crate::ReleaseLink::Album(_) => Ok(Vec::new()),
                crate::ReleaseLink::Pressing(pressing) => {
                    reads.claimed(&pressing, class).await.map(|(primary, partners)| {
                        std::iter::once(primary).chain(partners).map(|read| read.stored).collect()
                    })
                }
            }
        };
        let mut send = send;
        tasks.spawn_supervised(
            "read an import's releases",
            async move {
                tokio::select! {
                    biased;
                    // The read stops here, and its sender lives until the
                    // worker drops the receiver with the cancelled import: a
                    // sender dropped before the worker saw the cancel would
                    // fail the import instead.
                    () = cancelled.cancelled() => send.closed().await,
                    read = read => {
                        if send.send(read).is_err() {
                            debug!("an import ended before its releases were read");
                        }
                    }
                }
            },
            |_| {},
        )?;
        Ok(Self { work, releases })
    }

    /// The releases the link claims, once read.
    pub(crate) async fn releases(self) -> Result<Vec<SourceRelease>, crate::ImportError> {
        match self.releases.await {
            Ok(read) => read,
            // The read's task ended without an answer: it panicked, which is
            // reported as a bug.
            Err(_) => Err(crate::ImportError::Internal {
                detail: "the read of the linked releases ended without an answer".to_string(),
            }),
        }
    }
}
