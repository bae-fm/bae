use super::*;
use crate::candidate_search::SearchRun;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::rate_limiter::CallClass;
use bae_catalogs::search::SearchQuery;
use std::sync::Mutex;
use tokio_util::sync::CancellationToken;

/// The tokens that end the lookups under way of each candidate's typed search:
/// one search per candidate at a time, so a newer one's token takes the place of
/// the older one's, which is cancelled. Which catalogs a search still asks is in
/// its rows.
#[derive(Clone)]
pub(super) struct SearchLookups(Arc<Mutex<HashMap<crate::CandidateKey, CandidateLookups>>>);

/// The lookups of one candidate's search.
struct CandidateLookups {
    run: SearchRun,
    /// Ends every lookup of the search.
    stop: CancellationToken,
    /// Ends the lookup under way of each catalog.
    asking: HashMap<LookupCatalog, CancellationToken>,
}

/// What a lookup that starts has in the search's [`CandidateLookups`].
struct StartedLookup {
    /// Ends the lookup.
    stop: CancellationToken,
    /// Whether it took the place of one that was under way.
    replaces: bool,
}

impl SearchLookups {
    pub(super) fn new() -> Self {
        Self(Default::default())
    }

    /// The lookup of `catalog` in `key`'s search `run` starts, in place of any
    /// lookup of it under way, which is cancelled; `token` makes the search's
    /// own token for its first. `None` when a newer search of `key` has replaced
    /// it.
    fn start(
        &self,
        key: &crate::CandidateKey,
        run: SearchRun,
        catalog: LookupCatalog,
        token: impl FnOnce() -> CancellationToken,
    ) -> Option<StartedLookup> {
        let mut searches = self.0.lock().expect("search lookups lock poisoned");
        match searches.get(key) {
            Some(current) if current.run.number() > run.number() => return None,
            Some(current) if current.run.number() == run.number() => {}
            older => {
                if let Some(older) = older {
                    older.stop.cancel();
                }
                let lookups = CandidateLookups { run, stop: token(), asking: HashMap::new() };
                searches.insert(key.clone(), lookups);
            }
        }
        let lookups = searches.get_mut(key).expect("the search was stored above");
        let stop = lookups.stop.child_token();
        let replaced = lookups.asking.insert(catalog, stop.clone());
        if let Some(replaced) = &replaced {
            replaced.cancel();
        }
        Some(StartedLookup { stop, replaces: replaced.is_some() })
    }

    /// The lookup of `catalog` in `key`'s search `run` that `stop` ends is over.
    fn ended(
        &self,
        key: &crate::CandidateKey,
        run: SearchRun,
        catalog: LookupCatalog,
        stop: &CancellationToken,
    ) {
        let mut searches = self.0.lock().expect("search lookups lock poisoned");
        // A cancelled lookup gave its place up to the one that replaced it.
        if stop.is_cancelled() {
            return;
        }
        if let Some(lookups) = searches.get_mut(key) {
            if lookups.run.number() == run.number() {
                lookups.asking.remove(&catalog);
            }
        }
    }

    /// Give up the lookup of `catalog` under way in each of the searches `runs`.
    fn give_up(&self, runs: &[SearchRun], catalog: LookupCatalog) {
        let mut searches = self.0.lock().expect("search lookups lock poisoned");
        for lookups in searches.values_mut().filter(|lookups| runs.contains(&lookups.run)) {
            if let Some(stop) = lookups.asking.remove(&catalog) {
                stop.cancel();
            }
        }
    }
}

/// Search results grouped by release group, with the per-release library dupe
/// statuses the UI looks up by release id.
#[derive(Debug, Clone)]
pub struct GroupedSearchResults {
    pub groups: Vec<bae_identify::release_group::ReleaseGroup>,
    pub statuses: Vec<bae_records::LibraryStatus>,
}

impl ImportServiceHandle {
    /// Submit a candidate's typed search, stored before any source is asked,
    /// over whatever search the candidate had: one search per candidate at a
    /// time, because the pane shows one result area. Each source's answer
    /// lands on the stored search as it arrives, which the candidate's
    /// runtime read delivers.
    pub async fn start_candidate_search(
        &self,
        candidate_key: crate::CandidateKey,
        query: SearchQuery,
    ) -> Result<(), crate::ImportError> {
        let this = self.clone();
        self.committed(async move {
            let sources = this.catalog_availability().await?;
            let tables = &this.services.tables;
            let (run, asked) =
                tables.start_candidate_search(&candidate_key, &query, &sources).await?;
            for source in asked {
                this.spawn_source_search(candidate_key.clone(), query.clone(), source, run);
            }
            Ok(())
        })
        .await
    }

