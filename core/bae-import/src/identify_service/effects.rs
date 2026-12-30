//! The work each effect of a run asks: lookups and release reads, run until
//! the run is cancelled.

use super::*;
use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::records::LookupRef;
use bae_catalogs::search::{CatalogNumberSearch, SearchQuery};
use bae_catalogs::servers::AskedServers;
use bae_catalogs::Failure;
use bae_identify::documents::ReleaseToRead;
use bae_identify::state::{Effect, FullReadState, PressingAnswer, PressingKey};

/// What one provider's lookup came to: the provider's answer, or how bae
/// broke on its way there or back — a request it could not make, an answer it
/// could not read.
fn outcome_of<T>(
    lookup: Result<T, Failure>,
) -> Result<Result<T, bae_catalogs::LookupFailure>, InternalFailure> {
    match lookup {
        Ok(answer) => Ok(Ok(answer)),
        Err(Failure::Lookup(failure)) => Ok(Err(failure)),
        Err(Failure::Internal(failure)) => Err(failure),
    }
}

/// Send what a lookup came to: `answered` with the provider's answer, or the
/// run's end where bae broke.
fn emit_answer<T>(
    tx: &mpsc::UnboundedSender<IdentifyEvent>,
    answer: Result<Result<T, bae_catalogs::LookupFailure>, InternalFailure>,
    answered: impl FnOnce(Result<T, bae_catalogs::LookupFailure>) -> IdentifyEvent,
) {
    match answer {
        Ok(outcome) => emit_step(tx, answered(outcome)),
        Err(failure) => emit_step(tx, IdentifyEvent::Broke { failure }),
    }
}

/// Look up a disc ID on MusicBrainz, keeping each match's document as the
/// answer states it. Empty when
/// MB has no hits — which the reducer treats as a settled signal with zero
/// results, ready for combine, exactly like a barcode that matched nothing.
async fn lookup_and_resolve(
    disc_id: &str,
    catalogs: &crate::CatalogSessions,
    run: &AskedServers,
    class: CallClass,
) -> Result<bae_identify::DiscIdAnswer, Failure> {
    let session = musicbrainz_session(catalogs, run).await?;
    let (results, documents) =
        session.lookup_musicbrainz_discid(disc_id, class).await?.into_iter().unzip();
    Ok(bae_identify::DiscIdAnswer { results, documents })
}

/// The session a run asks MusicBrainz with.
async fn musicbrainz_session(
    catalogs: &crate::CatalogSessions,
    run: &AskedServers,
) -> Result<bae_catalogs::providers::CatalogSession, Failure> {
    catalogs
        .search_session_for(LookupCatalog::MusicBrainz, Some(run))
        .await
        .map_err(|error| crate::ImportError::from(error).failure("asking MusicBrainz"))
}

/// Run one effect's work as a task of `tasks` until it ends or the run is
/// cancelled.
///
/// A cancelled run's lookup is dropped where it stands — mid-request, or
/// between a provider's retries while it waits out a busy server — so it
/// neither keeps asking a provider nobody is waiting on nor takes the
/// rate-limit slots the next run's requests need. A closed set, whose close
/// has cancelled the run, starts no work.
///
/// Work that panics is reported, and ends the run as broken on `event_tx`,
/// so the driver waiting on its answer goes on.
fn spawn_until_cancelled(
    tasks: &bae_diagnostics::OwnedTasks,
    token: &CancellationToken,
    event_tx: &mpsc::UnboundedSender<IdentifyEvent>,
    work: impl std::future::Future<Output = ()> + Send + 'static,
) {
    let token = token.clone();
    let event_tx = event_tx.clone();
    let started = tasks.spawn_to_end(
        "run an identify lookup",
        async move {
            token.run_until_cancelled(work).await;
        },
        move |failed| {
            emit_step(&event_tx, IdentifyEvent::Broke { failure: failed.into() });
        },
    );
    if let Err(closed) = started {
        tracing::debug!("identify: {closed}");
    }
}

