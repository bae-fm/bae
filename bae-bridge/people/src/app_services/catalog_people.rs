//! The people the catalogs find for a name typed into an artist picker
//! (§2.3, the artist field's dropdown), without the people whose record a
//! library person links: the catalogs' answer, pulled with a live read of
//! which of the people it found the library doesn't hold.

use bae_catalogs::artist_search::{CatalogPeopleState, ShownCatalogPeople};

use super::answer_watch::{ask_panics, AnswerWatch, AskedRead};
use super::*;

/// Where the catalogs' search for a typed name stands, pulled as it answers
/// and as the library comes to link or stops linking the records it found.
pub(crate) type CatalogPeopleWatch =
    AnswerWatch<CatalogPeopleState, ShownCatalogPeople, CatalogPeopleState>;

impl PeopleServices {
    /// Search the catalogs this device asks (MusicBrainz, and Discogs with a
    /// stored key) for the people listed under `name`, which the watch
    /// follows from searching to the answer, with only the people whose
    /// record no library person links. A search that panics is reported as a
    /// bug and ends the watch with it.
    pub(crate) async fn subscribe_catalog_people(
        &self,
        name: &str,
    ) -> Result<CatalogPeopleWatch, PersonCatalogError> {
        let session = self.person_catalog_session().await?;
        let name = name.to_string();
        let (sender, states) = tokio::sync::watch::channel(CatalogPeopleState::Searching);
        let stop = bae_app_base::CancellationToken::new();
        let (on_panic, panics) = ask_panics();
        self.library.manager().spawn_stoppable_task(
            "search the catalogs for a typed name",
            stop.clone(),
            async move {
                let answers =
                    futures_util::future::join_all(session.asked().iter().map(|catalog| {
                        let (catalog, name, session) = (*catalog, &name, &session);
                        async move {
                            (
                                catalog,
                                session
                                    .search_artists(
                                        catalog,
                                        name,
                                        bae_catalogs::rate_limiter::CallClass::REQUESTED,
                                    )
                                    .await,
                            )
                        }
                    }))
                    .await;
                sender.send_replace(CatalogPeopleState::of(&name, answers));
            },
            on_panic,
        )?;
        // The library answers for the people the catalogs found, and the read
        // moves to them once the catalogs answer.
        let unheld = AskedRead::new(
            self.library
                .manager()
                .until_closed(self.library.views().subscribe_unheld_catalog_people()),
            Vec::new(),
            |state: &CatalogPeopleState| state.people().to_vec(),
        );
        Ok(AnswerWatch::new(states, stop, panics, unheld, |state, unheld: &ShownCatalogPeople| {
            Some(state.showing(unheld.clone()))
        }))
    }
}
