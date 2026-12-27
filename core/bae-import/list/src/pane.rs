//! One candidate as the pane reads it: the types made from the rows of its
//! head, which says where the candidate stands (its folder, the releases it is
//! linked to, what is running for it, and where the list places it, which the
//! pane reads from the list's placement as the list's rows do), and of the
//! parts of its draft. The apps' interface reads each part live and makes its
//! types here; this crate's tests read them here too.

use super::listed::ListedColumns;
use super::*;
use crate::candidate_detail::{
    CandidateImportStatus, CandidatePanePlacement, CandidateStage, ImportCandidateHead,
};
use bae_import_base::triage::CandidateLiveState;
use bae_import_base::ImportedRelease;
use bae_import_base::MetadataPresentation;
use bae_import_base::TriageTab;

use super::pane_read::{
    DraftAlbumArtists, DraftLibraryAlbum, PaneHeadRows, PaneSummaryParams, PaneSummaryRow,
};
#[cfg(any(test, feature = "test-utils"))]
use super::pane_read::{
    PaneAlbumArtistsParams, PaneAlbumArtistsRow, PaneFiledAlbumParams, PaneHeadParams, PaneHeadRow,
    PaneImagesParams, PaneLeftOutParams, PaneTracksParams, PaneUnplayedFilesParams,
};
use crate::candidate_detail::CandidateDraftSummary;
use bae_catalogs::catalog::Catalog;
use bae_import_base::cover_art::CoverChoice;
use bae_import_base::ArtistField;
use bae_import_base::DraftAlbum;

impl ImportCandidateHead {
    /// The head a read of the pane's head returned.
    pub fn of(row: PaneHeadRows) -> Result<Self, bae_import_base::ImportError> {
        let PaneHeadRows {
            listed,
            scan,
            grouping,
            standing,
            imported,
            head_not_cd_rate,
            stated,
            failure,
            pane_failure,
        } = row;
        let key = listed.listed_key.clone();
        let unlisted =
            || DbError::unreadable(format!("the scan_candidate rows of listed {key}"), 0);
        let broken = |what: &str| DbError::unreadable(format!("the pane's head of {key}"), what);
        let part_count = u64::try_from(listed.part_count).map_err(|error| {
            DbError::unreadable("the part count of a listed candidate", error.to_string())
        })?;
        let listed_columns = ListedColumns::of(&listed)?;
        let scan = scan.ok_or_else(unlisted)?;
        let file_metadata_identity = scan
            .file_metadata_identity()
            .map(str::to_string)
            .ok_or_else(|| broken("has no fingerprint of its audio"))?;
        let entry =
            release_groupings::CandidateEntry::of(scan, grouping, standing, imported.clone())?
                .ok_or_else(unlisted)?;
        let actionable = entry.actionable();
        let stated = stated.ok_or_else(|| broken("states no folder check"))?;
        let listed = listed_columns.listed(&key)?;
        let importing = entry.runtime.importing();
        let imported = imported.map(|imported| {
            let (release_id, album_id) = imported.into_ids();
            ImportedRelease { release_id, album_id }
        });
        let failure = failure.map(|failure| failure.decoded()).transpose()?;
        let import_status = CandidateImportStatus::standing(
            entry.runtime.import,
            imported.as_ref(),
            entry.block.as_ref(),
            failure.as_ref().map(|failure| &failure.reason),
        );
        let placement = match listed.basis.placement.tab() {
            TriageTab::Pending => CandidatePanePlacement::Pending {
                folder_check: import_state::folder_check_of(
                    stated.placed_check.as_deref(),
                    stated.stated_medium_conflict,
                )?,
            },
            TriageTab::Skipped => CandidatePanePlacement::Skipped,
            TriageTab::Done => CandidatePanePlacement::Done,
        };
        let stage = match imported {
            Some(release) => CandidateStage::Imported { release },
            None => CandidateStage::Drafting {
                // The attempt running now is what the pane shows; an earlier
                // failure is behind it.
                failure: CandidateImportStatus::shown_failure(importing, failure),
                pane_failure: pane_failure
                    .map(|failure| {
                        import_state::pane_failure_of(
                            failure.command(),
                            failure.category(),
                            failure.detail().to_string(),
                        )
                    })
                    .transpose()?,
                opens_on: if stated.finds_online {
                    MetadataPresentation::FindOnline
                } else {
                    MetadataPresentation::Draft
                },
            },
        };
        Ok(Self {
            candidate: entry.candidate,
            file_metadata_identity,
            part_count,
            actionable,
            skipped: entry.skipped,
            placement,
            live: CandidateLiveState { facts: entry.runtime, row: listed.row },
            import_status,
            not_cd_rate: head_not_cd_rate,
            stage,
        })
    }
}