    /// Re-ask only the sources that failed, keeping what the others found and
    /// leaving a source still searching to its answer already out. Asks
    /// nothing when the candidate has no search, or none of its sources
    /// failed.
    pub async fn retry_candidate_search(
        &self,
        candidate_key: crate::CandidateKey,
    ) -> Result<(), crate::ImportError> {
        let this = self.clone();
        self.committed(async move {
            let retried = this.services.tables.retry_candidate_search(&candidate_key).await?;
            let Some((run, query, sources)) = retried else {
                debug!("retry_candidate_search: {candidate_key} has no source to re-ask");
                return Ok(());
            };
            for source in sources {
                this.spawn_source_search(candidate_key.clone(), query.clone(), source, run);
            }
            Ok(())
        })
        .await
    }

    /// Whether the library asks each catalog, as the preferences stand.
    async fn catalog_availability(
        &self,
    ) -> Result<Vec<bae_preferences::CatalogAvailability>, bae_store::DbError> {
        Ok(bae_preferences::preferences(&self.services.store)
            .await?
            .catalog_availability(self.services.catalogs.build_servers()))
    }

    /// Whether the library asks `catalog`, as the preferences stand.
    async fn catalog_state(
        &self,
        catalog: LookupCatalog,
    ) -> Result<bae_preferences::SourceAvailability, bae_store::DbError> {
        Ok(self
            .catalog_availability()
            .await?
            .into_iter()
            .find(|entry| entry.catalog == catalog)
            .expect("every catalog has an entry")
            .state)
    }

    /// Another server was picked for `catalog`, or the catalog was switched
    /// off. Each search whose row still asks the catalog asks it again, at the
    /// server now picked. Where the catalog can't be asked, its part of every search
    /// closes, wherever the person is looking, and the releases it returned
    /// go.
    ///
    /// Called after the preference is written, so every search started from
    /// here on reads it.
    pub async fn stop_asking_source(
        &self,
        catalog: LookupCatalog,
    ) -> Result<(), bae_store::DbError> {
        if !self.catalog_state(catalog).await?.is_on() {
            let closed = self.services.tables.switch_search_source_off(catalog).await?;
            // The answers to their closed parts would land nowhere. A search
            // stored since then, which read the catalog as on, goes on asking it.
            self.searches.give_up(&closed, catalog);
            return Ok(());
        }
        let asking = self.services.tables.searches_asking(catalog).await?;
        for (candidate_key, run, query) in asking {
            self.spawn_source_search(candidate_key, query, catalog, run);
        }
        Ok(())
    }

    /// Run one source's part of a search and land it on the search's run,
    /// which takes it only while that part is still searching. A newer search
    /// of the candidate, a lookup that replaces this one and the service's stop
    /// give the lookup up, and then nothing lands; the stop waits for a landing
    /// under way.
    fn spawn_source_search(
        &self,
        candidate_key: crate::CandidateKey,
        query: SearchQuery,
        source: LookupCatalog,
        run: SearchRun,
    ) {
        let Some(StartedLookup { stop, replaces }) =
            self.searches.start(&candidate_key, run, source, || self.tasks.stop_token())
        else {
            debug!("{candidate_key}'s search was replaced before {} was asked", source.as_str());
            return;
        };
        let catalogs = self.services.catalogs.clone();
        let (class, work) = CallClass::AWAITED.in_work(|| catalogs.new_work());
        let tables = self.services.tables.clone();
        let diagnostics = self.services.diagnostics.clone();
        let searches = self.searches.clone();
        let started = self.tasks.spawn_to_end(
            "search one source",
            async move {
                // A lookup that panics lands as failed, so its source stops
                // showing a search under way.
                let lookup = bae_util::task_failure::caught("ask one source a search", async {
                    let what = "Record a search's wait on MusicBrainz";
                    let unrecorded = |error: bae_store::DbError| {
                        diagnostics.report_failure(what, &error);
                        bae_catalogs::Failure::Internal(bae_catalogs::InternalFailure {
                            detail: format!("{what}: {error}"),
                        })
                    };
                    // The lookup that this one replaces may have been waiting on
                    // musicbrainz.org; this one says so where it waits too.
                    if replaces && source == LookupCatalog::MusicBrainz {
                        let waits = tables.set_candidate_search_musicbrainz_busy(run, false);
                        waits.await.map_err(unrecorded)?;
                    }
                    let session = catalogs.search_session(source).await.map_err(|error| {
                        crate::ImportError::from(error).failure(&format!(
                            "asking {} a search for {:?}",
                            source.as_str(),
                            query
                        ))
                    })?;
                    let asking =
                        bae_catalogs::search::search_source(&session, source, &query, class);
                    // The landing of the answer ends what the last of these
                    // writes says.
                    let asked = catalogs
                        .saying_musicbrainz_waits(work, asking, |busy| {
                            tables.set_candidate_search_musicbrainz_busy(run, busy)
                        })
                        .await;
                    match asked {
                        Ok((found, _busy)) => found,
                        Err(error) => Err(unrecorded(error)),
                    }
                });
                let Some(looked_up) = stop.run_until_cancelled(lookup).await else {
                    return;
                };
                let found = match looked_up {
                    Ok(found) => found,
                    Err(failed) => {
                        Err(bae_catalogs::Failure::Internal(diagnostics.panicked(failed).into()))
                    }
                };
                let landing = Landing { key: &candidate_key, run, source, stop: &stop };
                land_source_search(&tables, &diagnostics, landing, found).await;
                searches.ended(&candidate_key, run, source, &stop);
            },
            // The landing is what panicked, so nothing is left to land.
            |_| {},
        );
        if let Err(closed) = started {
            debug!("{closed}");
        }
    }

