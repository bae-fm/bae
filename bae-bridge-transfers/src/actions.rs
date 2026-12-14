//! The calls the apps make on the transfer queues and on the releases' files.

use crate::types::{BridgeStorageFilter, BridgeStorageSort, BridgeUploadReleasesOutcome};
use crate::BridgeTransfers;
use bae_bridge_shared::BridgeError;

forward! { BridgeTransfers: async this => {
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

    /// Every release the Storage Manager list under `filter` and the `search`
    /// text shows: what Select All selects.
    fn storage_ids(filter: BridgeStorageFilter, search: String) -> Vec<String> {
        this.services.storage_ids(filter, &search).await.map_err(BridgeError::from)
    }

    /// Unpin the releases, every one in one write.
    fn unpin_releases(release_ids: Vec<String>) -> () {
        Ok(this.services.unpin_releases(&release_ids).await?)
    }

    /// Move the releases to the cloud, each release in its own write. The
    /// outcome names each release that did not move, with why.
    fn upload_releases(release_ids: Vec<String>) -> BridgeUploadReleasesOutcome {
        this.services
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
        Ok(this.services.enqueue_pins(release_ids).await?)
    }

    /// Pause or resume the download queue. In-flight downloads finish; the queue
    /// stops starting new ones until resumed.
    fn set_downloads_paused(paused: bool) -> () {
        Ok(this.services.set_downloads_paused(paused).await?)
    }

    /// Cancel a release's download — drops a queued/failed entry or aborts the
    /// in-flight one (a partial download never lands, so the release stays
    /// cloud-only).
    fn cancel_download(release_id: String) -> () {
        Ok(this.services.cancel_download(&release_id).await?)
    }

    /// Retry one release's failed download now (flips it back to queued and
    /// wakes the worker); other failed downloads stay failed.
    fn retry_download(release_id: String) -> () {
        Ok(this.services.retry_download(&release_id).await?)
    }

    /// Retry every failed download now (flips them back to queued and wakes the
    /// worker).
    fn retry_downloads() -> () {
        Ok(this.services.retry_downloads().await?)
    }

    /// Whether the person paused uploads, as it stands now.
    fn get_uploads_paused() -> bool {
        Ok(this.services.is_sync_paused().await?)
    }

    /// Retry failed uploads now: drain coven's upload queue immediately instead
    /// of waiting for the next sync cycle.
    fn retry_outbox() -> () {
        this.services
            .retry_outbox_now()
            .await
            .map_err(BridgeError::from)
    }

    /// Cancel whatever transition a release is mid-flight — a pin (download), a
    /// remote upload, or an audio detachment — leaving it in its prior state. The UI
    /// calls this from the storage row and the queue pane without knowing which
    /// is running; a no-op if nothing is in progress.
    fn cancel_release_transition(release_id: String) -> () {
        this.services
            .cancel_release_transition(&release_id)
            .await
            .map_err(BridgeError::from)
    }

    /// Set coven's persistent upload pause state. New files remain queued
    /// while paused; metadata sync continues.
    fn set_sync_paused(paused: bool) -> () {
        this.services.set_sync_paused(paused).await?;
        Ok(())
    }

    /// Have uploads and downloads of release files wait on a metered network,
    /// or move on any. Saved by coven, so it lasts across restarts.
    fn set_unmetered_only(unmetered_only: bool) -> () {
        this.services.set_unmetered_only(unmetered_only).await?;
        Ok(())
    }
} }

#[cfg(desktop)]
forward! { BridgeTransfers: async this => {
    /// Queue the uploaded releases of a selection to be moved to this device into
    /// the folder at `folder`, each in a folder of its own below it named
    /// for the release: coven downloads each release's files there, one
    /// release at a time, then one write switches the release to this
    /// device only.
    fn move_releases_to_this_device(release_ids: Vec<String>, folder: Vec<u8>) -> () {
        let folder = bae_bridge_shared::from_app::path(folder)?;
        Ok(this.services.move_releases_to_this_device(release_ids, &folder).await?)
    }

    /// Pause or resume the export queue. The in-flight export finishes; the queue
    /// stops starting new ones until resumed.
    fn set_outputs_paused(paused: bool) -> () {
        Ok(this.services.set_outputs_paused(paused).await?)
    }

    /// Cancel a release's export — drops a queued/failed entry or aborts the
    /// in-flight one (a partial copy never lands its destination file).
    fn cancel_output(release_id: String) -> () {
        Ok(this.services.cancel_output(&release_id).await?)
    }

    /// Enqueue a verbatim release export to `target_dir`. It joins the serial
    /// output queue; the worker drains it one release at a time. The
    /// storage-summary lookup (resolving the pane row's title/size) happens here;
    /// the deep cloud read + copy runs on the queue worker.
    fn enqueue_export(release_id: String, target_dir: Vec<u8>) -> () {
        this.services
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
        this.services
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
        this.services
            .save_track(&track_id, &output_path, &preset_id)
            .await
            .map_err(BridgeError::from)
    }

    /// The default filename stem (no extension) a single-track "Save as…"
    /// suggests for `track_id`, rendered from the library's one filename
    /// pattern, the same in every format. Reads only the database — no audio
    /// or cover — while seeding a save panel.
    fn save_track_suggested_name(track_id: String) -> String {
        this.services
            .save_track_suggested_name(&track_id)
            .await
            .map_err(BridgeError::from)
    }
} }
