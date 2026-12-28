//! Reading a catalog release for import: from the release stored when
//! something last read it, or fetched from its catalog.

use crate::{CatalogApplyStep, CatalogApplySteps, CatalogSessions, ImportError};
use bae_catalogs::payloads::{DiscIdRelease, ReadDepth, ReleasePayloads};
use bae_catalogs::rate_limiter::CallClass;
use bae_catalogs::records::LookupRef;
use bae_catalogs::source_release::PreparedRelease;
use std::future::Future;
use std::pin::Pin;

mod apply_step_writes;
mod undeleted_row;
mod wait_writes;

/// A catalog read of a release, boxed. Every async function above a read,
/// up to the import, holds its future until it is awaited, and a debug
/// build's poll frames hold it again; a boxed read is one pointer in each.
type CatalogRead<'a> =
    Pin<Box<dyn Future<Output = Result<ReleasePayloads, ImportError>> + Send + 'a>>;

/// A task set nothing closes, for a service a test makes on its own.
#[cfg(test)]
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
pub(crate) fn test_tasks() -> bae_diagnostics::OwnedTasks {
    bae_diagnostics::OwnedTasks::new(
        bae_diagnostics::Diagnostics::noop(),
        tokio::runtime::Handle::current(),
        tokio_util::sync::CancellationToken::new(),
    )
}

/// Where import reads a catalog release: the store holding releases already
/// read, and the catalogs to fetch one from.
#[derive(Clone)]
pub struct ReleaseReads {
    tables: crate::tables::ImportTables,
    catalogs: CatalogSessions,
    /// Reports a delete of a dropped apply's step that fails.
    diagnostics: bae_diagnostics::Diagnostics,
    /// The import service's set, which the delete of a dropped apply's step
    /// runs in.
    tasks: bae_diagnostics::OwnedTasks,
    /// The links to an album that wait on MusicBrainz, which their row states.
    waiting_links: wait_writes::WaitingLinks,
}

impl ReleaseReads {
    /// Reads over `tables` and `catalogs`. A task of `tasks` deletes the step
    /// of a dropped apply, and `diagnostics` reports a delete that fails.
    pub fn new(
        tables: crate::tables::ImportTables,
        catalogs: CatalogSessions,
        diagnostics: bae_diagnostics::Diagnostics,
        tasks: bae_diagnostics::OwnedTasks,
    ) -> Self {
        let waiting_links = wait_writes::WaitingLinks::default();
        Self { tables, catalogs, diagnostics, tasks, waiting_links }
    }

    /// The release `release_ref` names, read to `depth`, from storage or
    /// fetched now. A stored release is fetched again only when that could
    /// add what its fetch missed at this depth: a complete read of a release
    /// an identify run read reads the rest before anything applies it. It is
    /// fetched again at least as deep as it was stored, and the answer is the
    /// stored reading unless the new one is fuller (see
    /// [`bae_catalogs::source_release::Shortfall`]).
    /// Nothing is stored here: the write that names the release stores it.
    pub(crate) async fn release(
        &self,
        release_ref: &LookupRef,
        depth: ReadDepth,
        class: CallClass,
    ) -> Result<PreparedRelease, ImportError> {
        self.prepare(
            release_ref,
            depth,
            class,
            |depth, class| self.fetch(release_ref, depth, class),
            &CatalogApplySteps::unread(),
        )
        .await
    }

    /// The release an apply of `release_ref` reads, read whole as
    /// `Self::release` reads it for a person waiting on it, with a fetch
    /// told to `steps`.
    pub async fn applied_release(
        &self,
        release_ref: &LookupRef,
        steps: &CatalogApplySteps,
    ) -> Result<PreparedRelease, ImportError> {
        let stored = self.stored(release_ref).await?;
        self.applied_release_over(stored, release_ref, steps).await
    }

    /// [`Self::applied_release`] for a caller that has read `stored`, what
    /// [`Self::stored`] returns for `release_ref`.
    pub(crate) async fn applied_release_over(
        &self,
        stored: Option<PreparedRelease>,
        release_ref: &LookupRef,
        steps: &CatalogApplySteps,
    ) -> Result<PreparedRelease, ImportError> {
        let read = |depth, class| self.fetch(release_ref, depth, class);
        self.stored_or_fetched(
            stored,
            release_ref,
            ReadDepth::Complete,
            CallClass::AWAITED,
            read,
            steps,
        )
        .await
    }

    /// The release `release_ref` names as the library stores it, or `None`
    /// when no row names it.
    pub(crate) async fn stored(
        &self,
        release_ref: &LookupRef,
    ) -> Result<Option<PreparedRelease>, ImportError> {
        Ok(self.tables.load_prepared_release(release_ref).await?)
    }

