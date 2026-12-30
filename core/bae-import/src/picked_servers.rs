//! What a change to the server a catalog is asked at, or to whether it is
//! asked at all, does to the work already asking it.

use bae_catalogs::catalog::LookupCatalog;

use crate::{IdentificationHandle, ImportError, ImportServiceHandle};

/// [`ask_as_now_picked`], after a pick of `catalog`'s server is written.
/// `another` says whether the server differs from the one picked until now.
///
/// A pick of the same server starts nothing again, unless starting the work
/// failed when that server was picked: the person picks it again to try again.
pub async fn ask_as_picked(
    import: &ImportServiceHandle,
    identification: &IdentificationHandle,
    catalog: LookupCatalog,
    another: bool,
) -> Result<(), ImportError> {
    if another {
        import.restarts_owed().insert(catalog);
    }
    let owed = import.restarts_owed().contains(&catalog);
    if owed {
        ask_as_now_picked(import, identification, catalog).await?;
        import.restarts_owed().remove(&catalog);
    }
    Ok(())
}

/// Start again what is still asking `catalog`, after the preference that picks
/// its server, or switches it off, is written.
///
/// A live search still asking the catalog asks the server now picked, and
/// where the catalog can't be asked its part closes, dropping the results it
/// had found. Every live identify run is replaced by one that reads the
/// servers as they now stand, so no run is left waiting on a server nobody
/// picked.
///
/// A run or a search that has settled stays as it is: asking it again would
/// throw away an answer the person is reading.
pub async fn ask_as_now_picked(
    import: &ImportServiceHandle,
    identification: &IdentificationHandle,
    catalog: LookupCatalog,
) -> Result<(), ImportError> {
    // Searches first: a landing that races the change then finds a part that
    // has stopped looking, and is dropped.
    import.stop_asking_source(catalog).await?;
    // A run reads the servers once, at its start, so every run in flight is
    // answering them as they were. Each is superseded by a run that reads them
    // as they now are, not only the candidate whose pane is open, because a
    // background run waiting on a server nobody picked is as wrong as the open
    // one.
    for key in import.identifying_keys() {
        identification.rerun_identify(key);
    }
    // A check against pictures in flight is no run a person asked for: it
    // starts again as a check.
    identification.restart_checks();
    Ok(())
}
