//! A person's page asks the catalogs: what each linked source says of them,
//! the artists a catalog lists under a name, and a picture a source shows,
//! kept for the person.

use super::*;
use crate::person_record_link::BridgePersonRecordLink;
use crate::types::BridgePersonEditText;
use bae_catalogs::artist_search::CatalogSearchState;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::person_sources::{PersonSourcesRequest, SourcesSnapshot};
use bae_catalogs::providers::CatalogSession;
use bae_catalogs::rate_limiter::CallClass;
use bae_diagnostics::{error_kind, ErrorFields, TypedError};

use super::answer_watch::{ask_panics, AnswerWatch, AskedRead, LibraryRead, NoLibraryRead};

/// Why a person's page could not ask the catalogs.
#[derive(Debug, thiserror::Error)]
pub(crate) enum PersonCatalogError {
    #[error(transparent)]
    Database(#[from] bae_store::DbError),
    /// The artist is no person of this library.
    #[error("artist {0} is not in the library")]
    PersonMissing(String),
    #[error(transparent)]
    Catalog(#[from] bae_catalogs::CatalogError),
    /// The stored Discogs key could not be read.
    #[cfg(desktop)]
    #[error(transparent)]
    Session(#[from] bae_import::CatalogSessionError),
    /// A source's picture could not be fetched.
    #[error(transparent)]
    Image(#[from] bae_local_cache::images::ImageCacheError),
    #[error(transparent)]
    Library(#[from] bae_app_base::LibraryError),
    /// The language is no language tag.
    #[error(transparent)]
    InvalidLanguage(#[from] bae_util::name_key::InvalidLanguage),
}

impl TypedError for PersonCatalogError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            PersonCatalogError {
                Database,
                PersonMissing,
                Catalog,
                #[cfg(desktop)]
                Session,
                Image,
                Library,
                InvalidLanguage,
            }
        ));
        match self {
            Self::Database(error) => error.record(fields),
            Self::Catalog(error) => error.record(fields),
            #[cfg(desktop)]
            Self::Session(error) => error.record(fields),
            Self::Image(error) => error.record(fields),
            Self::Library(error) => error.record(fields),
            Self::InvalidLanguage(error) => error.record(fields),
            Self::PersonMissing(_) => {}
        }
    }
}

/// The menus of a person's editor, pulled as the sources answer and as the
/// language the editor shows changes, until cancelled; cancelling them ends
/// the asks.
pub(crate) type PersonSourceMenusWatch = SourcesWatch<Option<BridgePersonEditText>, SourceMenus>;

/// What a person's sources say, pulled with a live read `L` of the library.
pub(super) type SourcesWatch<L, V> = AnswerWatch<SourcesSnapshot, L, V>;

/// The pictures the sources of a person show, each with whether a picture kept
/// for the person copies it: pulled as the sources answer and as the person's
/// kept pictures change, ended as the menus are.
pub(crate) type PersonSourcePicturesWatch = SourcesWatch<KeptFlags, SourcePictureSections>;

/// For each address asked, whether a picture kept for the person copies the
/// source picture at it.
pub(super) type KeptFlags = Vec<(String, bool)>;

/// Where a search of a catalog's artists stands, pulled as it changes.
pub(crate) type CatalogSearchWatch = AnswerWatch<CatalogSearchState, (), CatalogSearchState>;

impl PersonCatalogError {
    pub(crate) fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        match self {
            Self::Database(error) => bae_diagnostics::database_category(error),
            Self::PersonMissing(_) => C::ChangedMeanwhile,
            Self::Catalog(error) => error.category(),
            Self::Image(error) => error.category(),
            #[cfg(desktop)]
            Self::Session(_) => C::Config,
            Self::Library(error) => error.category(),
            Self::InvalidLanguage(_) => C::Config,
        }
    }
}

impl PeopleServices {
    /// The session that asks the catalogs for a person's page: Discogs with
    /// the stored key where this device keeps one, which a phone does not.
    pub(super) async fn person_catalog_session(
        &self,
    ) -> Result<CatalogSession, PersonCatalogError> {
        #[cfg(desktop)]
        {
            Ok(self.library.catalogs().session().await?)
        }
        #[cfg(not(desktop))]
        {
            Ok(CatalogSession::new(
                None,
                vec![LookupCatalog::MusicBrainz],
                self.library.providers().clone(),
            ))
        }
    }