/// Carry out `effect`, asking the catalogs and reading releases at `run`'s
/// servers. What `asked`, the run this one checks, was asked or read is
/// answered from it and from storage, and no catalog is asked.
pub(super) fn dispatch_effect(
    inner: Arc<IdentifyServiceInner>,
    run: AskedServers,
    effect: Effect,
    class: CallClass,
    asked: Option<Arc<RunLookups>>,
    event_tx: mpsc::UnboundedSender<IdentifyEvent>,
    token: CancellationToken,
) {
    if let Some(answer) = asked.as_ref().and_then(|asked| asked.answer(&effect)) {
        emit_step(&event_tx, answer);
        return;
    }
    let tasks = inner.tasks.clone();
    let catalogs = inner.catalogs.clone();
    // Where an effect that panics says the run broke.
    let broke_tx = event_tx.clone();
    match effect {
        Effect::LookupDiscid { disc_id } => {
            spawn_until_cancelled(&tasks, &token, &broke_tx, async move {
                let event = match lookup_and_resolve(&disc_id, &catalogs, &run, class).await {
                    Ok(answer) => {
                        IdentifyEvent::DiscidLookupAnswered { disc_id, outcome: Ok(answer) }
                    }
                    Err(Failure::Lookup(failure)) => {
                        IdentifyEvent::DiscidLookupAnswered { disc_id, outcome: Err(failure) }
                    }
                    Err(Failure::Internal(failure)) => IdentifyEvent::Broke { failure },
                };
                emit_step(&event_tx, event);
            });
        }

        Effect::LookupIsrcs { isrcs } => {
            spawn_until_cancelled(&tasks, &token, &broke_tx, async move {
                let lookup = async {
                    let session = musicbrainz_session(&catalogs, &run).await?;
                    session.lookup_musicbrainz_isrcs(&isrcs, class).await
                }
                .await;
                let answer = outcome_of(lookup);
                emit_answer(&event_tx, answer, |outcome| IdentifyEvent::IsrcLookupAnswered {
                    outcome,
                });
            });
        }

        // Each provider is asked on its own task and answers for itself, so
        // one landing never waits on the other.
        Effect::LookupBarcode { source, barcode } => {
            spawn_until_cancelled(&tasks, &token, &broke_tx, async move {
                let query = SearchQuery::Barcode { barcode: barcode.clone() };
                let lookup = async {
                    let session =
                        catalogs.search_session_for(source, Some(&run)).await.map_err(|error| {
                            crate::ImportError::from(error).failure(&format!(
                                "asking {} a search for {:?}",
                                source.as_str(),
                                query
                            ))
                        })?;
                    bae_catalogs::search::search_source(&session, source, &query, class).await
                }
                .await;
                let answer = outcome_of(lookup);
                emit_answer(&event_tx, answer, |outcome| IdentifyEvent::BarcodeLookupAnswered {
                    source,
                    for_barcode: barcode,
                    outcome,
                });
            });
        }

        // The one query every provider is asked, once the identifiers have
        // come back with nothing — the same query the Search section's General
        // tab sends.
        Effect::SearchTitle { source, query } => {
            spawn_until_cancelled(&tasks, &token, &broke_tx, async move {
                let search = SearchQuery::General {
                    artist: query.artist.clone(),
                    album: query.album.clone(),
                };
                let lookup = async {
                    let session =
                        catalogs.search_session_for(source, Some(&run)).await.map_err(|error| {
                            crate::ImportError::from(error).failure(&format!(
                                "asking {} a search for {:?}",
                                source.as_str(),
                                search
                            ))
                        })?;
                    bae_catalogs::search::search_source(&session, source, &search, class).await
                }
                .await;
                let answer = outcome_of(lookup);
                emit_answer(&event_tx, answer, |outcome| IdentifyEvent::SearchAnswered {
                    source,
                    outcome,
                });
            });
        }

        // Each record is read through the one place a pick reads it from, as
        // far as ranking it needs; picking an offered row reads the rest.
        // The reads run side by side, each catalog's client keeping to its
        // limit, and answer in the order the effect names them.
        Effect::ReadReleases { releases, audio } => {
            let release_reads = inner.release_reads.clone();
            let diagnostics = inner.diagnostics.clone();
            spawn_until_cancelled(&tasks, &token, &broke_tx, async move {
                let reads = releases.iter().map(|release| async {
                    // A read bae broke on has ended the run, which drops the
                    // others.
                    let asked = asked.as_deref();
                    read_release(
                        &release_reads,
                        &diagnostics,
                        asked,
                        release,
                        &run,
                        class,
                        &event_tx,
                    )
                    .await
                    .ok_or(())
                });
                let Ok(stored) = futures_util::future::try_join_all(reads).await else {
                    return;
                };
                let read = releases
                    .iter()
                    .zip(stored)
                    .map(|(release, stored)| bae_identify::documents::ReleaseReading {
                        release: release.release().clone(),
                        document: stored.map(|stored| {
                            bae_identify::documents::ReleaseDocument::of(stored, &audio)
                        }),
                    })
                    .collect();
                emit_step(&event_tx, IdentifyEvent::ReleasesRead { read });
            });
        }

        // Read where a pick reads it, every page of it, so MusicBrainz is
        // asked which release links it.
        Effect::ReadInFull { release, audio } => {
            let release_reads = inner.release_reads.clone();
            let diagnostics = inner.diagnostics.clone();
            let earlier = asked.as_ref().and_then(|asked| asked.read_in_full(&release)).cloned();
            spawn_until_cancelled(&tasks, &token, &broke_tx, async move {
                let full = |prepared, musicbrainz_failure| {
                    Box::new(bae_identify::documents::FullReading {
                        document: bae_identify::documents::ReleaseDocument::of(prepared, &audio),
                        musicbrainz_failure,
                    })
                };
                let outcome = match earlier {
                    Some(FullReadState::Failed(failed)) if failed.source == Catalog::Discogs => {
                        Err(failed.failure)
                    }
                    Some(earlier @ (FullReadState::Read | FullReadState::Failed(_))) => {
                        let stored =
                            stored_release(&release_reads, &diagnostics, &release, &event_tx);
                        let Some(stored) = stored.await else {
                            return;
                        };
                        let musicbrainz_failure = match earlier {
                            FullReadState::Failed(failed) => Some(failed.failure),
                            FullReadState::Read | FullReadState::Reading => None,
                        };
                        Ok(full(stored, musicbrainz_failure))
                    }
                    // A run that settled left no read under way.
                    Some(FullReadState::Reading) | None => {
                        let depth = bae_catalogs::payloads::ReadDepth::Complete;
                        match release_reads.release(&release, depth, class, Some(&run)).await {
                            Ok(prepared) => {
                                let failure = prepared.stored.musicbrainz_failure();
                                Ok(full(prepared, failure))
                            }
                            Err(error) => match read_failure(&release, error) {
                                Failure::Lookup(failure) => Err(failure),
                                Failure::Internal(failure) => {
                                    emit_step(&event_tx, IdentifyEvent::Broke { failure });
                                    return;
                                }
                            },
                        }
                    }
                };
                emit_step(&event_tx, IdentifyEvent::FullReadAnswered { release, outcome });
            });
        }

        // A link is read the way an offered record is, and what it reads is
        // checked against the library as a search's answer is; a barcode or a
        // catalog number is searched on the one catalog.
        Effect::LookupPressing { source, key } => {
            let release_reads = inner.release_reads.clone();
            let diagnostics = inner.diagnostics.clone();
            spawn_until_cancelled(&tasks, &token, &broke_tx, async move {
                let lookup = match &key {
                    PressingKey::Link { release } => {
                        // Read, not held: the documents read for the rows the
                        // run offers hold what it stores.
                        let found = |stored: bae_catalogs::source_release::PreparedRelease| {
                            PressingAnswer::Releases(vec![
                                bae_catalogs::search::MetadataResult::of_release(&stored.release),
                            ])
                        };
                        match asked.as_deref().and_then(|asked| asked.read_of(release)) {
                            Some(Ok(())) => {
                                let stored = stored_release(
                                    &release_reads,
                                    &diagnostics,
                                    release,
                                    &event_tx,
                                );
                                let Some(stored) = stored.await else {
                                    return;
                                };
                                Ok(found(stored))
                            }
                            Some(Err(failure)) => Err(Failure::Lookup(failure)),
                            None => {
                                let depth = bae_catalogs::payloads::ReadDepth::Identification;
                                match release_reads.release(release, depth, class, Some(&run)).await
                                {
                                    Ok(stored) => Ok(found(stored)),
                                    // The catalog has no page for the release
                                    // the link names, which is its answer.
                                    Err(crate::ImportError::Catalog(error))
                                        if error.is_absent() =>
                                    {
                                        Ok(PressingAnswer::NoPage)
                                    }
                                    Err(error) => Err(read_failure(release, error)),
                                }
                            }
                        }
                    }
                    PressingKey::Barcode { barcode } => {
                        let query = SearchQuery::Barcode { barcode: barcode.clone() };
                        async {
                            let session = catalogs
                                .search_session_for(source, Some(&run))
                                .await
                                .map_err(|error| {
                                    crate::ImportError::from(error).failure(&format!(
                                        "asking {} a search for {:?}",
                                        source.as_str(),
                                        query
                                    ))
                                })?;
                            bae_catalogs::search::search_source(&session, source, &query, class)
                                .await
                        }
                        .await
                        .map(PressingAnswer::Releases)
                    }
                    PressingKey::CatalogNumber { number, label, artist } => {
                        let query = CatalogNumberSearch {
                            number: number.clone(),
                            artist: artist.clone(),
                            label: Some(label.clone()),
                        };
                        async {
                            let session = catalogs
                                .search_session_for(source, Some(&run))
                                .await
                                .map_err(|error| {
                                    crate::ImportError::from(error).failure(&format!(
                                        "asking {} a search for {:?}",
                                        source.as_str(),
                                        query
                                    ))
                                })?;
                            bae_catalogs::search::search_source(&session, source, &query, class)
                                .await
                        }
                        .await
                        .map(PressingAnswer::Releases)
                    }
                };
                let answer = outcome_of(lookup);
                emit_answer(&event_tx, answer, |outcome| IdentifyEvent::PressingLookupAnswered {
                    source,
                    key,
                    outcome,
                });
            });
        }

        // What was read stays true whether or not the run stays current, so
        // the driver writes it ahead of the step's state (`Driver::advance`)
        // and a write that fails breaks the run.
        Effect::KeepAlbumLinks { .. } => {
            unreachable!("the driver keeps what a run read of albums before dispatching")
        }

        // A number in effect is searched under the artist it is narrowed to,
        // and never under a label: the catalog searched may spell the label
        // otherwise than the release that carries the number.
        Effect::LookupCatalog { source, catalog, artist } => {
            spawn_until_cancelled(&tasks, &token, &broke_tx, async move {
                let query = CatalogNumberSearch {
                    number: catalog.clone(),
                    artist: artist.clone(),
                    label: None,
                };
                let lookup = async {
                    let session =
                        catalogs.search_session_for(source, Some(&run)).await.map_err(|error| {
                            crate::ImportError::from(error).failure(&format!(
                                "asking {} a search for {:?}",
                                source.as_str(),
                                query
                            ))
                        })?;
                    bae_catalogs::search::search_source(&session, source, &query, class).await
                }
                .await;
                let answer = outcome_of(lookup);
                emit_answer(&event_tx, answer, |outcome| IdentifyEvent::CatalogLookupAnswered {
                    source,
                    for_catalog: catalog,
                    artist,
                    outcome,
                });
            });
        }
    }
}

