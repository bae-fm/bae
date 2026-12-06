//! The candidates the import list lists, read whole for automation: each
//! candidate with the values automation shows, what is in flight for it and
//! the library statuses of the releases its verdicts offer, and each folder
//! that failed validation as its row shows it. A read answers with one
//! statement over every listed candidate, in key order.

use super::*;
use crate::candidate_detail::CandidateImportStatus;
use crate::candidate_runtime::{compose, CandidateRuntimeSnapshot};
use crate::folder_scanner::FolderCandidate;
use crate::tables::import_state::fragments::Failure;
use crate::tables::import_state::run_rows::runtime_of;
use bae_identify::signals::PaneSignals;
use bae_identify::IdentifyStateView;
use bae_records::source_audio::SourceAudioSummary;
use bae_records::{LibraryCheck, LibraryStatus};

// Each candidate of `keys`: what automation shows of its scan, grouping,
// standing, imported release, files, current state, file evidence, its
// runtime, the library statuses of its stored verdict and of its run in
// flight, and its draft with its tracks and failure unless this device
// imported a release from it.
coven::fragment!(
    ListedFolderRows with keys(candidate_key BLOB) { folder_key: crate::CandidateKey },
    r#"
    SELECT keys.candidate_key AS folder_key, scan.*, grouping.*, audio.*, standing.*,
           imported.*, state.*, evidence.*, runtime.*, stored_statuses.*,
           run_statuses.*, draft.*, failure.*, tracks.*
    FROM keys
    LEFT JOIN @crate::tables::folder_scans::fragments::ScanItems(keys: (SELECT * FROM keys))
        AS scan ON scan.path = keys.candidate_key
    LEFT JOIN @crate::tables::release_groupings::fragments::GroupingOfCandidate(
        keys: (SELECT * FROM keys)) AS grouping ON grouping.grouping_of_key = keys.candidate_key
    LEFT JOIN @crate::tables::folder_scans::fragments::FolderAudio(keys: (SELECT * FROM keys))
        AS audio ON audio.audio_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::fragments::Standing(keys: (SELECT * FROM keys))
        AS standing ON standing.standing_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_origin::fragments::ImportedRelease(
        keys: (SELECT * FROM keys)) AS imported ON imported.imported_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::current_owner::CurrentOwner(
        keys: (SELECT * FROM keys)) AS owner ON owner.owner_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::state_fragments::CurrentState(
        owner: (SELECT owner.content_hash, owner.identify_run
            FROM @crate::tables::import_state::current_owner::CurrentOwner(
                keys: (SELECT * FROM keys)) AS owner),
        cell_cards_of: (SELECT owner.content_hash, owner.identify_run
            FROM @crate::tables::import_state::current_owner::CurrentOwner(
                keys: (SELECT * FROM keys)) AS owner))
        AS state ON state.owner_row = owner.content_hash
    LEFT JOIN @crate::tables::import_state::fragments::FileEvidence(keys: (SELECT * FROM keys))
        AS evidence ON evidence.file_evidence_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::run_rows::RuntimeRows(keys: (SELECT * FROM keys))
        AS runtime ON runtime.runtime_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::card_fragments::VerdictLibraryStatuses(
        owner: (SELECT owner.content_hash, owner.identify_run
            FROM @crate::tables::import_state::current_owner::CurrentOwner(
                keys: (SELECT * FROM keys)) AS owner))
        AS stored_statuses ON stored_statuses.statuses_row = owner.content_hash
    LEFT JOIN @crate::tables::import_state::card_fragments::VerdictLibraryStatuses(
        owner: (SELECT NULL AS content_hash, run.identify_run
            FROM @crate::tables::import_state::run_rows::ChosenRun(
                keys: (SELECT * FROM keys)) AS run
            WHERE run.identify_run IS NOT NULL))
        AS run_statuses ON run_statuses.statuses_row = 'run ' || runtime.runtime_run
    LEFT JOIN @crate::tables::folder_scans::row_fragments::ScanContent AS content
        ON content.candidate_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_state::fragments::DraftRows(
        candidate: (SELECT scanned.content_hash
            FROM keys
            JOIN @crate::tables::folder_scans::row_fragments::ScanContent AS scanned
                ON scanned.candidate_key = keys.candidate_key))
        AS draft ON imported.imported_key IS NULL AND draft.draft_hash = content.content_hash
    LEFT JOIN @crate::tables::import_state::fragments::Failure(keys: (SELECT * FROM keys))
        AS failure ON imported.imported_key IS NULL AND failure.failure_key = keys.candidate_key
    LEFT JOIN @crate::tables::import_list::listed_candidates::ListedTracks(
        keys: (SELECT * FROM keys))
        AS tracks ON imported.imported_key IS NULL AND tracks.tracks_key = keys.candidate_key
"#);

// The draft tracks of each candidate of `keys`, as the draft stores them, in
// the draft's order, as one JSON array.
coven::fragment!(
    ListedTracks with keys(candidate_key BLOB) {
        tracks_key: crate::CandidateKey,
        draft_tracks: Option<String>
    },
    r#"
    SELECT keys.candidate_key AS tracks_key, (
        SELECT json_group_array(json(track.row_track) ORDER BY track.row_position)
        FROM @crate::tables::import_list::part_fragments::PaneTrackRows(
            keys: (SELECT keys.candidate_key AS candidate_key)) AS track
    ) AS draft_tracks
    FROM keys
"#);

// Each placement of `keys` that the list lists as a candidate or as a folder
// that failed validation: the candidate's rows, or the folder's `ListedRow`
// document. A candidate has one row for each pressing row of the cards of its
// stored verdict and of its run in flight, each row holding the candidate's
// own columns.
coven::fragment!(
    ListedCandidateRows with keys(candidate_key BLOB) {
        listed_candidate_key: crate::CandidateKey,
        listed_root: Vec<u8>,
        listed_item: String,
        invalid_row: Option<String>
    },
    r#"
    SELECT p.key AS listed_candidate_key, p.watched_folder_path AS listed_root,
           p.item AS listed_item,
           CASE WHEN p.item = 'invalid'
               THEN @crate::tables::import_list::row_fragments::ListedRow(parent: p) END
               AS invalid_row,
           folder.*, owner_cards.*
    FROM keys
    JOIN import_list_placement AS p
        ON p.key = keys.candidate_key AND p.item IN ('candidate', 'invalid')
    LEFT JOIN @crate::tables::import_list::listed_candidates::ListedFolderRows(keys: (
        SELECT folded.key AS candidate_key FROM import_list_placement AS folded
        JOIN keys ON keys.candidate_key = folded.key
        WHERE folded.item = 'candidate')) AS folder ON folder.folder_key = p.key
    LEFT JOIN @crate::tables::import_state::card_fragments::KeyOwnerCards(keys: (
        SELECT folded.key AS candidate_key FROM import_list_placement AS folded
        JOIN keys ON keys.candidate_key = folded.key
        WHERE folded.item = 'candidate')) AS owner_cards ON owner_cards.cards_key = p.key
"#);

coven::read!(
    writer ListedCandidates,
    r#"
    SELECT listed.*
    FROM @crate::tables::import_list::listed_candidates::ListedCandidateRows(keys: (
        SELECT p.key AS candidate_key FROM import_list_placement AS p
        WHERE p.item IN ('candidate', 'invalid'))) AS listed
    ORDER BY listed.listed_candidate_key, listed.owner_kind, listed.card_order,
        listed.section_number, listed.row_kind = 'narrowed_out', listed.row_order
"#
);

coven::read!(
    writer ListedCandidateOf(key: crate::CandidateKey),
    r#"
    SELECT listed.*
    FROM @crate::tables::import_list::listed_candidates::ListedCandidateRows(
        keys: (SELECT :key AS candidate_key)) AS listed
    ORDER BY listed.owner_kind, listed.card_order, listed.section_number,
        listed.row_kind = 'narrowed_out', listed.row_order
"#
);

/// A release the import list lists, as automation reads it.
pub enum ListedCandidate {
    Folder(Box<ListedFolder>),
    /// A folder that failed validation.
    Invalid(crate::triage::InvalidRow),
}

/// A candidate the import list lists, with the values automation shows.
pub struct ListedFolder {
    pub candidate: FolderCandidate,
    /// Whether the person set it aside.
    pub skipped: bool,
    /// How many tracks its folder holds.
    pub track_count: u32,
    /// What its folder's audio is; `None` for a folder with none.
    pub source_audio: Option<SourceAudioSummary>,
    /// The identify state its stored verdict stands back up as; `Idle` when
    /// the tables hold no verdict for its files.
    pub resumed_identify_state: IdentifyStateView,
    /// The signals identification settled on, or `None` before it has.
    pub signals: Option<PaneSignals>,
    /// Where its import stands: the one running now, or what the last one
    /// left in the tables.
    pub import_status: Option<CandidateImportStatus>,
    /// The Disc IDs and barcodes that name a file of it.
    pub file_evidence: Vec<crate::FileEvidence>,
    /// Its draft; `None` once this device imported a release from its files.
    pub draft: Option<ListedDraft>,
    /// What is in flight for it; `None` when nothing is.
    pub runtime: Option<CandidateRuntimeSnapshot>,
    /// The library statuses of the releases its stored verdict offers or
    /// sets aside.
    pub stored_statuses: VerdictStatuses,
    /// The library statuses of the releases its run in flight offers or sets
    /// aside.
    pub run_statuses: VerdictStatuses,
}

impl ListedFolder {
    /// Whether this device imported a release from the candidate's files.
    pub fn is_added(&self) -> bool {
        self.draft.is_none()
    }
}

/// The draft of a candidate this device imported nothing from.
pub struct ListedDraft {
    /// What the candidate is linked to in the catalogs.
    pub release_link: Option<crate::ReleaseLink>,
    /// The draft's form, with the mapping table's track rows.
    pub edit: crate::RawReleaseEdit,
    /// The failure of its last import, unless an import is running.
    pub failure: Option<crate::ImportFailure>,
}

/// The library status of each release a verdict offers or sets aside, with
/// the catalog that names it.
pub struct VerdictStatuses(Vec<(bae_catalogs::catalog::Catalog, LibraryStatus)>);

impl VerdictStatuses {
    /// The status of each of `checks`, in their order, found by catalog and
    /// release id; an error for a check the verdict holds no status for.
    pub fn of(&self, checks: &[LibraryCheck]) -> Result<Vec<LibraryStatus>, crate::ImportError> {
        checks
            .iter()
            .map(|check| {
                self.0
                    .iter()
                    .find(|(source, status)| {
                        *source == check.source && status.release_id == check.release_id
                    })
                    .map(|(_, status)| status.clone())
                    .ok_or_else(|| {
                        DbError::unreadable(
                            "the library status of a release a verdict offers",
                            format!("{} {}", check.source.as_str(), check.release_id),
                        )
                        .into()
                    })
            })
            .collect()
    }

    /// The statuses of a `VerdictLibraryStatuses` document; none for an
    /// owner the read holds no verdict of.
    fn of_document(document: Option<String>) -> Result<Self, DbError> {
        #[derive(serde::Deserialize)]
        struct Entry {
            source: String,
            release_id: String,
            albums: serde_json::Value,
        }
        let Some(document) = document else {
            return Ok(Self(Vec::new()));
        };
        let entries: Vec<Entry> = serde_json::from_str(&document).map_err(|error| {
            DbError::unreadable_json("a verdict's library statuses", &document, error)
        })?;
        entries
            .into_iter()
            .map(|entry| {
                let source = entry.source.parse().map_err(|error: String| {
                    DbError::unreadable("the catalog of a verdict's library status", error)
                })?;
                let status = bae_records::records::fragments::library_status_of_columns(
                    entry.release_id,
                    &entry.albums.to_string(),
                )?;
                Ok((source, status))
            })
            .collect::<Result<_, DbError>>()
            .map(Self)
    }
}

/// The summary of a folder's audio that `FolderAudio` computed.
pub(super) fn source_audio_of(json: Option<String>) -> Result<Option<SourceAudioSummary>, DbError> {
    let Some(json) = json else {
        return Ok(None);
    };
    SourceAudioSummary::deserialize_stored(&mut serde_json::Deserializer::from_str(&json)).map_err(
        |error| DbError::unreadable_json("the audio summary of a listed folder", &json, error),
    )
}

/// The draft's tracks that `ListedTracks` returned.
fn draft_tracks_of(json: String) -> Result<Vec<crate::RawTrackEdit>, DbError> {
    let stored: Vec<crate::tables::import_state::StoredTrack> = serde_json::from_str(&json)
        .map_err(|error| DbError::unreadable_json("the draft's tracks", &json, error))?;
    stored.into_iter().map(|track| Ok(track.track()?.edit.as_edit())).collect()
}

/// The folder of one row of the list's read, with the verdicts and cards that
/// the rows of its candidate hold.
fn folder_of(
    rows: ListedFolderRows,
    verdicts: import_state::KeyVerdicts,
) -> Result<ListedFolder, crate::ImportError> {
    let key = rows.folder_key;
    let unreadable =
        |what: &str| DbError::unreadable(format!("{what} of listed {key}"), None::<String>);
    let imported = rows.imported.clone();
    let entry = release_groupings::CandidateEntry::of(
        rows.scan.ok_or_else(|| unreadable("the scan_candidate rows"))?,
        rows.grouping,
        rows.standing,
        rows.imported,
    )?
    .ok_or_else(|| unreadable("the scan_candidate rows"))?;
    let audio = rows.audio.ok_or_else(|| unreadable("the files"))?;
    let current = rows.state.map(import_state::current_state_of).transpose()?;
    let stored_verdict = import_state::stored_verdict_view(current.as_ref(), verdicts.stored);
    let (release_link, signals) = match current {
        Some(state) => (state.release_link, state.signals),
        None => (None, None),
    };
    let stage = match imported {
        Some(imported) => {
            let (release_id, album_id) = imported.release.into_ids();
            Err(crate::ImportedRelease { release_id, album_id })
        }
        None => {
            let draft = rows.draft.ok_or_else(|| unreadable("the draft"))?;
            let tracks = draft_tracks_of(
                rows.tracks
                    .and_then(|tracks| tracks.draft_tracks)
                    .ok_or_else(|| unreadable("the draft's tracks"))?,
            )?;
            let failure = rows
                .failure
                .map(|Failure { failure_error, failed_at, .. }| {
                    import_state::failure_of(failure_error, &failed_at)
                })
                .transpose()?;
            Ok((import_state::draft_of(&draft)?, tracks, failure))
        }
    };
    let importing = entry.runtime.importing();
    let import_status = match &stage {
        Err(release) => CandidateImportStatus::standing(
            entry.runtime.import,
            Some(release),
            entry.block.as_ref(),
            None,
        ),
        Ok((_, _, failure)) => CandidateImportStatus::standing(
            entry.runtime.import,
            None,
            entry.block.as_ref(),
            failure.as_ref().map(|failure| &failure.reason),
        ),
    };
    let draft = stage.ok().map(|(draft, tracks, failure)| ListedDraft {
        release_link,
        edit: crate::RawReleaseEdit { tracks, ..draft.release_edit() },
        failure: CandidateImportStatus::shown_failure(importing, failure),
    });
    let runtime = rows
        .runtime
        .map(|runtime| runtime_of(runtime, verdicts.run))
        .transpose()?
        .and_then(|(key, stored)| compose(&key, &stored));
    Ok(ListedFolder {
        candidate: entry.candidate,
        skipped: entry.skipped,
        track_count: u32::try_from(audio.audio_track_count).map_err(|error| {
            DbError::unreadable("the track count of a listed folder", error.to_string())
        })?,
        source_audio: source_audio_of(audio.audio_summary)?,
        resumed_identify_state: stored_verdict.unwrap_or(IdentifyStateView::Idle),
        signals,
        import_status,
        file_evidence: import_state::file_evidence_of_json(
            &rows.evidence.ok_or_else(|| unreadable("the file evidence"))?.file_evidence,
        )?,
        draft,
        runtime,
        stored_statuses: VerdictStatuses::of_document(
            rows.stored_statuses.map(|statuses| statuses.library_statuses),
        )?,
        run_statuses: VerdictStatuses::of_document(
            rows.run_statuses.map(|statuses| statuses.library_statuses),
        )?,
    })
}

/// The listed candidate that the rows of one key of the list's read hold,
/// which repeat the candidate's columns beside each card row of its verdicts.
fn listed_of(rows: Vec<ListedCandidateRows>) -> Result<ListedCandidate, crate::ImportError> {
    let (row, owner_cards) =
        import_state::first_with_cards(rows, |row: &mut ListedCandidateRows| {
            row.owner_cards.take()
        });
    let key = row.listed_candidate_key;
    if row.listed_item == "invalid" {
        let document = row.invalid_row.ok_or_else(|| {
            DbError::unreadable(format!("the listed row of {key}"), None::<String>)
        })?;
        let columns = super::row_columns::release_columns(&document)?;
        return Ok(ListedCandidate::Invalid(super::window::invalid_row_of(
            row.listed_root,
            key,
            columns,
        )?));
    }
    let folder = row
        .folder
        .ok_or_else(|| DbError::unreadable(format!("the rows of listed {key}"), None::<String>))?;
    let verdicts = import_state::key_verdicts_of(owner_cards)?;
    Ok(ListedCandidate::Folder(Box::new(folder_of(folder, verdicts)?)))
}

impl ImportTables {
    /// Every release the import list lists, in key order, read with one
    /// statement.
    pub(crate) async fn load_listed_candidates(
        &self,
    ) -> Result<Vec<ListedCandidate>, crate::ImportError> {
        self.store
            .read(|sql| Ok(statement_rows(&sql, &ListedCandidatesParams {})?))
            .process(|rows| {
                import_state::runs_by_key(rows.into_iter().map(|row| row.listed).collect(), |row| {
                    row.listed_candidate_key.clone()
                })
                .into_iter()
                .map(|(_, rows)| listed_of(rows))
                .collect()
            })
            .await
    }

    /// The release the import list lists at `key`; `None` when it lists none
    /// there.
    pub(crate) async fn load_listed_candidate(
        &self,
        key: &crate::CandidateKey,
    ) -> Result<Option<ListedCandidate>, crate::ImportError> {
        let key = key.clone();
        self.store
            .read(move |sql| Ok(statement_rows(&sql, &ListedCandidateOfParams { key })?))
            .process(|rows| {
                import_state::runs_by_key(rows.into_iter().map(|row| row.listed).collect(), |row| {
                    row.listed_candidate_key.clone()
                })
                .into_iter()
                .next()
                .map(|(_, rows)| listed_of(rows))
                .transpose()
            })
            .await
    }
}

#[cfg(test)]
#[path = "listed_candidates_tests.rs"]
mod tests;
