//! What is wrong with the person's originals on the computer that keeps the
//! library, kept where the library's reads find it.

use bae_diagnostics::Diagnostics;
use bae_records::UnavailableOriginalRows;
use bae_store::Store;
use tokio_util::sync::CancellationToken;

use crate::FrontSignal;

/// Record each change of what coven finds wrong with the originals, until
/// `stop` or the store's close. coven checks the listed ones again each time
/// the app comes to the front, since the person may have put a file back or
/// connected its drive, which nothing tells bae. On a device that doesn't
/// keep the library coven finds nothing.
pub(crate) async fn follow(
    store: Store,
    mut front: FrontSignal,
    stop: CancellationToken,
    diagnostics: Diagnostics,
) {
    let mut rows = UnavailableOriginalRows::new(store.clone());
    // Taken before the first read, so that no change falls between the two.
    let mut changes = store.watch_original_problems();
    let mut found = store.original_problems().await;
    loop {
        let recorded = match &found {
            Ok(found) => rows.record(found).await,
            Err(error) => {
                diagnostics.report_failure("find the originals that can't be read", error);
                Ok(())
            }
        };
        if let Err(error) = recorded {
            diagnostics.report_failure("record the originals that can't be read", &error);
        }
        found = tokio::select! {
            biased;
            () = stop.cancelled() => return,
            open = changes.changed() => {
                if !open {
                    return;
                }
                store.original_problems().await
            }
            () = front.next() => store.check_originals().await,
        };
    }
}