/// Why `release` could not be read.
fn read_failure(release: &LookupRef, error: crate::ImportError) -> Failure {
    error.failure(&format!("reading {} release {}", release.catalog().as_str(), release.key()))
}

/// `release` as stored, which the run this one checks read, and whose lookups
/// keep it stored. `None` when it can't be read from storage, which is a bug:
/// it is reported, and the run has been told, and ends.
async fn stored_release(
    release_reads: &crate::ReleaseReads,
    diagnostics: &bae_diagnostics::Diagnostics,
    release: &LookupRef,
    event_tx: &mpsc::UnboundedSender<IdentifyEvent>,
) -> Option<bae_catalogs::source_release::PreparedRelease> {
    let error = match release_reads.stored(release).await {
        Ok(Some(stored)) => return Some(stored),
        Ok(None) => crate::ImportError::from(DbError::unreadable(
            "a release that a check's lookups keep stored",
            "not stored",
        )),
        Err(error) => error,
    };
    let what = "read a release that a check's lookups keep stored";
    diagnostics.report_failure(what, &error);
    let failure = InternalFailure {
        detail: format!(
            "{what}: {} release {}: {error}",
            release.catalog().as_str(),
            release.key()
        ),
    };
    emit_step(event_tx, IdentifyEvent::Broke { failure });
    None
}