    /// The menus of the editor of the person `person_id` for the library
    /// language `language`, or the library's first when it is none or the
    /// library does not keep it, as the sources the person's linked records
    /// lead to answer. The language follows the one the editor's text read
    /// shows for the same ask.
    pub(crate) async fn subscribe_person_source_menus(
        &self,
        person_id: &str,
        language: Option<&str>,
    ) -> Result<PersonSourceMenusWatch, PersonCatalogError> {
        let asked = language
            .map(|tag| {
                bae_util::name_key::NameKeys::for_language(tag).map(|keys| keys.tag().to_string())
            })
            .transpose()?;
        let text = self.library.manager().values_until_closed(
            crate::reads::person_text::follow_person_edit_text(
                self.library.store(),
                person_id,
                asked.as_deref(),
            ),
        );
        self.watch_person_sources(
            person_id,
            text,
            |snapshot, text: &Option<BridgePersonEditText>, discogs_page| {
                text.as_ref().map(|text| SourceMenus::of(snapshot, &text.language, discogs_page))
            },
        )
        .await
    }

    /// The pictures the sources the person `person_id`'s linked records lead
    /// to show, as they answer.
    pub(crate) async fn subscribe_person_source_pictures(
        &self,
        person_id: &str,
    ) -> Result<PersonSourcePicturesWatch, PersonCatalogError> {
        // The library answers for the addresses of the pictures the sources
        // show, and the read moves to new addresses as the sources answer.
        let kept = AskedRead::new(
            self.library.manager().until_closed(
                crate::reads::person_pictures::subscribe_source_pictures_kept(
                    self.library.store(),
                    person_id,
                ),
            ),
            Vec::new(),
            SourcePictureSections::addresses,
        );
        self.watch_person_sources(person_id, kept, |snapshot, kept: &KeptFlags, discogs_page| {
            Some(SourcePictureSections::of(snapshot, kept, discogs_page))
        })
        .await
    }

    /// Ask the sources the records `person_id` links lead to what they say of
    /// the person, bios in each of the library's languages, and pull what they
    /// say together with the live `library` read as `shown` turns them, which
    /// also takes the page of the Discogs record the person links.
    async fn watch_person_sources<L, V>(
        &self,
        person_id: &str,
        library: impl LibraryRead<SourcesSnapshot, L> + 'static,
        shown: impl Fn(&SourcesSnapshot, &L, Option<&url::Url>) -> Option<V> + Send + Sync + 'static,
    ) -> Result<SourcesWatch<L, V>, PersonCatalogError>
    where
        L: Clone + Send + 'static,
    {
        let linked =
            crate::reads::person_page::person_linked_records(self.library.store(), person_id)
                .await?
                .ok_or_else(|| PersonCatalogError::PersonMissing(person_id.to_string()))?;
        let languages = self.library.profiles().library_languages().await?;
        let record = |catalog| {
            linked
                .iter()
                .find(|record| {
                    record.catalog == bae_bridge_shared::BridgeLookupCatalog::from_core(catalog)
                })
                .map(|record| record.record_id.clone())
        };
        let discogs_page =
            crate::reads::person_text::linked_discogs_page(record(LookupCatalog::Discogs))?;
        let request = PersonSourcesRequest {
            musicbrainz: record(LookupCatalog::MusicBrainz),
            discogs: record(LookupCatalog::Discogs),
            languages,
        };
        let session = self.person_catalog_session().await?;
        let (sender, states) = tokio::sync::watch::channel(SourcesSnapshot::asking(&request));
        let stop = bae_app_base::CancellationToken::new();
        let (on_panic, panics) = ask_panics();
        self.library.manager().spawn_stoppable_task(
            "ask a person's sources",
            stop.clone(),
            async move { session.ask_person_sources(request, &sender, CallClass::REQUESTED).await },
            on_panic,
        )?;
        Ok(AnswerWatch::new(states, stop, panics, library, move |snapshot, read| {
            shown(snapshot, read, discogs_page.as_ref())
        }))
    }

