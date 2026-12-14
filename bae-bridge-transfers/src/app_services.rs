//! The transfers area's calls on the open library.

mod list_reads;
mod release_queue_reads;
#[cfg(desktop)]
mod storage_inspector_reads;
mod storage_reads;

use bae_bridge_shared::fast_value_stream::{deliver_until, Writes};

#[derive(Clone)]
pub struct TransfersServices {
    library: bae_app_base::OpenLibrary,
}

impl TransfersServices {
    pub fn new(library: bae_app_base::OpenLibrary) -> Self {
        Self { library }
    }

    /// Run a stream's feed, `writes`, as the library's work, until `stop` is
    /// cancelled or the library closes.
    pub(crate) fn deliver_until(
        &self,
        stop: bae_app_base::CancellationToken,
        writes: Writes<TransfersServices>,
    ) {
        let services = self.clone();
        let diagnostics = self.library.diagnostics().clone();
        deliver_until(&self.library, diagnostics, stop, async move { writes(&services).await });
    }

    delegate_async!(transfers, set_downloads_paused => set_downloads_paused(paused: bool) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(transfers, cancel_download => cancel_download(release_id: &str) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(transfers, retry_download => retry_download(release_id: &str) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(transfers, retry_downloads => retry_downloads() -> Result<(), bae_transfers::TransferError>);
    delegate_async!(transfers, unpin_releases => unpin_releases(release_ids: &[String]) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(transfers, upload_releases => upload_releases(release_ids: &[String]) -> Result<bae_transfers::UploadReleasesOutcome, bae_transfers::TransferError>);
    delegate_async!(#[cfg(desktop)] transfers, move_releases_to_this_device => move_releases_to_this_device(release_ids: Vec<String>, folder: &std::path::Path) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(transfers, enqueue_pins => enqueue_pins(release_ids: Vec<String>) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(#[cfg(desktop)] transfers, enqueue_export => enqueue_export(release_id: &str, target_dir: std::path::PathBuf) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(#[cfg(desktop)] transfers, enqueue_release_save => enqueue_release_save(release_id: &str, target_dir: std::path::PathBuf, preset_id: &str) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(#[cfg(desktop)] transfers, save_track => save_track(track_id: &str, output_path: &std::path::Path, preset_id: &str) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(#[cfg(desktop)] transfers, save_track_suggested_name => save_track_suggested_name(track_id: &str) -> Result<String, bae_transfers::TransferError>);
    delegate_async!(#[cfg(desktop)] transfers, set_outputs_paused => set_outputs_paused(paused: bool) -> Result<(), bae_transfers::TransferError>);
    delegate_async!(#[cfg(desktop)] transfers, cancel_output => cancel_output(release_id: &str) -> Result<(), bae_transfers::TransferError>);
    delegate_sync!(transfers, watch_outbox_transfers => watch_outbox_transfers() -> bae_transfers::OutboxTransfersWatch);
    delegate_sync!(transfers, watch_upload_file_transfers => watch_upload_file_transfers() -> bae_transfers::FileTransfersWatch);
    delegate_sync!(transfers, watch_pin_file_transfers => watch_pin_file_transfers() -> bae_transfers::FileTransfersWatch);
}
