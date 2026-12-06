//! One candidate as the pane reads it, in the two reads the pane runs: its
//! head, where the candidate stands (its folder and files, the releases it is
//! linked to, what is running for it, and where the list places it, which the
//! pane reads from the list's placement as the list's rows do), and its draft.
//! And a folder that failed validation, read whole for the pane that looks
//! into it.

use super::listed::ListedColumns;
use super::*;
use crate::candidate_detail::{
    CandidateDraftPane, CandidateImportStatus, CandidatePanePlacement, CandidateStage,
    ImportCandidateHead,
};
use crate::cover_art::CoverChoice;
use crate::tables::import_state::fragments::PickedLibraryStatus;
use crate::triage::CandidateLiveState;
use crate::TriageTab;
use crate::{ImportedRelease, MetadataPresentation};

use super::pane_read::{
    PaneDraftParams, PaneDraftRow, PaneDraftRows, PaneHeadParams, PaneHeadRow, PaneHeadRows,
};

impl ImportCandidateHead {
    /// The head a read of the pane's head returned.
    fn of(row: PaneHeadRows) -> Result<Self, crate::ImportError> {
        let PaneHeadRows {
            listed,
            scan,
            grouping,
            files,
            standing,
            imported,
            signals,
            stated,
            failure,
            pane_failure,
            import_status,
        } = row;
        let key = listed.listed_key.clone();
        let unlisted =
            || DbError::unreadable(format!("the scan_candidate rows of listed {key}"), 0);
        let broken = |what: &str| DbError::unreadable(format!("the pane's head of {key}"), what);
        let part_count = u64::try_from(listed.part_count).map_err(|error| {
            DbError::unreadable("the part count of a listed candidate", error.to_string())
        })?;
        let listed_columns = ListedColumns::of(&listed)?;
        let entry = release_groupings::CandidateEntry::of(
            scan.ok_or_else(unlisted)?,
            grouping,
            standing,
            imported.clone(),
        )?
        .ok_or_else(unlisted)?;
        let actionable = entry.actionable();
        let files = files
            .and_then(|files| files.pane_files)
            .ok_or_else(|| DbError::unreadable(format!("the files of {key}"), None::<String>))?;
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
        let import_status = match import_status.as_deref() {
            None => None,
            Some("importing") => Some(CandidateImportStatus::Importing {
                step: entry.runtime.import.ok_or_else(|| broken("imports at no step"))?,
            }),
            Some("complete") => Some(CandidateImportStatus::Complete {
                release: imported.clone().ok_or_else(|| broken("completes no import"))?,
            }),
            Some("blocked") => Some(CandidateImportStatus::Blocked {
                reason: entry.block.clone().ok_or_else(|| broken("is blocked for no reason"))?,
            }),
            Some("error") => Some(CandidateImportStatus::Error {
                failure: failure
                    .as_ref()
                    .map(|failure| failure.reason.clone())
                    .ok_or_else(|| broken("fails with no failure"))?,
            }),
            Some(other) => return Err(DbError::unreadable("the import status", other).into()),
        };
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
            files: pane_files::pane_files_of_json(&files)?,
            part_count,
            actionable,
            skipped: entry.skipped,
            placement,
            live: CandidateLiveState::of(listed.actions, entry.runtime, listed.standing),
            import_status,
            signals: import_state::pane_signals_of(signals.as_ref())?,
            stage,
        })
    }
}

/// A candidate's draft and the rows its pane draws beside it.
struct DraftRows {
    draft: crate::CandidateDraft,
    draft_blank: bool,
    mapping: super::mapping_rows::MappingRows,
    album_people: Option<crate::ArtistField>,
    metadata_provenance: Option<crate::MetadataProvenance>,
    release_link: Option<crate::ReleaseLink>,
    records: Option<Vec<bae_catalogs::records::ReleaseRecord>>,
    picked_library_status: Option<LibraryStatus>,
    album: crate::DraftAlbum,
    /// The cover the candidate commits with: its stored selection, with the
    /// image its scan stored for it.
    cover: Option<CoverChoice>,
    /// The stretch of a file the preview player holds, which marks the
    /// mapping row that plays it.
    previewed: Option<bae_track_audio::PreviewTarget>,
}