/// The summary the pane's summary read returned at its one key; `None` when
/// the key names no release the list lists, or one this device imported.
pub fn summary_of(
    rows: Vec<PaneSummaryRow>,
) -> Result<Option<CandidateDraftSummary>, bae_import_base::ImportError> {
    let Some(row) = bae_store::at_most_one::<PaneSummaryParams, _>(rows)? else {
        return Ok(None);
    };
    let row = row.summary;
    let key = row.summary_key;
    let missing = |what: &str| DbError::unreadable(format!("{what} of {key}"), None::<String>);
    let draft = row
        .draft
        .ok_or_else(|| missing("import_candidate_edit of a candidate not imported here"))?;
    let flags = row.flags.ok_or_else(|| missing("import_candidate_edit of a stored draft"))?;
    let count = |count: Option<i64>, what: &str| {
        u32::try_from(count.ok_or_else(|| missing(what))?)
            .map_err(|error| DbError::unreadable(format!("{what} of {key}"), error.to_string()))
    };
    let metadata_draft = import_state::draft_of(&draft)?.release_edit();
    let metadata_provenance = row.provenance.map(|stored| stored.provenance()).transpose()?;
    let track_length_ms =
        u64::try_from(row.track_length_ms.ok_or_else(|| missing("the tracks' length"))?).map_err(
            |error| DbError::unreadable(format!("the tracks' length of {key}"), error.to_string()),
        )?;
    let (release_link, claimed_records) = match row.link {
        Some(listed) => {
            let (link, claimed) = listed.into_stored();
            (Some(link.link()?), Some(claimed))
        }
        None => (None, None),
    };
    let cover = row.cover.map(|cover| folder_scans::cover_choice_of(cover, &key)).transpose()?;
    let discogs_page = discogs_notice_page(
        bae_store::url_column::decode(
            "source_release.discogs_page",
            row.drafted_discogs_page.as_deref(),
        )?,
        cover.as_ref(),
        claimed_records.as_deref(),
    )?;
    Ok(Some(CandidateDraftSummary {
        discogs_page,
        picked_library_status: row
            .status
            .map(|status| status.library_status())
            .transpose()?
            .flatten(),
        pressing_offers: metadata_draft.pressing.offers(),
        // A draft read from the files' own tags states no edition or copy.
        release_lines: (!matches!(
            metadata_provenance,
            Some(bae_import_base::MetadataProvenance::FileMetadata)
        ))
        .then(|| metadata_draft.pressing.release_lines(track_length_ms)),
        album_line: bae_import_base::AlbumLine::of(
            metadata_draft.album_title.clone(),
            bae_import_base::credited_line(&metadata_draft.album_person_assignments),
        ),
        metadata_draft,
        metadata_draft_is_blank: flags.draft_blank(),
        metadata_provenance,
        // The picker offers a linked release's catalog art beside the scan's pictures.
        has_cover_options: release_link.is_some() || row.has_scanned_pictures,
        release_link,
        cover,
        records: row
            .linked_records
            .as_deref()
            .map(import_state::claimed_records_of_json)
            .transpose()?,
        source_audio: folder_scans::fragments::source_audio_of(row.source_audio.as_deref())?,
        track_count: count(row.track_count, "the track count")?,
        untitled_track_count: count(row.untitled_track_count, "the untitled track count")?,
    }))
}