    /// Search `catalog` for the artists listed under `name`, which the
    /// watch follows from searching to the answer. A search that panics is
    /// reported as a bug and ends the watch with it.
    pub(crate) async fn subscribe_catalog_artist_search(
        &self,
        catalog: LookupCatalog,
        name: &str,
    ) -> Result<CatalogSearchWatch, PersonCatalogError> {
        let session = self.person_catalog_session().await?;
        let name = name.to_string();
        let searching = CatalogSearchState::Searching { musicbrainz_busy: false };
        let (sender, states) = tokio::sync::watch::channel(searching);
        let stop = bae_app_base::CancellationToken::new();
        let (on_panic, panics) = ask_panics();
        self.library.manager().spawn_stoppable_task(
            "search a catalog for a person",
            stop.clone(),
            async move { session.ask_artist_search(catalog, &name, &sender).await },
            on_panic,
        )?;
        let shown = |state: &CatalogSearchState, (): &()| Some(state.clone());
        Ok(AnswerWatch::new(states, stop, panics, NoLibraryRead::default(), shown))
    }

    /// Link the person `person_id` to the record `record_id` in `catalog`. A
    /// person that takes the record has what its sources give fetched first,
    /// through the session a person's page asks, and stored in the same
    /// write. While MusicBrainz keeps the fetch waiting by turning everyone
    /// away, `link` says so.
    pub(crate) async fn link_person_catalog_record(
        &self,
        person_id: &str,
        catalog: LookupCatalog,
        record_id: &str,
        link: Option<&BridgePersonRecordLink>,
    ) -> Result<(), PersonCatalogError> {
        let session = self.person_catalog_session().await?;
        let records = self.library.records();
        let fill = match records
            .linked_person_to_fill(person_id, catalog, record_id)
            .await
            .map_err(bae_app_base::LibraryError::from)?
        {
            Some(target) => {
                let languages = self
                    .library
                    .profiles()
                    .library_languages()
                    .await
                    .map_err(bae_app_base::LibraryError::from)?;
                let fetch = |class| {
                    records.fetch_people_fills(
                        session.clone(),
                        std::sync::Arc::new(self.library.remote_images().clone()),
                        self.library.diagnostics(),
                        languages,
                        vec![target],
                        class,
                    )
                };
                let fills = match link {
                    Some(link) => {
                        let (class, work) = CallClass::REQUESTED.in_work(|| session.new_work());
                        let say = |waiting| {
                            link.say_waiting(waiting);
                            std::future::ready(Ok::<(), std::convert::Infallible>(()))
                        };
                        let Ok((fills, _)) =
                            session.saying_musicbrainz_waits(work, fetch(class), say).await;
                        link.say_waiting(false);
                        fills
                    }
                    None => fetch(CallClass::REQUESTED).await,
                }
                .map_err(bae_app_base::LibraryError::from)?;
                Some(bae_records::PeopleFillsWrite::new(
                    fills,
                    &**self.library.ids(),
                    self.library.store().now_utc(),
                ))
            }
            None => None,
        };
        Ok(records
            .link_person_catalog_record(person_id, catalog, record_id, fill)
            .await
            .map_err(bae_app_base::LibraryError::from)?)
    }

    /// The bytes of the picture a source shows at `url`, which core fetches
    /// and caches on every platform.
    pub(crate) async fn source_picture_bytes(
        &self,
        url: &str,
    ) -> Result<Vec<u8>, PersonCatalogError> {
        Ok(self.library.remote_images().fetch_required(url).await?.bytes)
    }

    /// Keep the picture at `url`, which a source shows, for the person
    /// `person_id`. Returns the picture's id.
    pub(crate) async fn keep_person_picture_from_url(
        &self,
        person_id: &str,
        url: &str,
    ) -> Result<String, PersonCatalogError> {
        let image = self.library.remote_images().fetch_required(url).await?;
        Ok(self
            .library
            .records()
            .keep_person_image(
                self.library.diagnostics(),
                person_id,
                image.bytes,
                Some(url.to_string()),
            )
            .await
            .map_err(bae_app_base::LibraryError::from)?)
    }
}

#[cfg(test)]
#[path = "person_catalogs_tests.rs"]
mod tests;
