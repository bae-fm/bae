//! A release's storage: where its files are, the change on its way and the
//! storage actions it offers. The Mac's Storage sheet shows it as its band,
//! and a phone's album page as its transfer lines and its menu's Pin or
//! Unpin.

use super::*;
use crate::album_detail::{
    release_download_status, release_move_to_this_device_status, storage_state,
    MoveToThisDeviceStatus, ReleaseDownloadStatus, ReleasePlayability, ReleaseStorageState,
    ReleaseUpload,
};
use bae_types::release_storage::ReleaseStorageAction;

/// What a release's storage band shows. Each value is the one the release's
/// detail names the same ([`crate::album_detail::ReleaseDetail`]).
#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseStorageBand {
    pub storage_state: ReleaseStorageState,
    pub storage_actions: Vec<ReleaseStorageAction>,
    pub upload: Option<ReleaseUpload>,
    pub transitioning: bool,
    pub playability: ReleasePlayability,
    /// Whether a phone's album page shows a transfer line: the release's
    /// files upload from this device, or its pin waits, runs or has failed.
    pub shows_transfer_lines: bool,
    pub download_status: Option<ReleaseDownloadStatus>,
    pub move_to_this_device: Option<MoveToThisDeviceStatus>,
}

impl LibraryViews {
    /// Follow the storage band of the release `initial` names, or none:
    /// `None` too for a release the library does not hold. The sheet moves
    /// to another release through the request handle, not another query.
    pub fn subscribe_release_storage_band(
        &self,
        initial: Option<String>,
    ) -> coven::ReconfigurableLiveQuery<
        Option<String>,
        Option<ReleaseStorageBand>,
        bae_store::DbError,
    > {
        self.store
            .subscribe_reconfigurable(initial, |release_id| {
                Ok(coven::Maybe::new(release_id.clone(), |release| {
                    ViewedReleaseStorageBandParams { release: release.clone() }
                }))
            })
            .process(|_, rows| {
                let row = rows
                    .map(|(_, rows)| at_most_one::<ViewedReleaseStorageBandParams, _>(rows))
                    .transpose()?
                    .flatten();
                row.map(band_of_row).transpose()
            })
    }

    /// The storage band of the release `release_id`, read once; `None` for a
    /// release the library does not hold.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_release_storage_band(
        &self,
        release_id: &str,
    ) -> Result<Option<ReleaseStorageBand>, DbError> {
        let statement = ViewedReleaseStorageBandParams { release: release_id.to_string() };
        self.store
            .read(move |sql| statement_optional(&sql, &statement))
            .process(|row| row.map(band_of_row).transpose())
            .await
    }
}

// The storage band of the release `release`: its storage, its entry in the
// download queue and the storage actions it offers; no row for a release the
// library does not hold.
coven::read!(
    ViewedReleaseStorageBand(release: String),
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

/// Whether a phone's album page shows a transfer line for a release that has
/// files in this device's upload queue (`uploading`) and the download control
/// `download`.
fn shows_transfer_lines(uploading: bool, download: Option<&ReleaseDownloadStatus>) -> bool {
    uploading
        || matches!(
            download,
            Some(
                ReleaseDownloadStatus::Queued
                    | ReleaseDownloadStatus::Downloading
                    | ReleaseDownloadStatus::Failed { .. }
            )
        )
}

/// The band's values from its row. A value no column of the library may hold
/// fails.
fn band_of_row(row: ViewedReleaseStorageBandRow) -> Result<ReleaseStorageBand, DbError> {
    let ViewedReleaseStorageBandRow { storage, download, actions } = row;
    let download = download.as_ref().map(|queued| queued.entry()).transpose()?;
    let actions = actions.actions();
    let storage_state = storage_state(storage.stored()?, storage.pinned());
    let storage_actions = actions.offered.list();
    let download_status =
        release_download_status(storage_state, &storage_actions, download.as_ref());
    let upload = storage.upload()?.map(ReleaseUpload::from_raw);
    Ok(ReleaseStorageBand {
        shows_transfer_lines: shows_transfer_lines(upload.is_some(), download_status.as_ref()),
        download_status,
        move_to_this_device: release_move_to_this_device_status(download.as_ref()),
        upload,
        playability: ReleasePlayability::of(storage.other_device()?),
        transitioning: actions.transitioning,
        storage_state,
        storage_actions,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A phone's transfer lines show while files upload or a pin waits, runs
    /// or has failed.
    #[test]
    fn the_transfer_lines_show_only_while_something_transfers() {
        use ReleaseDownloadStatus::*;
        assert!(shows_transfer_lines(true, None));
        for pinning in [Queued, Downloading, Failed { error: "no".to_string() }] {
            assert!(shows_transfer_lines(false, Some(&pinning)));
        }
        for resting in [None, Some(&Available), Some(&Downloaded)] {
            assert!(!shows_transfer_lines(false, resting));
        }
    }
}
