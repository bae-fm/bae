//! One candidate as the pane reads it, in the reads the pane runs: its head,
//! where the candidate stands (its folder, the releases it is linked to, what
//! is running for it, and where the list places it, which the pane reads from
//! the list's placement as the list's rows do), and the parts of its draft, one
//! live query for each thing the pane shows of it. And a folder that failed
//! validation, read whole for the pane that looks into it.

use super::listed::ListedColumns;
use super::*;
use crate::candidate_detail::{
    CandidateImportStatus, CandidatePanePlacement, CandidateStage, ImportCandidateHead,
};
use crate::tables::import_state::fragments::PickedLibraryStatus;
use crate::triage::CandidateLiveState;
use crate::TriageTab;
use crate::{ImportedRelease, MetadataPresentation};

use super::pane_read::{
    PaneAlbumArtistsParams, PaneAlbumArtistsRow, PaneFiledAlbumParams, PaneFiledAlbumRow,
    PaneHeadParams, PaneHeadRow, PaneHeadRows, PaneImagesParams, PaneLeftOutParams,
    PaneSummaryParams, PaneSummaryRow, PaneTracksParams, PaneUnplayedFilesParams,
};
use crate::candidate_detail::CandidateDraftSummary;
use crate::mapping::{MappingFileRow, MappingImage};
use crate::{ArtistField, DraftAlbum, LeftOutAudio, TrackTableSide};

impl ImportCandidateHead {
    /// The head a read of the pane's head returned.
    fn of(row: PaneHeadRows) -> Result<Self, crate::ImportError> {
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
        let failure = failure
            .map(|failure| import_state::failure_of(failure.failure_error, &failure.failed_at))
            .transpose()?;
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
            live: CandidateLiveState::of(listed.actions, entry.runtime, listed.standing),
            import_status,
            not_cd_rate: head_not_cd_rate,
            stage,
        })
    }
}

/// The summary the pane's summary read answered at its one key; `None` when
/// the key names no release the list lists, or one this device imported.
pub(super) fn summary_of(
    rows: Vec<PaneSummaryRow>,
) -> Result<Option<CandidateDraftSummary>, crate::ImportError> {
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
        release_link: row.link.map(|stored| stored.into_stored().0.link()).transpose()?,
        cover: row.cover.map(|cover| folder_scans::cover_choice_of(cover, &key)).transpose()?,
        records: row
            .linked_records
            .as_deref()
            .map(import_state::claimed_records_of_json)
            .transpose()?,
        has_cover_files: row.has_cover_files,
        source_audio: source_audio_of(row.source_audio)?,
        track_count: count(row.track_count, "the track count")?,
        untitled_track_count: count(row.untitled_track_count, "the untitled track count")?,
    }))
}

/// The summary of a folder's audio that `FolderAudio` computed.
fn source_audio_of(
    json: Option<String>,
) -> Result<Option<bae_records::source_audio::SourceAudioSummary>, DbError> {
    let Some(json) = json else {
        return Ok(None);
    };
    bae_records::source_audio::SourceAudioSummary::deserialize_stored(
        &mut serde_json::Deserializer::from_str(&json),
    )
    .map_err(|error| DbError::unreadable_json("the audio summary of a listed folder", &json, error))
}

fn album_artists_of(
    rows: Vec<PaneAlbumArtistsRow>,
) -> Result<Option<ArtistField>, crate::ImportError> {
    Ok(bae_store::at_most_one::<PaneAlbumArtistsParams, _>(rows)?
        .map(|row| artist_field_of_json(&row.artist.field))
        .transpose()?)
}

fn filed_album_of(rows: Vec<PaneFiledAlbumRow>) -> Result<Option<DraftAlbum>, crate::ImportError> {
    Ok(bae_store::at_most_one::<PaneFiledAlbumParams, _>(rows)?
        .map(|row| {
            let key = row.album.candidate_album_key.to_string();
            crate::tables::draft_rows::DraftAlbumRow::of(row.album)?.album(&key)
        })
        .transpose()?)
}

