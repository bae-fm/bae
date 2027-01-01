//! A release as MCP's `release_detail_get` answers it: the release's detail
//! beside its tracks by side and the storage actions it offers, and the
//! storage actions of a release alone.

use crate::automation::{AutomationMoveFailure, AutomationReleaseStorageState};
use bae_store::{DbError, Store};

// The release `release` with what records state of it (its columns, files,
// catalog records, storage and cover), its tracks by side, where its files
// are, the storage actions it offers, and its failed move to the cloud; no row
// for a release the library does not hold.
coven::read!(
    ReleaseOf(release: String),
    r#"
    SELECT detail.*, tracks.*, actions.*, storage.*
    FROM @bae_records::records::release_detail::ReleaseDetail AS detail
    JOIN @bae_records::records::release_detail::ReleaseTrackList(
        given: @bae_members::profiles::fragments::OwnTrackRatings) AS tracks
      ON tracks.track_list_release_id = detail.detail_release_id
    JOIN @bae_transfers::storage_actions::ReleaseStorageActions AS actions
      ON actions.actions_release_id = detail.detail_release_id
    JOIN @bae_records::release_storage::ReleaseStorage AS storage
      ON storage.release_id = detail.detail_release_id
    WHERE detail.detail_release_id = :release
"#
);

// The storage actions the release `release` offers; no row for a release the
// library does not hold.
coven::read!(
    StorageActionsOf(release: String),
    r#"
    SELECT actions.*
    FROM @bae_transfers::storage_actions::ReleaseStorageActions AS actions
    WHERE actions.actions_release_id = :release
"#
);

/// What a release's read holds.
pub(crate) struct ReleaseRead {
    pub(crate) detail: bae_records::DbReleaseDetail,
    pub(crate) track_groups: Vec<bae_records::DbTrackGroup>,
    pub(crate) storage_state: AutomationReleaseStorageState,
    pub(crate) actions: bae_transfers::DbStorageActions,
    pub(crate) move_failure: Option<AutomationMoveFailure>,
}

/// The release `release_id`; `None` when the library holds no such release.
pub(crate) async fn release(
    store: &Store,
    release_id: &str,
) -> Result<Option<ReleaseRead>, DbError> {
    let rows = store.read_rows(ReleaseOfParams { release: release_id.to_owned() }).await?;
    rows.into_iter()
        .next()
        .map(|row| {
            Ok(ReleaseRead {
                storage_state: AutomationReleaseStorageState::from_core(row.storage.state()?),
                detail: row.detail.decoded()?,
                track_groups: row.tracks.track_groups()?,
                actions: row.actions.actions(),
                move_failure: row.storage.failed_move().map(|(changed, detail)| {
                    AutomationMoveFailure {
                        changed: changed.to_owned(),
                        detail: detail.map(str::to_owned),
                    }
                }),
            })
        })
        .transpose()
}

/// The storage actions the release `release_id` offers; `None` when the
/// library holds no such release.
pub(crate) async fn storage_actions(
    store: &Store,
    release_id: &str,
) -> Result<Option<bae_transfers::DbStorageActions>, DbError> {
    let rows = store.read_rows(StorageActionsOfParams { release: release_id.to_owned() }).await?;
    Ok(rows.into_iter().next().map(|row| row.actions.actions()))
}
