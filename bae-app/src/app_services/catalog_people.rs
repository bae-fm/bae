//! The people MusicBrainz and Discogs find for a name typed into an artist
//! picker (§2.3, the artist field's dropdown), without the people whose
//! record a library person holds already: the catalogs' answer, pulled with a
//! live read of which of its records the library holds.

use bae_catalogs::artist_search::CatalogPeopleState;
use bae_catalogs::catalog::LookupCatalog;
use bae_store::live_query::{CancellableLiveQuery, LiveQueryError};
use bae_views::artist_search::CatalogRecords;

use super::answer_watch::{AnswerWatch, LibraryRead};
use super::*;

/// Where the catalogs' search for a typed name stands, pulled as it answers
/// and as the library comes to hold or stops holding its records.
pub type CatalogPeopleWatch = AnswerWatch<CatalogPeopleState, CatalogRecords, CatalogPeopleState>;

/// The library read of which records of the catalogs' answer a library
/// person holds, asked about the records the answer names.
pub(super) struct HeldRecordsFollower {
    query: CancellableLiveQuery<CatalogRecords, CatalogRecords>,
    asked: CatalogRecords,
}

impl HeldRecordsFollower {
    /// `query`, which starts asking about no record.
    pub(super) fn new(query: CancellableLiveQuery<CatalogRecords, CatalogRecords>) -> Self {
        Self { query, asked: CatalogRecords::default() }
    }
}

impl LibraryRead<CatalogPeopleState, CatalogRecords> for HeldRecordsFollower {
    fn next(
        &mut self,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<CatalogRecords, LiveQueryError>> + Send + '_>,
    > {
        Box::pin(async move {
            loop {
                let event = self.query.next().await?;
                // An answer about records the catalogs have since replaced is
                // not the answer to give.
                if event.request == self.asked {
                    return event.result.map_err(LiveQueryError::Query);
                }
            }
        })
    }

    fn retarget(&mut self, state: &CatalogPeopleState) -> Result<bool, LiveQueryError> {
        let records = CatalogRecords {
            musicbrainz: state.records(LookupCatalog::MusicBrainz),
            discogs: state.records(LookupCatalog::Discogs),
        };
        if records == self.asked {
            return Ok(false);
        }
        self.query.set(records.clone())?;
        self.asked = records;
        Ok(true)
    }
}

impl AppServices {
    /// Search MusicBrainz and Discogs for the people listed under `name`,
    /// which the watch follows from searching to the answer, leaving out each
    /// person whose record a library person holds. Discogs is searched only
    /// with a stored key.
    pub async fn subscribe_catalog_people(
        &self,
        name: &str,
    ) -> Result<CatalogPeopleWatch, PersonCatalogError> {
        let session = self.person_catalog_session().await?;
        let name = name.to_string();
        let (sender, states) = tokio::sync::watch::channel(CatalogPeopleState::Searching);
        let stop = bae_library::CancellationToken::new();
        self.library.manager().spawn_stoppable_task(
            "search the catalogs for a typed name",
            stop.clone(),
            async move {
                let (musicbrainz, discogs) = tokio::join!(
                    session.search_artists(LookupCatalog::MusicBrainz, &name),
                    session.search_artists(LookupCatalog::Discogs, &name),
                );
                sender.send_replace(CatalogPeopleState::of([
                    (LookupCatalog::MusicBrainz, musicbrainz),
                    (LookupCatalog::Discogs, discogs),
                ]));
            },
            |_| {},
        )?;
        let held = HeldRecordsFollower::new(
            self.library
                .manager()
                .until_closed(self.library.views().subscribe_held_catalog_records()),
        );
        Ok(AnswerWatch::new(states, stop, held, |state, held: &CatalogRecords| {
            Some(state.without_held(|catalog, record| held.contains(catalog, record)))
        }))
    }
}
