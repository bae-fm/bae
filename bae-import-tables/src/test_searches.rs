//! Typed searches a test stores on a scanned candidate without asking any
//! catalog, for the tests of the crates above this one.

use crate::ImportTables;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::search::{MetadataResult, SearchQuery};
use bae_import_base::candidate_search::SearchRun;
use bae_import_base::CandidateKey;
use bae_preferences::{CatalogAvailability, SourceAvailability};

/// A typed search a test started, which the test lands each catalog's answer
/// on.
pub struct StartedSearch(SearchRun);

/// The query of [`start_typed_search`].
pub fn typed_query() -> SearchQuery {
    SearchQuery::General { artist: "Artist Name".to_string(), album: "Album Title".to_string() }
}

/// Start a search of [`typed_query`] for `key` that asks every catalog.
pub async fn start_typed_search(tables: &ImportTables, key: &CandidateKey) -> StartedSearch {
    let sources: Vec<_> = LookupCatalog::ALL
        .into_iter()
        .map(|catalog| CatalogAvailability { catalog, state: SourceAvailability::On })
        .collect();
    let (run, _asked) = tables
        .start_candidate_search(key, &typed_query(), &sources)
        .await
        .expect("the search's write runs");
    StartedSearch(run)
}

impl StartedSearch {
    /// Land `found` as `source`'s answer to this search.
    pub async fn land(
        &self,
        tables: &ImportTables,
        source: LookupCatalog,
        found: Vec<MetadataResult>,
    ) {
        let landed = tables
            .land_candidate_search(self.0, source, Ok(found))
            .await
            .expect("the answer's write runs");
        assert!(landed, "the answer lands on the search");
    }
}
