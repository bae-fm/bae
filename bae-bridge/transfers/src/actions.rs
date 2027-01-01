//! The calls the apps make on the transfer queues and on the releases' files.

use crate::types::{BridgeStorageFilter, BridgeStorageSort, BridgeUploadReleasesOutcome};
#[cfg(desktop)]
use crate::types::{BridgeStorageListExtension, BridgeStorageListRelease};
use crate::BridgeTransfers;
use bae_bridge_shared::BridgeError;

forward! { BridgeTransfers: save this => {
    /// Unpin the releases that still offer Unpin, every one in one write, and
    /// return them.
    fn unpin_releases(release_ids: Vec<String>) -> Vec<String> {
        Ok(this.library.transfers().unpin_releases(&release_ids).await?)
    }

    /// Move the releases that still offer Upload to the cloud, each release in
    /// its own write. The outcome names the releases that move, and each one
    /// that could not, with why.
    fn upload_releases(release_ids: Vec<String>) -> BridgeUploadReleasesOutcome {
        this.library
            .transfers()
            .upload_releases(&release_ids)
            .await
            .map(BridgeUploadReleasesOutcome::from_core)
            .map_err(BridgeError::from)
    }

    /// Enqueue releases to pin for offline. They join the serial download
    /// queue; the worker drains them one at a time. Fails, queueing none of
    /// them, when a release's storage can't be read; the deep cloud download
    /// runs on the queue worker.
    fn queue_pin_releases(release_ids: Vec<String>) -> () {
        Ok(this.library.transfers().enqueue_pins(release_ids).await?)
    }

    /// Pause or resume the download queue. In-flight downloads finish; the queue
    /// stops starting new ones until resumed.
    fn set_downloads_paused(paused: bool) -> () {
        Ok(this.library.transfers().set_downloads_paused(paused).await?)
    }

    /// Cancel a release's download — drops a queued/failed entry or aborts the
    /// in-flight one (a partial download never lands, so the release stays
    /// cloud-only).
    fn cancel_download(release_id: String) -> () {
        Ok(this.library.transfers().cancel_download(&release_id).await?)
    }

    /// Retry one release's failed download now (flips it back to queued and
    /// wakes the worker); other failed downloads stay failed.
    fn retry_download(release_id: String) -> () {
        Ok(this.library.transfers().retry_download(&release_id).await?)
    }

    /// Retry every failed download now (flips them back to queued and wakes the
    /// worker).
    fn retry_downloads() -> () {
        Ok(this.library.transfers().retry_downloads().await?)
    }
} }

forward! { BridgeTransfers: read this => {
    /// The releases the Storage Manager list under `sort`, `filter` and the
    /// `search` text shows from the release `from` to the release `to`, both
    /// included: what a Shift-click selects.
    fn storage_ids_between(
        sort: BridgeStorageSort,
        filter: BridgeStorageFilter,
        search: String,
        from: String,
        to: String,
    ) -> Vec<String> {
        this.services
            .storage_ids_between(&sort, filter, &search, &from, &to)
            .await
            .map_err(BridgeError::from)
    }

    /// Where the Storage Manager list under `sort`, `filter` and the `search`
    /// text shows the release `release_id`, counted from 0; absent when it
    /// does not show it.
    fn storage_release_position(
        sort: BridgeStorageSort,
        filter: BridgeStorageFilter,
        search: String,
        release_id: String,
    ) -> Option<u64> {
        this.services
            .storage_release_position(&sort, filter, &search, &release_id)
            .await
            .map_err(BridgeError::from)
    }

    /// Every release the Storage Manager list under `filter` and the `search`
    /// text shows: what Select All selects.
    fn storage_ids(filter: BridgeStorageFilter, search: String) -> Vec<String> {
        this.services.storage_ids(filter, &search).await.map_err(BridgeError::from)
    }
} }

