//! A release's storage: where its files are, the change on its way and the
//! storage actions it offers. The Mac's Storage sheet shows it as its band,
//! and a phone's album page as its transfer lines and its menu's Pin or
//! Unpin. One live read, whose release changes in place.

use crate::types::{
    BridgeMoveToThisDeviceStatus, BridgeReleaseDownloadStatus, BridgeReleaseStorageAction,
    BridgeReleaseStorageState,
};
use bae_bridge_shared::{
    BridgeMessage, BridgeOtherDevice, BridgeReleaseUpload, BridgeStorageRowStatus,
};
use bae_records::release_storage::ReleaseBandStorage;
use bae_records::UploadStep;
use bae_store::{DbError, Store};
use bae_transfers::download_entry::QueuedDownloadEntry;
use bae_transfers::storage_actions::ReleaseStorageActions;
use bae_transfers::{DownloadEntry, DownloadKind, DownloadStep, ReleaseChange};
use bae_types::release_storage::ReleaseStorageAction;

// The storage band of the release `release`: its storage, its entry in the
// download queue and the storage actions it offers; no row for a release the
// library does not hold.
coven::read!(
    ReleaseStorageBandOf(release: String)
    record Option<BridgeReleaseStorageBand> {
        storage_state: crate::types::BridgeReleaseStorageState =
            crate::reads::release_storage::storage_state(storage)?,
        storage_actions: Vec<crate::types::BridgeReleaseStorageAction> =
            crate::reads::release_storage::storage_actions(actions),
        upload: Option<bae_bridge_shared::BridgeReleaseUpload> =
            crate::reads::release_storage::upload(storage)?,
        change: Option<bae_bridge_shared::BridgeStorageRowStatus> =
            crate::reads::release_storage::change(storage, download)?,
        transitioning: bool = crate::reads::release_storage::transitioning(actions),
        unplayable_line: Option<bae_bridge_shared::BridgeMessage> =
            crate::reads::release_storage::unplayable_line(storage)?,
        shows_transfer_lines: bool =
            crate::reads::release_storage::shows_transfer_lines(storage, actions, download)?,
        download_status: Option<crate::types::BridgeReleaseDownloadStatus> =
            crate::reads::release_storage::download_status(storage, actions, download)?,
        move_to_this_device: Option<crate::types::BridgeMoveToThisDeviceStatus> =
            crate::reads::release_storage::move_to_this_device(download)?,
    },
    r#"
    SELECT storage.*, download.*, actions.*
    FROM @bae_records::release_storage::ReleaseBandStorage AS storage
    LEFT JOIN @bae_transfers::download_entry::QueuedDownloadEntry AS download
           ON download.release_id = storage.release_id
    JOIN @bae_transfers::storage_actions::ReleaseStorageActions AS actions
      ON actions.actions_release_id = storage.release_id
    WHERE storage.release_id = :release
"#
);

/// The release's entry in the download queue, when it has one.
fn entry(download: Option<QueuedDownloadEntry>) -> Result<Option<DownloadEntry>, DbError> {
    download.map(|queued| queued.entry()).transpose()
}

/// Where the release's files are.
fn state_of(storage: &ReleaseBandStorage) -> Result<bae_records::ReleaseStorageState, DbError> {
    Ok(bae_records::storage_state(storage.stored()?, storage.pinned()))
}

pub(crate) fn storage_state(
    storage: ReleaseBandStorage,
) -> Result<BridgeReleaseStorageState, DbError> {
    Ok(BridgeReleaseStorageState::from_core(state_of(&storage)?))
}

pub(crate) fn storage_actions(actions: ReleaseStorageActions) -> Vec<BridgeReleaseStorageAction> {
    let offered = actions.actions().offered.list();
    offered.into_iter().map(BridgeReleaseStorageAction::from_core).collect()
}

pub(crate) fn upload(storage: ReleaseBandStorage) -> Result<Option<BridgeReleaseUpload>, DbError> {
    Ok(storage.upload()?.map(|upload| {
        BridgeReleaseUpload::from_core(bae_views::album_detail::ReleaseUpload::from_raw(upload))
    }))
}

/// The change on its way, which the Storage sheet states.
pub(crate) fn change(
    storage: ReleaseBandStorage,
    download: Option<QueuedDownloadEntry>,
) -> Result<Option<BridgeStorageRowStatus>, DbError> {
    let upload = storage.upload()?.map(|raw| UploadStep::of_release(&raw));
    let change = ReleaseChange::of_release(upload, entry(download)?.as_ref());
    Ok(change.map(BridgeStorageRowStatus::from_change))
}

pub(crate) fn transitioning(actions: ReleaseStorageActions) -> bool {
    actions.actions().transitioning
}

/// The line saying why this device can't play the release; `None` when it
/// can.
pub(crate) fn unplayable_line(
    storage: ReleaseBandStorage,
) -> Result<Option<BridgeMessage>, DbError> {
    Ok(storage.other_device()?.map(|device| BridgeOtherDevice::from_core(device).line()))
}