impl DraftRows {
    /// The draft the pane's draft returned; `None` for a candidate this
    /// device imported a release from, which holds none.
    fn of(row: PaneDraftRows) -> Result<Option<Self>, DbError> {
        if !row.drafting {
            return Ok(None);
        }
        let key = row.pane_key;
        let missing = |what: &str| DbError::unreadable(format!("{what} of {key}"), None::<String>);
        let draft = row
            .draft
            .ok_or_else(|| missing("import_candidate_edit of a candidate not imported here"))?;
        let flags = row.flags.ok_or_else(|| missing("import_candidate_edit of a stored draft"))?;
        Ok(Some(Self {
            draft: import_state::draft_of(&draft)?,
            draft_blank: flags.draft_blank,
            mapping: super::mapping_rows::MappingRows::of_document(
                row.mapping
                    .and_then(|mapping| mapping.mapping)
                    .ok_or_else(|| missing("the mapping"))?,
            ),
            album_people: row
                .artist_field
                .and_then(|field| field.artist_field)
                .as_deref()
                .map(artist_field_of_json)
                .transpose()?,
            metadata_provenance: row
                .provenance
                .map(|stored| {
                    import_state::StoredProvenance::new(
                        stored.provenance_kind,
                        stored.provenance_source,
                        stored.provenance_release_id,
                    )
                    .provenance()
                })
                .transpose()?,
            release_link: row
                .link
                .map(|stored| {
                    import_state::StoredReleaseLink::new(
                        stored.link_key.to_string(),
                        stored.link_kind,
                        stored.link_source,
                        stored.link_release_id,
                        stored.link_partners,
                        stored.link_albums,
                    )
                    .link()
                })
                .transpose()?,
            records: row
                .linked_records
                .as_deref()
                .map(import_state::claimed_records_of_json)
                .transpose()?,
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
            album: crate::tables::draft_rows::DraftAlbumRow::of(
                row.album.ok_or_else(|| missing("the album"))?,
            )?
            .album(&key.to_string())?,
            cover: row.cover.map(|cover| folder_scans::cover_choice_of(cover, &key)).transpose()?,
            previewed: row.previewed.map(|previewed| previewed.target()).transpose()?,
        }))
    }

    /// What the pane draws of the draft.
    fn pane(self) -> Result<CandidateDraftPane, crate::ImportError> {
        let Self {
            draft,
            draft_blank,
            mapping,
            album_people,
            metadata_provenance,
            release_link,
            records,
            picked_library_status,
            album,
            cover,
            previewed,
        } = self;
        let super::mapping_rows::MappingRead { table: mapping, track_length_ms, left_out_audio } =
            mapping.read(album_people.is_some(), previewed.as_ref())?;
        let metadata_draft = draft.release_edit();
        Ok(CandidateDraftPane {
            picked_library_status,
            album,
            pressing_offers: metadata_draft.pressing.offers(),
            // A draft read from the files' own tags states no edition or copy.
            release_lines: (!matches!(
                metadata_provenance,
                Some(crate::MetadataProvenance::FileMetadata)
            ))
            .then(|| metadata_draft.pressing.release_lines(track_length_ms)),
            metadata_draft,
            album_people,
            metadata_draft_is_blank: draft_blank,
            metadata_provenance,
            release_link,
            mapping,
            left_out_audio,
            cover,
            records,
        })
    }
}

impl From<&Option<crate::CandidateKey>> for PaneHeadParams {
    fn from(key: &Option<crate::CandidateKey>) -> Self {
        Self { key: key.clone() }
    }
}

impl From<&Option<crate::CandidateKey>> for PaneDraftParams {
    fn from(key: &Option<crate::CandidateKey>) -> Self {
        Self { key: key.clone() }
    }
}

/// The head the pane's head read answered at its one key; `None` when the key
/// names no release the list lists.
fn head_of(rows: Vec<PaneHeadRow>) -> Result<Option<ImportCandidateHead>, crate::ImportError> {
    rows.into_iter().next().map(|row| ImportCandidateHead::of(row.head)).transpose()
}