    /// Ask one source a typed query, check library status, and bundle the
    /// results into release-group cards in one call.
    ///
    /// The one-shot path: an automation client names the catalog, waits for the
    /// answer, and holds no run of its own. It asks the catalog at the server
    /// the person picked, and fails where the catalog can't be asked. A person's search is a run — [`Self::start_candidate_search`] —
    /// because its two catalogs land separately and the pane draws each as it
    /// does.
    pub async fn search_with_status(
        &self,
        query: SearchQuery,
        source: LookupCatalog,
    ) -> Result<GroupedSearchResults, crate::ImportError> {
        use bae_catalogs::CatalogError;
        use bae_preferences::SourceAvailability;
        use bae_records::LibraryCheck;

        match self.catalog_state(source).await? {
            SourceAvailability::On => {}
            SourceAvailability::NotConfigured => {
                return Err(CatalogError::DiscogsNotConfigured.into())
            }
            SourceAvailability::Off => {
                return Err(CatalogError::SwitchedOff { catalog: source.catalog() }.into())
            }
        }
        let results = bae_catalogs::search::search_provider(
            &self.services.catalogs.search_session(source).await?,
            source,
            &query,
            CallClass::REQUESTED,
        )
        .await?;

        let checks: Vec<LibraryCheck> = results.iter().map(LibraryCheck::from).collect();

        let statuses = self.services.records.check_releases_in_library(&checks).await?;

        let status_map: HashMap<String, bae_records::LibraryStatus> =
            statuses.into_iter().map(|s| (s.release_id.clone(), s)).collect();

        // `check_releases_in_library` returns exactly one status per input check,
        // keyed by `release_id`, so a miss is a broken invariant. Surface it: a
        // fabricated "not in library" default would silently misclassify it.
        let mut statuses = Vec::with_capacity(results.len());
        for r in &results {
            let status = status_map.get(&r.release_id).cloned().ok_or_else(|| {
                crate::ImportError::Internal {
                    detail: format!("library status missing for release {}", r.release_id),
                }
            })?;
            statuses.push(status);
        }

        // Grouping is the UI's shape, so core computes it: the search surface
        // renders one card per release group with its pressings beneath.
        // A typed search has no candidate text behind it to rank by, so the
        // rows keep the pressing-year order alone.
        let groups = bae_identify::release_group::group_results(
            bae_identify::release_group::unranked(results),
            None,
        );

        Ok(GroupedSearchResults { groups, statuses })
    }
}

/// Where the answer of one lookup lands.
struct Landing<'a> {
    key: &'a crate::CandidateKey,
    run: SearchRun,
    source: LookupCatalog,
    /// Ends the lookup, which then lands nothing more.
    stop: &'a CancellationToken,
}

/// Land one source's answer on its part of a search. The search was started by
/// a person who is not waiting on this answer, so a landing that cannot be
/// written is reported as a bug and stored as the source's failure. The source
/// reads as searching until one of the two is stored.
async fn land_source_search(
    tables: &crate::tables::ImportTables,
    diagnostics: &bae_diagnostics::Diagnostics,
    landing: Landing<'_>,
    found: bae_catalogs::search::SourceLookup,
) {
    let Landing { key, run, source, stop } = landing;
    let nowhere = || debug!("{key}'s {} search is no longer searching", source.as_str());
    let error = match tables.land_candidate_search(run, source, found).await {
        Ok(true) => return,
        Ok(false) => return nowhere(),
        Err(error) => error,
    };
    let what = format!("land {key}'s {} search", source.as_str());
    diagnostics.report_failure_as(
        "Store the answer to a candidate search",
        &error,
        &format_args!("{what}: {}", bae_util::error_text::CauseChain(&error)),
    );
    // The lookup that replaced this one answers the part.
    if stop.is_cancelled() {
        return;
    }
    let failed = bae_catalogs::Failure::Internal(bae_catalogs::InternalFailure {
        detail: format!("{what}: {error}"),
    });
    let (operation, what) = ("Record the failed candidate search", format!("{what} as failed"));
    let stored = crate::stored_end::store_end(diagnostics, operation, &what, stop, || {
        tables.land_candidate_search(run, source, Err(failed.clone()))
    });
    if stored.await == Some(false) {
        nowhere();
    }
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