pub(crate) fn download_status(
    storage: ReleaseBandStorage,
    actions: ReleaseStorageActions,
    download: Option<QueuedDownloadEntry>,
) -> Result<Option<BridgeReleaseDownloadStatus>, DbError> {
    Ok(release_download_status(
        state_of(&storage)?,
        &actions.actions().offered.list(),
        entry(download)?.as_ref(),
    ))
}

/// Whether a phone's album page shows a transfer line: the release's files
/// upload from this device, or its pin waits, runs or has failed.
pub(crate) fn shows_transfer_lines(
    storage: ReleaseBandStorage,
    actions: ReleaseStorageActions,
    download: Option<QueuedDownloadEntry>,
) -> Result<bool, DbError> {
    let uploading = storage.upload()?.is_some();
    let status = download_status(storage, actions, download)?;
    Ok(transfer_lines_show(uploading, status.as_ref()))
}

pub(crate) fn move_to_this_device(
    download: Option<QueuedDownloadEntry>,
) -> Result<Option<BridgeMoveToThisDeviceStatus>, DbError> {
    Ok(release_move_to_this_device_status(entry(download)?.as_ref()))
}

/// Whether a transfer line shows for a release that has files in this device's
/// upload queue (`uploading`) and the download control `download`.
fn transfer_lines_show(uploading: bool, download: Option<&BridgeReleaseDownloadStatus>) -> bool {
    uploading
        || matches!(
            download,
            Some(
                BridgeReleaseDownloadStatus::Queued
                    | BridgeReleaseDownloadStatus::Downloading
                    | BridgeReleaseDownloadStatus::Failed { .. }
            )
        )
}

/// The release's move-to-this-device status from its entry in the download
/// queue; `None` when the entry is not a move-to-this-device, or there is none.
fn release_move_to_this_device_status(
    download: Option<&DownloadEntry>,
) -> Option<BridgeMoveToThisDeviceStatus> {
    let Some(DownloadEntry { kind: DownloadKind::MoveToThisDevice, step }) = download else {
        return None;
    };
    Some(match step {
        DownloadStep::Queued => BridgeMoveToThisDeviceStatus::Queued,
        DownloadStep::Running => BridgeMoveToThisDeviceStatus::Making,
        DownloadStep::Failed { error } => {
            BridgeMoveToThisDeviceStatus::Failed { error: error.clone() }
        }
    })
}

/// The control's state for one release, or `None` when there is no control to
/// show at all — no storage, or a release whose audio is already local.
///
/// **Available means exactly "core offers Pin".** Deriving it from `pinned` alone
/// would repeat the check the storage actions query already makes,
/// and would disagree with it the moment that query changes. `Unpin` is not
/// consulted for the same reason in reverse: it appears exactly when `pinned`, so
/// `pinned` already says it. `MoveToThisDevice` / `Upload` are desktop transitions
/// this control has nothing to do with.
fn release_download_status(
    state: bae_records::ReleaseStorageState,
    storage_actions: &[ReleaseStorageAction],
    download: Option<&DownloadEntry>,
) -> Option<BridgeReleaseDownloadStatus> {
    match download {
        Some(DownloadEntry { kind: DownloadKind::Pin, step }) => Some(match step {
            DownloadStep::Queued => BridgeReleaseDownloadStatus::Queued,
            DownloadStep::Running => BridgeReleaseDownloadStatus::Downloading,
            DownloadStep::Failed { error } => {
                BridgeReleaseDownloadStatus::Failed { error: error.clone() }
            }
        }),
        // Making the release local is not this control's to show.
        Some(DownloadEntry { kind: DownloadKind::MoveToThisDevice, .. }) => None,
        None if state == (bae_records::ReleaseStorageState::InStorage { pinned: true }) => {
            Some(BridgeReleaseDownloadStatus::Downloaded)
        }
        None if storage_actions.contains(&ReleaseStorageAction::Pin) => {
            Some(BridgeReleaseDownloadStatus::Available)
        }
        None => None,
    }
}

/// Follow the storage band of the release the request names, from none: `None`
/// too for a release the library does not hold.
pub(crate) fn subscribe_release_storage_band(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<BridgeReleaseStorageBand>, DbError> {
    store
        .subscribe_reconfigurable(None::<String>, |release_id| {
            Ok(coven::Maybe::new(release_id.clone(), |release| ReleaseStorageBandOfParams {
                release: release.clone(),
            }))
        })
        .process(|_, rows| {
            let band = rows.map(|(_, rows)| ReleaseStorageBandOfRow::records(rows));
            Ok(band.transpose()?.flatten())
        })
}

/// The storage band of the release `release_id`, read once; `None` for a
/// release the library does not hold.
#[cfg(any(test, feature = "test-utils"))]
pub async fn find_release_storage_band(
    store: &Store,
    release_id: &str,
) -> Result<Option<BridgeReleaseStorageBand>, DbError> {
    let statement = ReleaseStorageBandOfParams { release: release_id.to_string() };
    store
        .read(move |sql| Ok(sql.reads(&statement)?))
        .process(|rows| Ok(ReleaseStorageBandOfRow::records(rows)?))
        .await
}

#[cfg(test)]
#[path = "release_storage_tests.rs"]
mod tests;