/// The draft the pane's draft read answered at its one key; `None` when the
/// key names no release the list lists, or one this device imported.
fn draft_of(rows: Vec<PaneDraftRow>) -> Result<Option<CandidateDraftPane>, crate::ImportError> {
    rows.into_iter()
        .next()
        .map(|row| DraftRows::of(row.draft))
        .transpose()?
        .flatten()
        .map(DraftRows::pane)
        .transpose()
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

    /// The draft of the candidate the request names, as the pane reads it,
    /// live; `None` for no key, a key naming no release the list lists, or a
    /// release this device imported.
    pub(crate) fn subscribe_import_candidate_draft(
        &self,
        initial: Option<crate::CandidateKey>,
    ) -> coven::ReconfigurableLiveQuery<
        Option<crate::CandidateKey>,
        Option<CandidateDraftPane>,
        crate::ImportError,
    > {
        self.store
            .subscribe_reconfigurable(initial, |key| Ok(PaneDraftParams::from(key)))
            .process(|_, rows| draft_of(rows))
    }

    /// The mapping rows and album artists of the pane's draft read, once.
    pub(super) async fn load_pane_mapping(
        &self,
        key: &crate::CandidateKey,
    ) -> Result<(super::mapping_rows::MappingRows, Option<crate::ArtistField>), crate::ImportError>
    {
        let request = PaneDraftParams::from(&Some(key.clone()));
        let row = self.store.read_row(request).await?;
        let draft = DraftRows::of(row.draft)?.ok_or_else(|| {
            DbError::unreadable("the draft of an imported candidate", None::<String>)
        })?;
        Ok((draft.mapping, draft.album_people))
    }

    /// The folder that failed validation at the key the read is set to, as
    /// the pane that shows its details reads it, live; `None` for no key, or
    /// a key naming no such folder, which clears a selection. Each statement
    /// in `invalid_detail_read` keeps only rows whose folder the scan stored
    /// as invalid, so the read returns no rows for a key of any other kind.
    pub(crate) fn subscribe_invalid_candidate(
        &self,
        initial: Option<crate::CandidateKey>,
    ) -> coven::ReconfigurableLiveQuery<
        Option<crate::CandidateKey>,
        Option<crate::InvalidCandidateDetail>,
        bae_store::DbError,
    > {
        self.store
            .subscribe_reconfigurable(initial, |key| {
                Ok(coven::Maybe::new(key.clone(), folder_scans::invalid_detail_read))
            })
            .process(|_, reads| match reads {
                Some((key, reads)) => folder_scans::invalid_detail_of(&key, reads),
                None => Ok(None),
            })
    }

    /// The pane's two reads of one candidate, once: its head and its draft.
    #[cfg(any(test, feature = "test-utils"))]
    pub(crate) async fn load_pane_reads(
        &self,
        key: &crate::CandidateKey,
    ) -> Result<(Option<ImportCandidateHead>, Option<CandidateDraftPane>), crate::ImportError> {
        let request = Some(key.clone());
        self.store
            .read(move |sql| {
                Ok((
                    bae_store::statement_rows(&sql, &PaneHeadParams::from(&request))?,
                    bae_store::statement_rows(&sql, &PaneDraftParams::from(&request))?,
                ))
            })
            .process(|(head, draft)| -> Result<_, crate::ImportError> {
                Ok((head_of(head)?, draft_of(draft)?))
            })
            .await
    }

    /// One candidate as the pane reads it, once, with the values the pane no
    /// longer reads that tests check.
    #[cfg(any(test, feature = "test-utils"))]
    pub(crate) async fn load_import_candidate(
        &self,
        key: &crate::CandidateKey,
    ) -> Result<Option<crate::ImportCandidateDetail>, crate::ImportError> {
        let (head, draft) = self.load_pane_reads(key).await?;
        let Some(head) = head else { return Ok(None) };
        let Some(crate::ListedCandidate::Folder(listed)) = self.load_listed_candidate(key).await?
        else {
            return Ok(None);
        };
        let lookup_choices = self.load_candidate_lookup_choices(key).await?;
        Ok(Some(crate::ImportCandidateDetail {
            head,
            draft,
            resumed_identify_state: listed.resumed_identify_state,
            file_evidence: listed.file_evidence,
            lookup_choices,
        }))
    }
}

#[cfg(test)]
#[path = "pane_tests.rs"]
mod tests;
