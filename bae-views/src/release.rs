//! A release's whole detail, which automation reports: the release with its
//! files, gallery, records and storage.

use super::*;
use crate::album_detail::{ReleaseDetail, ReleaseResolveCtx};
use bae_store::statement_optional;

impl LibraryViews {
    /// A release's whole detail: a `ReleaseSummary` plus its files, gallery
    /// and records, with the name its place in its album gives it. `None`
    /// when the release doesn't exist.
    pub async fn find_release_detail(
        &self,
        release_id: &str,
    ) -> Result<Option<ReleaseDetail>, DbError> {
        let id = release_id.to_string();
        let read = self
            .store
            .read(move |sql| find_release_detail_rows_on(&sql, &id))
            .process(|rows| rows.map(ReleaseDetailRows::process).transpose())
            .await?;
        Ok(read.map(|read| resolve_release_detail(release_id, read)))
    }

    /// The release's rows as its detail reads them, unresolved; `None` when
    /// the release doesn't exist.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_db_release_detail(
        &self,
        release_id: &str,
    ) -> Result<Option<DbReleaseDetail>, DbError> {
        let release_id = release_id.to_string();
        self.store
            .read(move |sql| find_release_detail_rows_on(&sql, &release_id))
            .process(|rows| rows.map(|rows| Ok(rows.process()?.detail)).transpose())
            .await
    }
}

/// The release's detail as its view shows it.
pub(crate) fn resolve_release_detail(release_id: &str, read: ReleaseDetailRead) -> ReleaseDetail {
    let ReleaseDetailRead { detail, download, actions } = read;
    let ctx = ReleaseResolveCtx {
        cover: bae_records::cover_ref(
            release_id,
            detail.cover.as_ref().map(|cover| cover.version.clone()),
        ),
    };
    ReleaseDetail::from_raw(detail, download, actions, &ctx)
}

// A release's whole detail: records' detail of it beside its entry in the
// download queue and the storage actions it offers. Its tracks are a read of
// their own.
coven::fragment!(
    ViewedRelease,
    r#"
    SELECT release.*, download.*, actions.*
    FROM @bae_records::records::release_detail::ReleaseDetail AS release
    LEFT JOIN @bae_transfers::download_entry::QueuedDownloadEntry AS download
           ON download.release_id = release.detail_release_id
    JOIN @bae_transfers::storage_actions::ReleaseStorageActions AS actions
      ON actions.actions_release_id = release.detail_release_id
"#
);

// [`ViewedRelease`] of the release `release`; no row for a release the
// library does not hold.
coven::read!(
    ViewedReleaseDetail(release: String),
    r#"
    SELECT viewed.*
    FROM @crate::release::ViewedRelease AS viewed
    WHERE viewed.detail_release_id = :release
"#
);

// The credit rows of the release `release`'s Details, from records' sections.
#[cfg(test)]
coven::read!(
    CreditRowsOf(release: String) { credit_rows: String },
    r#"
    SELECT sections.credit_rows
    FROM @bae_records::records::work_fragments::ReleaseSections(
        release: :release,
        pages: (SELECT page.person_id, page.page, page.picture
                FROM @crate::person_pages::PersonPages AS page)) AS sections
    WHERE sections.sections_release_id = :release
"#
);

/// The release's detail rows; `None` when the release doesn't exist.
pub(crate) fn find_release_detail_rows_on(
    sql: &ReadContext<'_>,
    release_id: &str,
) -> Result<Option<ReleaseDetailRows>, DbError> {
    let statement = ViewedReleaseDetailParams { release: release_id.to_owned() };
    Ok(statement_optional(sql, &statement)?.map(|row| ReleaseDetailRows(row.viewed)))
}

/// One release's [`ViewedRelease`] row.
#[derive(Clone)]
pub(crate) struct ReleaseDetailRows(pub(crate) ViewedRelease);

impl ReleaseDetailRows {
    /// The rows read into the release's values.
    pub(crate) fn process(self) -> Result<ReleaseDetailRead, DbError> {
        let ViewedRelease { release, download, actions } = self.0;
        Ok(ReleaseDetailRead {
            detail: release.decoded()?,
            download: download.as_ref().map(|queued| queued.entry()).transpose()?,
            actions: actions.actions(),
        })
    }
}

#[cfg(test)]
#[path = "release_tests.rs"]
mod tests;