#[cfg(desktop)]
forward! { BridgeTransfers: save this => {
    /// Queue the releases of a selection that still offer Move to This Device
    /// to be moved into the folder at `folder`, each in a folder of its own
    /// below it named for the release, and return them: coven downloads each
    /// release's files there, one release at a time, then one write switches
    /// the release to this device only.
    fn move_releases_to_this_device(release_ids: Vec<String>, folder: Vec<u8>) -> Vec<String> {
        let folder = bae_bridge_shared::from_app::path(folder)?;
        Ok(this.library.transfers().move_releases_to_this_device(release_ids, &folder).await?)
    }

    /// Pause or resume the export queue. The in-flight export finishes; the queue
    /// stops starting new ones until resumed.
    fn set_outputs_paused(paused: bool) -> () {
        Ok(this.library.transfers().set_outputs_paused(paused).await?)
    }

    /// Cancel a release's export — drops a queued/failed entry or aborts the
    /// in-flight one (a partial copy never lands its destination file).
    fn cancel_output(release_id: String) -> () {
        Ok(this.library.transfers().cancel_output(&release_id).await?)
    }

    /// Enqueue a verbatim release export to `target_dir`. It joins the serial
    /// output queue; the worker drains it one release at a time. The
    /// storage-summary lookup (resolving the pane row's title/size) happens here;
    /// the deep cloud read + copy runs on the queue worker.
    fn enqueue_export(release_id: String, target_dir: Vec<u8>) -> () {
        this.library
            .transfers()
            .enqueue_export(&release_id, bae_bridge_shared::from_app::path(target_dir)?)
            .await
            .map_err(BridgeError::from)
    }

    /// Enqueue a release-level save to `target_dir` under the preset named by
    /// `preset_id`. The preset is resolved and captured whole at enqueue time,
    /// so a later config edit can't change or break this queued save.
    fn enqueue_release_save(
        release_id: String,
        target_dir: Vec<u8>,
        preset_id: String,
    ) -> () {
        this.library
            .transfers()
            .enqueue_release_save(
                &release_id,
                bae_bridge_shared::from_app::path(target_dir)?,
                &preset_id,
            )
            .await
            .map_err(BridgeError::from)
    }

    /// Save one track to `output_path` under the preset named by `preset_id`
    /// (must apply to track saves). Always a constructed file — decoded, encoded
    /// to the preset codec, tagged, cover embedded — never a verbatim copy.
    fn save_track(track_id: String, output_path: Vec<u8>, preset_id: String) -> () {
        let output_path = bae_bridge_shared::from_app::path(output_path)?;
        this.library
            .transfers()
            .save_track(&track_id, &output_path, &preset_id)
            .await
            .map_err(BridgeError::from)
    }
} }

#[cfg(desktop)]
forward! { BridgeTransfers: read this => {
    /// What the file manager shows for the original of the file `file_name` of
    /// the release `release_id`: the original, or the nearest folder above it
    /// that is there; absent when this device has no such original.
    fn original_place(release_id: String, file_name: String) -> Option<Vec<u8>> {
        let place = this.services.original_place(release_id, file_name).await?;
        Ok(place.map(|place| bae_bridge_shared::from_app::path_bytes(&place)))
    }

    /// The release an arrow key picks in the Storage Manager list under
    /// `sort`, `filter` and the `search` text, moving down the list, or up it
    /// when `upward`: the next release past the last of `release_ids` going
    /// down, or past the first of them going up, and that release itself when
    /// the list shows none past it. When the list shows none of
    /// `release_ids`, the first release at or past the position `top`; absent
    /// when there is none.
    fn storage_release_beside(
        sort: BridgeStorageSort,
        filter: BridgeStorageFilter,
        search: String,
        release_ids: Vec<String>,
        top: u64,
        upward: bool,
    ) -> Option<BridgeStorageListRelease> {
        this.services
            .storage_release_beside(&sort, filter, &search, &release_ids, top, upward)
            .await
            .map_err(BridgeError::from)
    }

    /// What Shift with an arrow key changes in the Storage Manager list under
    /// `sort`, `filter` and the `search` text: `storage_release_beside`'s
    /// release; the releases from `anchor` to it, in the list's order, or it
    /// alone without an `anchor` the list shows; and the release the key
    /// leaves behind, which is the one of `release_ids` when `release_ids`
    /// holds one, the list shows it and `anchor`, and it is outside those
    /// releases. All of them come from one read. Absent when there is no
    /// release to pick.
    fn storage_extend_beside(
        sort: BridgeStorageSort,
        filter: BridgeStorageFilter,
        search: String,
        release_ids: Vec<String>,
        anchor: Option<String>,
        top: u64,
        upward: bool,
    ) -> Option<BridgeStorageListExtension> {
        this.services
            .storage_extend_beside(
                &sort,
                filter,
                &search,
                &release_ids,
                anchor.as_deref(),
                top,
                upward,
            )
            .await
            .map_err(BridgeError::from)
    }

    /// The default filename stem (no extension) a single-track "Save as…"
    /// suggests for `track_id`, rendered from the library's one filename
    /// pattern, the same in every format. Reads only the database — no audio
    /// or cover — while seeding a save panel.
    fn save_track_suggested_name(track_id: String) -> String {
        this.library
            .transfers()
            .save_track_suggested_name(&track_id)
            .await
            .map_err(BridgeError::from)
    }
} }