/// The page on Discogs that a draft's data notice opens, or `None` when the
/// draft shows no notice: the page of the values read from the release the
/// draft's provenance names, else, for a cover from Discogs, the page of the
/// Discogs record the draft's link claims (`claimed_records`, the JSON array
/// [`import_state::claimed_records_of_json`] reads).
fn discogs_notice_page(
    values_page: Option<url::Url>,
    cover: Option<&CoverChoice>,
    claimed_records: Option<&str>,
) -> Result<Option<url::Url>, DbError> {
    if values_page.is_some() {
        return Ok(values_page);
    }
    if !matches!(cover, Some(CoverChoice::Remote { source: Catalog::Discogs, .. })) {
        return Ok(None);
    }
    let Some(claimed) = claimed_records else {
        return Ok(None);
    };
    Ok(import_state::claimed_records_of_json(claimed)?
        .into_iter()
        .find(|record| record.catalog() == Catalog::Discogs)
        .map(|record| record.page()))
}

/// The draft's album artists as a read at one key returned them; `None` when
/// it returned no row.
pub fn album_artists_of(
    row: Option<DraftAlbumArtists>,
) -> Result<Option<ArtistField>, bae_import_base::ImportError> {
    Ok(row.map(|row| artist_field_of_json(&row.artist.field)).transpose()?)
}

/// The album an import of the draft files under, as a read at one key returned
/// it; `None` when it returned no row.
pub fn filed_album_of(
    row: Option<DraftLibraryAlbum>,
) -> Result<Option<DraftAlbum>, bae_import_base::ImportError> {
    Ok(row
        .map(|row| {
            let key = row.album.candidate_album_key().to_string();
            bae_import_tables::draft_rows::DraftAlbumRow::of(row.album)?.album(&key)
        })
        .transpose()?)
}

#[cfg(any(test, feature = "test-utils"))]
macro_rules! key_params {
    ($($params:ty),+) => {$(
        impl From<&Option<bae_import_base::CandidateKey>> for $params {
            fn from(key: &Option<bae_import_base::CandidateKey>) -> Self {
                Self { key: key.clone() }
            }
        }
    )+};
}

#[cfg(any(test, feature = "test-utils"))]
key_params!(
    PaneHeadParams,
    PaneSummaryParams,
    PaneAlbumArtistsParams,
    PaneTracksParams,
    PaneUnplayedFilesParams,
    PaneImagesParams,
    PaneFiledAlbumParams,
    PaneLeftOutParams
);

/// The head the pane's head read returned at its one key; `None` when the key
/// names no release the list lists.
#[cfg(any(test, feature = "test-utils"))]
pub fn head_of(
    rows: Vec<PaneHeadRow>,
) -> Result<Option<ImportCandidateHead>, bae_import_base::ImportError> {
    rows.into_iter().next().map(|row| ImportCandidateHead::of(row.head)).transpose()
}

#[cfg(any(test, feature = "test-utils"))]
pub fn album_artists_of_rows(
    rows: Vec<PaneAlbumArtistsRow>,
) -> Result<Option<ArtistField>, bae_import_base::ImportError> {
    album_artists_of(
        bae_store::at_most_one::<PaneAlbumArtistsParams, _>(rows)?.map(|row| row.artist),
    )
}

#[cfg(any(test, feature = "test-utils"))]
impl ImportList {
    /// The head of the pane's candidate, followed by a test that waits for a
    /// write to reach it.
    pub fn follow_pane_head(
        &self,
        initial: Option<bae_import_base::CandidateKey>,
    ) -> CandidatePartFollow<Option<ImportCandidateHead>> {
        follow_candidate::<PaneHeadParams, _>(&self.store, initial, head_of)
    }

    /// The summary of the draft of the pane's candidate, followed by a test
    /// that waits for a write to reach it.
    pub fn follow_pane_summary(
        &self,
        initial: Option<bae_import_base::CandidateKey>,
    ) -> CandidatePartFollow<Option<CandidateDraftSummary>> {
        follow_candidate::<PaneSummaryParams, _>(&self.store, initial, summary_of)
    }

    /// The album artists of the draft of the pane's candidate, followed by a
    /// test that waits for a write to reach them.
    pub fn follow_pane_album_artists(
        &self,
        initial: Option<bae_import_base::CandidateKey>,
    ) -> CandidatePartFollow<Option<ArtistField>> {
        follow_candidate::<PaneAlbumArtistsParams, _>(&self.store, initial, album_artists_of_rows)
    }

