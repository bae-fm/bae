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
use crate::tables::import_state::fragments::PickedLibraryStatus;
use crate::triage::CandidateLiveState;
use crate::TriageTab;
use crate::{ImportedRelease, MetadataPresentation};

use super::pane_read::{DraftAlbumArtists, DraftLibraryAlbum, PaneHeadRows, PaneSummaryRows};
#[cfg(any(test, feature = "test-utils"))]
use super::pane_read::{
    PaneAlbumArtistsParams, PaneAlbumArtistsRow, PaneFiledAlbumParams, PaneHeadParams, PaneHeadRow,
    PaneImagesParams, PaneLeftOutParams, PaneSummaryParams, PaneSummaryRow, PaneTracksParams,
    PaneUnplayedFilesParams,
};
use crate::candidate_detail::CandidateDraftSummary;
use crate::{ArtistField, DraftAlbum};

impl ImportCandidateHead {
    /// The head a read of the pane's head returned.
    pub fn of(row: PaneHeadRows) -> Result<Self, crate::ImportError> {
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
            .file_metadata_identity
            .clone()
            .ok_or_else(|| broken("has no fingerprint of its audio"))?;
        let entry =
            release_groupings::CandidateEntry::of(scan, grouping, standing, imported.clone())?
                .ok_or_else(unlisted)?;
        let actionable = entry.actionable();
        let stated = stated.ok_or_else(|| broken("states no folder check"))?;
        let listed = listed_columns.listed(&key)?;
        let importing = entry.runtime.importing();
        let imported = imported.map(|imported| {
            let (release_id, album_id) = imported.release.into_ids();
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
                            &failure.pane_failure_command,
                            &failure.pane_failure_category,
                            failure.pane_failure_detail,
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

/// The summary a read of the pane's summary returned at its one key; `None`
/// when the key names no release the list lists, or one this device imported.
pub fn summary_of(
    row: Option<PaneSummaryRows>,
) -> Result<Option<CandidateDraftSummary>, crate::ImportError> {
    let Some(row) = row else {
        return Ok(None);
    };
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
    let metadata_provenance = row
        .provenance
        .map(|stored| {
            import_state::StoredProvenance::new(
                stored.provenance_kind,
                stored.provenance_source,
                stored.provenance_release_id,
            )
            .provenance()
        })
        .transpose()?;
    let track_length_ms =
        u64::try_from(row.track_length_ms.ok_or_else(|| missing("the tracks' length"))?).map_err(
            |error| DbError::unreadable(format!("the tracks' length of {key}"), error.to_string()),
        )?;
    let release_link = row.link.map(|stored| stored.into_stored().0.link()).transpose()?;
    Ok(Some(CandidateDraftSummary {
        picked_library_status: match row.status {
            Some(PickedLibraryStatus {
                picked_status_release_id: Some(release_id),
                picked_status_albums,
                ..
            }) => {
                let albums = picked_status_albums
                    .ok_or_else(|| missing("the library albums of the picked release"))?;
                Some(bae_records::records::fragments::library_status_of_columns(
                    release_id, &albums,
                )?)
            }
            _ => None,
        },
        pressing_offers: metadata_draft.pressing.offers(),
        // A draft read from the files' own tags states no edition or copy.
        release_lines: (!matches!(
            metadata_provenance,
            Some(crate::MetadataProvenance::FileMetadata)
        ))
        .then(|| metadata_draft.pressing.release_lines(track_length_ms)),
        metadata_draft,
        metadata_draft_is_blank: flags.draft_blank,
        metadata_provenance,
        release_link,
        cover: row.cover.map(|cover| folder_scans::cover_choice_of(cover, &key)).transpose()?,
        records: row
            .linked_records
            .as_deref()
            .map(import_state::claimed_records_of_json)
            .transpose()?,
        has_cover_files: row.has_cover_files,
        source_audio: folder_scans::fragments::source_audio_of(row.source_audio.as_deref())?,
        track_count: count(row.track_count, "the track count")?,
        untitled_track_count: count(row.untitled_track_count, "the untitled track count")?,
    }))
}

/// The draft's album artists as a read at one key returned them; `None` when
/// it returned no row.
pub fn album_artists_of(
    row: Option<DraftAlbumArtists>,
) -> Result<Option<ArtistField>, crate::ImportError> {
    Ok(row.map(|row| artist_field_of_json(&row.artist.field)).transpose()?)
}

/// The album an import of the draft files under, as a read at one key returned
/// it; `None` when it returned no row.
pub fn filed_album_of(
    row: Option<DraftLibraryAlbum>,
) -> Result<Option<DraftAlbum>, crate::ImportError> {
    Ok(row
        .map(|row| {
            let key = row.album.candidate_album_key.to_string();
            crate::tables::draft_rows::DraftAlbumRow::of(row.album)?.album(&key)
        })
        .transpose()?)
}

#[cfg(any(test, feature = "test-utils"))]
macro_rules! key_params {
    ($($params:ty),+) => {$(
        impl From<&Option<crate::CandidateKey>> for $params {
            fn from(key: &Option<crate::CandidateKey>) -> Self {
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
fn head_of(rows: Vec<PaneHeadRow>) -> Result<Option<ImportCandidateHead>, crate::ImportError> {
    rows.into_iter().next().map(|row| ImportCandidateHead::of(row.head)).transpose()
}

#[cfg(any(test, feature = "test-utils"))]
fn summary_of_rows(
    rows: Vec<PaneSummaryRow>,
) -> Result<Option<CandidateDraftSummary>, crate::ImportError> {
    summary_of(bae_store::at_most_one::<PaneSummaryParams, _>(rows)?.map(|row| row.summary))
}

#[cfg(any(test, feature = "test-utils"))]
fn album_artists_of_rows(
    rows: Vec<PaneAlbumArtistsRow>,
) -> Result<Option<ArtistField>, crate::ImportError> {
    album_artists_of(
        bae_store::at_most_one::<PaneAlbumArtistsParams, _>(rows)?.map(|row| row.artist),
    )
}

#[cfg(any(test, feature = "test-utils"))]
impl ImportTables {
    /// The head of the pane's candidate, followed by a test that waits for a
    /// write to reach it.
    pub(crate) fn follow_pane_head(
        &self,
        initial: Option<crate::CandidateKey>,
    ) -> CandidatePartFollow<Option<ImportCandidateHead>> {
        follow_candidate::<PaneHeadParams, _>(&self.store, initial, head_of)
    }

    /// The summary of the draft of the pane's candidate, followed by a test
    /// that waits for a write to reach it.
    pub(crate) fn follow_pane_summary(
        &self,
        initial: Option<crate::CandidateKey>,
    ) -> CandidatePartFollow<Option<CandidateDraftSummary>> {
        follow_candidate::<PaneSummaryParams, _>(&self.store, initial, summary_of_rows)
    }

    /// The album artists of the draft of the pane's candidate, followed by a
    /// test that waits for a write to reach them.
    pub(crate) fn follow_pane_album_artists(
        &self,
        initial: Option<crate::CandidateKey>,
    ) -> CandidatePartFollow<Option<ArtistField>> {
        follow_candidate::<PaneAlbumArtistsParams, _>(&self.store, initial, album_artists_of_rows)
    }

    /// The pane's reads of one candidate, once: its head and the parts of its
    /// draft.
    pub(crate) async fn load_pane_reads(
        &self,
        key: &crate::CandidateKey,
    ) -> Result<
        (Option<ImportCandidateHead>, Option<crate::candidate_detail::CandidateDraftPane>),
        crate::ImportError,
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
        let draft = match summary_of_rows(summary)? {
            None => None,
            Some(summary) => {
                let album = bae_store::at_most_one::<PaneFiledAlbumParams, _>(album)?;
                Some(crate::candidate_detail::CandidateDraftPane {
                    album: filed_album_of(album.map(|row| row.album))?.ok_or_else(|| {
                        DbError::unreadable(format!("the album of {key}"), None::<String>)
                    })?,
                    album_people: album_artists_of_rows(artists)?,
                    mapping: super::mapping_rows::mapping_table_of(
                        &summary,
                        tracks.into_iter().map(|row| row.track).collect(),
                        files.into_iter().map(|row| row.free).collect(),
                        images.into_iter().map(|row| row.image).collect(),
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
    /// verdict's resumed state and the file evidence of the listed candidate
    /// and the lookup choices, which tests check.
    pub(crate) async fn load_import_candidate(
        &self,
        key: &crate::CandidateKey,
    ) -> Result<Option<crate::ImportCandidateDetail>, crate::ImportError> {
        let (head, draft) = self.load_pane_reads(key).await?;
        let Some(head) = head else { return Ok(None) };
        let (resumed_identify_state, file_evidence) = self.load_resumed_candidate(key).await?;
        let lookup_choices = self.load_candidate_lookup_choices(key).await?;
        Ok(Some(crate::ImportCandidateDetail {
            head,
            draft,
            resumed_identify_state,
            file_evidence,
            lookup_choices,
        }))
    }
}

/// A live read of one part of a candidate's pane, set to the candidate the
/// request names.
#[cfg(any(test, feature = "test-utils"))]
pub(crate) type CandidatePartFollow<Part> =
    coven::ReconfigurableLiveQuery<Option<crate::CandidateKey>, Part, crate::ImportError>;

/// A live read of the part of the candidate at a key that the statement `Q`
/// asks, and `part` makes of its rows.
#[cfg(any(test, feature = "test-utils"))]
fn follow_candidate<Q, Part>(
    store: &bae_store::Store,
    initial: Option<crate::CandidateKey>,
    part: fn(Q::Rows) -> Result<Part, crate::ImportError>,
) -> CandidatePartFollow<Part>
where
    Q: coven::LiveReads + for<'k> From<&'k Option<crate::CandidateKey>>,
    Part: Clone + PartialEq + Send + 'static,
{
    store
        .subscribe_reconfigurable(initial, |key| Ok(Q::from(key)))
        .process(move |_, rows| part(rows))
}

#[cfg(test)]
#[path = "pane_tests.rs"]
mod tests;