macro_rules! key_params {
    ($($params:ty),+) => {$(
        impl From<&Option<crate::CandidateKey>> for $params {
            fn from(key: &Option<crate::CandidateKey>) -> Self {
                Self { key: key.clone() }
            }
        }
    )+};
}

key_params!(
    folder_scans::InvalidScanParams,
    folder_scans::SkippedImagesParams,
    folder_scans::SkippedOtherFilesParams,
    PaneHeadParams,
    PaneSummaryParams,
    PaneAlbumArtistsParams,
    PaneTracksParams,
    PaneUnplayedFilesParams,
    PaneImagesParams,
    PaneFiledAlbumParams,
    PaneLeftOutParams
);

/// The head the pane's head read answered at its one key; `None` when the key
/// names no release the list lists.
fn head_of(rows: Vec<PaneHeadRow>) -> Result<Option<ImportCandidateHead>, crate::ImportError> {
    rows.into_iter().next().map(|row| ImportCandidateHead::of(row.head)).transpose()
}

impl ImportTables {
    /// The head of the candidate the request names, as the pane reads it,
    /// live; `None` for no key or a key naming no release the list lists,
    /// which clears a selection.
    pub(crate) fn subscribe_import_candidate_head(
        &self,
        initial: Option<crate::CandidateKey>,
    ) -> coven::ReconfigurableLiveQuery<
        Option<crate::CandidateKey>,
        Option<ImportCandidateHead>,
        crate::ImportError,
    > {
        self.store
            .subscribe_reconfigurable(initial, |key| Ok(PaneHeadParams::from(key)))
            .process(|_, rows| head_of(rows))
    }

    /// The summary of the draft of the candidate the request names, as the
    /// pane reads it, live; `None` for no key, a key naming no release the
    /// list lists, or a release this device imported.
    pub(crate) fn subscribe_import_candidate_summary(
        &self,
        initial: Option<crate::CandidateKey>,
    ) -> CandidatePartRead<Option<CandidateDraftSummary>> {
        follow_candidate::<PaneSummaryParams, _>(&self.store, initial, summary_of)
    }

    /// The album artists of the draft of the candidate the request names,
    /// each with how it stands to the library, live; `None` when the draft
    /// names none or the candidate holds no draft.
    pub(crate) fn subscribe_import_candidate_album_artists(
        &self,
        initial: Option<crate::CandidateKey>,
    ) -> CandidatePartRead<Option<ArtistField>> {
        follow_candidate::<PaneAlbumArtistsParams, _>(&self.store, initial, album_artists_of)
    }

    /// The tracks of the draft of the candidate the request names on the
    /// track table's sides and runs, each marked by whether the preview player
    /// plays it, live; `None` when the draft has no track or the candidate
    /// holds no draft.
    pub(crate) fn subscribe_import_candidate_tracks(
        &self,
        initial: Option<crate::CandidateKey>,
    ) -> CandidatePartRead<Option<Vec<TrackTableSide>>> {
        follow_candidate::<PaneTracksParams, _>(&self.store, initial, |rows| {
            super::mapping_rows::track_sides_of(rows)
        })
    }

    /// The files of the candidate's folder that no track of its draft plays
    /// from, live; `None` when there are none or the candidate holds no draft.
    pub(crate) fn subscribe_import_candidate_files(
        &self,
        initial: Option<crate::CandidateKey>,
    ) -> CandidatePartRead<Option<Vec<MappingFileRow>>> {
        follow_candidate::<PaneUnplayedFilesParams, _>(&self.store, initial, |rows| {
            super::mapping_rows::files_of(rows)
        })
    }

    /// The images of the candidate's folder, live, for a draft and for a
    /// release this device imported; `None` when it has none.
    pub(crate) fn subscribe_import_candidate_images(
        &self,
        initial: Option<crate::CandidateKey>,
    ) -> CandidatePartRead<Option<Vec<MappingImage>>> {
        follow_candidate::<PaneImagesParams, _>(&self.store, initial, |rows| {
            super::mapping_rows::images_of(rows)
        })
    }

