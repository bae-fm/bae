//! What switching a metadata source off stops: the searches that ask it and
//! the identification runs that read the list of sources, and discogs.com's
//! key.

use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::sources::CatalogService;

use crate::{IdentificationHandle, ImportError, ImportServiceHandle};

/// Stop everything that is still asking `service` of `catalog`, after the
/// preference that switches it off is written.
///
/// A live search still asking the catalog asks the sources left, and where
/// none is left its part closes, dropping the results it had found; every live
/// identify run is replaced by one that reads the sources as they now stand,
/// so no run is left waiting on a source nobody asks. Switching discogs.com off
/// also removes its key, the last thing done.
///
/// Switching a source *on* re-runs nothing: the next run or search asks it.
/// Re-dispatching a settled run because a source became available would
/// throw away an answer the person is reading.
pub async fn stop_asking_metadata_source(
    import: &ImportServiceHandle,
    identification: &IdentificationHandle,
    catalog: LookupCatalog,
    service: CatalogService,
) -> Result<(), ImportError> {
    // Searches first: a landing that races the switch then finds a part that
    // has stopped looking, and is dropped.
    import.stop_asking_source(catalog).await?;
    // A run reads the sources once, at its start, so every run in
    // flight is answering the list as it was. Each is superseded by a run
    // that reads the list as it now is — every one of them, not only the
    // candidate whose pane the switch was flicked on, because a background
    // run waiting on a source nobody asks is exactly as wrong as the open
    // one. A candidate that already settled has no run to supersede; its next
    // run reads the list as it stands then.
    for key in import.identifying_keys() {
        identification.rerun_identify(key);
    }
    // A check against pictures in flight is no run a person asked for: it
    // starts again as a check.
    identification.restart_checks();
    // Switching discogs.com off is how its key goes: the preference, which
    // clears the key's state, is written (and any refusal made) before the
    // key is removed from the keyring, so a refused switch keeps the key, and
    // a removal that fails is told to the person, who switches it off again.
    if (catalog, service) == (LookupCatalog::Discogs, CatalogService::Official) {
        import.remove_discogs_token().await?;
    }
    Ok(())
}