    /// The pane's reads of one candidate, once: its head and the parts of its
    /// draft.
    pub async fn load_pane_reads(
        &self,
        key: &bae_import_base::CandidateKey,
    ) -> Result<
        (Option<ImportCandidateHead>, Option<crate::candidate_detail::CandidateDraftPane>),
        bae_import_base::ImportError,
    > {
        let request = Some(key.clone());
        let (head, summary, artists, tracks, files, images, album, left_out) = self
            .store
            .read(move |sql| {
                Ok((
                    bae_store::statement_rows(&sql, &PaneHeadParams::from(&request))?,
                    bae_store::statement_rows(&sql, &PaneSummaryParams::from(&request))?,
                    bae_store::statement_rows(&sql, &PaneAlbumArtistsParams::from(&request))?,
                    bae_store::statement_rows(&sql, &PaneTracksParams::from(&request))?,
                    bae_store::statement_rows(&sql, &PaneUnplayedFilesParams::from(&request))?,
                    bae_store::statement_rows(&sql, &PaneImagesParams::from(&request))?,
                    bae_store::statement_rows(&sql, &PaneFiledAlbumParams::from(&request))?,
                    bae_store::statement_rows(&sql, &PaneLeftOutParams::from(&request))?,
                ))
            })
            .await?;
        let draft = match summary_of(summary)? {
            None => None,
            Some(summary) => {
                let album = bae_store::at_most_one::<PaneFiledAlbumParams, _>(album)?;
                Some(crate::candidate_detail::CandidateDraftPane {
                    album: filed_album_of(album.map(|row| row.album))?.ok_or_else(|| {
                        DbError::unreadable(format!("the album of {key}"), None::<String>)
                    })?,
                    album_people: album_artists_of_rows(artists)?,
                    mapping: super::mapping_rows::mapping_table_of(
                        &summary, tracks, files, images,
                    )?,
                    left_out_audio: super::mapping_rows::left_out_of(
                        left_out.into_iter().map(|row| row.unread).collect(),
                    )?,
                    summary,
                })
            }
        };
        Ok((head_of(head)?, draft))
    }

    /// One candidate as the pane reads it, once: its head and draft, with the
    /// verdict's resumed state and the file evidence of the listed candidate.
    pub async fn load_import_candidate(
        &self,
        key: &bae_import_base::CandidateKey,
    ) -> Result<Option<crate::ImportCandidateDetail>, bae_import_base::ImportError> {
        let (head, draft) = self.load_pane_reads(key).await?;
        let Some(head) = head else { return Ok(None) };
        let (resumed_identify_state, file_evidence) = self.load_resumed_candidate(key).await?;
        Ok(Some(crate::ImportCandidateDetail {
            head,
            draft,
            resumed_identify_state,
            file_evidence,
        }))
    }
}

/// A live read of one part of a candidate's pane, set to the candidate the
/// request names.
#[cfg(any(test, feature = "test-utils"))]
pub type CandidatePartFollow<Part> = coven::ReconfigurableLiveQuery<
    Option<bae_import_base::CandidateKey>,
    Part,
    bae_import_base::ImportError,
>;

/// A live read of the part of the candidate at a key that the statement `Q`
/// asks, and `part` makes of its rows.
#[cfg(any(test, feature = "test-utils"))]
pub fn follow_candidate<Q, Part>(
    store: &bae_store::Store,
    initial: Option<bae_import_base::CandidateKey>,
    part: fn(Q::Rows) -> Result<Part, bae_import_base::ImportError>,
) -> CandidatePartFollow<Part>
where
    Q: coven::LiveReads + for<'k> From<&'k Option<bae_import_base::CandidateKey>>,
    Part: Clone + PartialEq + Send + 'static,
{
    store
        .subscribe_reconfigurable(initial, |key| Ok(Q::from(key)))
        .process(move |_, rows| part(rows))
}

#[cfg(test)]
#[path = "pane_tests.rs"]
pub mod tests;