    /// The album an import of the candidate's draft files under, live; `None`
    /// for a candidate that holds no draft.
    pub(crate) fn subscribe_import_candidate_filed_album(
        &self,
        initial: Option<crate::CandidateKey>,
    ) -> CandidatePartRead<Option<DraftAlbum>> {
        follow_candidate::<PaneFiledAlbumParams, _>(&self.store, initial, filed_album_of)
    }

    /// The audio an import of the candidate's draft leaves out, live; `None`
    /// where it takes all the folder's audio or the candidate holds no draft.
    pub(crate) fn subscribe_import_candidate_left_out(
        &self,
        initial: Option<crate::CandidateKey>,
    ) -> CandidatePartRead<Option<LeftOutAudio>> {
        follow_candidate::<PaneLeftOutParams, _>(&self.store, initial, |rows| {
            super::mapping_rows::left_out_of(rows)
        })
    }

    /// The head of the folder that failed validation at the key the read is
    /// set to, live: the folder's row, which the pane of a broken folder
    /// opens on. `None` for no key, or a key naming no folder the scan stored
    /// as invalid, which clears a selection.
    pub(crate) fn subscribe_invalid_candidate_head(
        &self,
        initial: Option<crate::CandidateKey>,
    ) -> CandidatePartRead<Option<crate::triage::InvalidRow>> {
        follow_candidate::<folder_scans::InvalidScanParams, _>(&self.store, initial, |rows| {
            Ok(folder_scans::invalid_head_of(rows)?)
        })
    }

    /// The image files of the folder that failed validation at the key the
    /// read is set to, live; `None` where it has none, or the key names no
    /// such folder.
    pub(crate) fn subscribe_invalid_candidate_images(
        &self,
        initial: Option<crate::CandidateKey>,
    ) -> CandidatePartRead<Option<Vec<MappingImage>>> {
        follow_candidate::<folder_scans::SkippedImagesParams, _>(&self.store, initial, |rows| {
            Ok(folder_scans::skipped_images_of(rows)?)
        })
    }

    /// Every other file of the folder that failed validation at the key the
    /// read is set to, live, each with the preview player's mark; `None`
    /// where it has none, or the key names no such folder.
    pub(crate) fn subscribe_invalid_candidate_files(
        &self,
        initial: Option<crate::CandidateKey>,
    ) -> CandidatePartRead<Option<Vec<crate::MappingFile>>> {
        follow_candidate::<folder_scans::SkippedOtherFilesParams, _>(&self.store, initial, |rows| {
            Ok(folder_scans::skipped_files_of(rows)?)
        })
    }

    /// The pane's reads of one candidate, once: its head and the parts of its
    /// draft.
    #[cfg(any(test, feature = "test-utils"))]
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
        let draft = match summary_of(summary)? {
            None => None,
            Some(summary) => Some(crate::candidate_detail::CandidateDraftPane {
                album: filed_album_of(album)?.ok_or_else(|| {
                    DbError::unreadable(format!("the album of {key}"), None::<String>)
                })?,
                album_people: album_artists_of(artists)?,
                mapping: super::mapping_rows::mapping_table_of(&summary, tracks, files, images)?,
                left_out_audio: super::mapping_rows::left_out_of(left_out)?,
                summary,
            }),
        };
        Ok((head_of(head)?, draft))
    }

    /// One candidate as the pane reads it, once: its head and draft, with the
    /// verdict's resumed state and the file evidence of the listed candidate
    /// and the lookup choices, which tests check.
    #[cfg(any(test, feature = "test-utils"))]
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
pub(crate) type CandidatePartRead<Part> =
    coven::ReconfigurableLiveQuery<Option<crate::CandidateKey>, Part, crate::ImportError>;

/// A live read of the part of the candidate at a key that the statement `Q`
/// asks, and `part` makes of its rows.
fn follow_candidate<Q, Part>(
    store: &bae_store::Store,
    initial: Option<crate::CandidateKey>,
    part: fn(Q::Rows) -> Result<Part, crate::ImportError>,
) -> CandidatePartRead<Part>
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