/// `read`'s release as ranking needs it, or why its catalog could not give it:
/// where `asked`, the run this one checks, read it, as that read went, and
/// otherwise from storage or read where `read` says. `None` when bae broke
/// reading it: the run has then been told, and ends.
async fn read_release(
    release_reads: &crate::ReleaseReads,
    diagnostics: &bae_diagnostics::Diagnostics,
    asked: Option<&RunLookups>,
    read: &ReleaseToRead,
    run: &AskedServers,
    class: CallClass,
    event_tx: &mpsc::UnboundedSender<IdentifyEvent>,
) -> Option<Result<bae_catalogs::source_release::PreparedRelease, bae_catalogs::LookupFailure>> {
    match asked.and_then(|asked| asked.read_of(read.release())) {
        Some(Ok(())) => {
            let stored = stored_release(release_reads, diagnostics, read.release(), event_tx);
            return stored.await.map(Ok);
        }
        Some(Err(failure)) => return Some(Err(failure)),
        None => {}
    }
    let prepared = match read {
        ReleaseToRead::ReleaseLookup(release) => {
            let depth = bae_catalogs::payloads::ReadDepth::Identification;
            release_reads.release(release, depth, class, Some(run)).await
        }
        ReleaseToRead::DiscIdAnswer(answered) => {
            release_reads.disc_id_release(answered, class, Some(run)).await
        }
    };
    let error = match prepared {
        Ok(stored) => return Some(Ok(stored)),
        Err(error) => error,
    };
    match read_failure(read.release(), error) {
        Failure::Lookup(failure) => Some(Err(failure)),
        Failure::Internal(failure) => {
            emit_step(event_tx, IdentifyEvent::Broke { failure });
            None
        }
    }
}

#[cfg(test)]
#[path = "effects_tests.rs"]
mod tests;