    /// The release a Disc ID lookup returned, read as far as an identify run
    /// ranks it: from storage, or read from `answered`, where
    /// [`Self::release`] would fetch it. Only the documents its pages link
    /// are asked for; a complete read of it fetches its own document as well,
    /// which reading again a release stored complete does.
    pub(crate) async fn disc_id_release(
        &self,
        answered: &DiscIdRelease,
        class: CallClass,
    ) -> Result<PreparedRelease, ImportError> {
        let read = |depth, class| -> CatalogRead<'_> {
            match depth {
                ReadDepth::Identification => Box::pin(async move {
                    Ok(self.catalogs.session().await?.read_disc_id_release(answered, class).await?)
                }),
                ReadDepth::Complete => self.fetch(answered.release(), depth, class),
            }
        };
        self.prepare(
            answered.release(),
            ReadDepth::Identification,
            class,
            read,
            &CatalogApplySteps::unread(),
        )
        .await
    }

    /// Every partner release of this pick: other catalogs' releases of the
    /// primary's pressing, each fetch told to `steps`. Two releases from one
    /// catalog are refused rather than one chosen.
    pub async fn partners(
        &self,
        primary: &LookupRef,
        partners: &[LookupRef],
        class: CallClass,
        steps: &CatalogApplySteps,
    ) -> Result<Vec<PreparedRelease>, ImportError> {
        let mut claimed = vec![primary.catalog()];
        let mut prepared = Vec::with_capacity(partners.len());
        for partner in partners {
            if claimed.contains(&partner.catalog()) {
                return Err(ImportError::Internal {
                    detail: format!(
                        "a pick names two {} releases for one pressing",
                        partner.catalog().as_str()
                    ),
                });
            }
            claimed.push(partner.catalog());
            let read = |depth, class| self.fetch(partner, depth, class);
            prepared.push(self.prepare(partner, ReadDepth::Complete, class, read, steps).await?);
        }
        Ok(prepared)
    }

    /// Every release `link` claims, read whole: its primary, and its partners
    /// on other catalogs, from storage or fetched now.
    pub(crate) async fn claimed(
        &self,
        link: &bae_identify::PressingLink,
        class: CallClass,
    ) -> Result<(PreparedRelease, Vec<PreparedRelease>), ImportError> {
        let primary = self.release(&link.record, ReadDepth::Complete, class).await?;
        let partners = self
            .partners(&link.record, &link.partners, class, &CatalogApplySteps::unread())
            .await?;
        Ok((primary, partners))
    }

    /// `release` fetched from its catalog to `depth`.
    fn fetch<'a>(
        &'a self,
        release: &'a LookupRef,
        depth: ReadDepth,
        class: CallClass,
    ) -> CatalogRead<'a> {
        Box::pin(async move {
            Ok(self.catalogs.session().await?.fetch_payloads(release, depth, class).await?)
        })
    }

    /// [`Self::stored_or_fetched`] over `release_ref` as the library stores
    /// it now.
    async fn prepare<'a>(
        &self,
        release_ref: &LookupRef,
        depth: ReadDepth,
        class: CallClass,
        read: impl FnOnce(ReadDepth, CallClass) -> CatalogRead<'a>,
        steps: &CatalogApplySteps,
    ) -> Result<PreparedRelease, ImportError> {
        let stored = self.stored(release_ref).await?;
        self.stored_or_fetched(stored, release_ref, depth, class, read, steps).await
    }

    /// `stored`, the release `release_ref` names as the library stores it,
    /// unless reading it again could add what its stored read missed;
    /// otherwise what `read` extracts, told to `steps` while it reads, where
    /// that is fuller than `stored`. The release is read again to `depth`, or
    /// as deep as it was stored where that is deeper. `read` reads to the
    /// depth it is handed and asks the catalogs in the class it is handed:
    /// `class`, as part of a piece of work whose wait on MusicBrainz `steps`
    /// hear of.
    async fn stored_or_fetched<'a>(
        &self,
        stored: Option<PreparedRelease>,
        release_ref: &LookupRef,
        depth: ReadDepth,
        class: CallClass,
        read: impl FnOnce(ReadDepth, CallClass) -> CatalogRead<'a>,
        steps: &CatalogApplySteps,
    ) -> Result<PreparedRelease, ImportError> {
        let depth = stored.as_ref().map_or(depth, |stored| depth.max(stored.stored.depth()));
        if let Some(stored) = &stored {
            let session = self.catalogs.session().await?;
            if !stored.stored.fetch_could_add(depth, session.asked()) {
                return Ok(stored.clone());
            }
        }
        let step = CatalogApplyStep::ReadingRelease(release_ref.catalog().catalog());
        let (class, work) = class.in_work(|| self.catalogs.new_work());
        let payloads = self.during_read(steps, step, work, read(depth, class)).await?;
        let failures = payloads.read_failures()?;
        let read = self.tables.prepared_release(payloads.extract()?).await?;
        let kept = match stored {
            Some(stored) if !read.stored.shortfall().replaces(stored.stored.shortfall()) => stored,
            Some(_) | None => read,
        };
        // What this read failed to get is told whichever reading is kept.
        Ok(PreparedRelease { failures, ..kept })
    }
}

#[cfg(test)]
#[path = "release_reads_tests.rs"]
mod tests;
