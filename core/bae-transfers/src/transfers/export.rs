//! The verbatim export arm: reproducing an imported release's file set
//! byte-for-byte. The output queue, staging, marker, and replace logic live in
//! [`super::output`]; the save (rendered-output) arm in [`super::save`].

use super::output::output_percent;
use super::*;
use bae_records::DbFile;
use tracing::info;

impl Transfers {
    /// Copy a release's files verbatim into the staging directory — the Export
    /// arm of `export_release_to_dir`. Updates the queue's per-release percent
    /// (by file index) and re-emits the snapshot after each file.
    pub(super) async fn copy_release_files_to_staging(
        &self,
        release_id: &str,
        folder: &str,
        staging_dir: &std::path::Path,
    ) -> Result<(), TransferError> {
        let files = self.records.get_files_for_release(release_id).await?;
        info!(
            release_id,
            folder,
            file_count = files.len(),
            kind = "export",
            "Writing release output"
        );
        let total = files.len();
        // The export holds one place and opens each file's stream in it after
        // the one before closes.
        let lease = bae_store::lease_one(&self.files).await;
        for (index, file) in files.iter().enumerate() {
            self.export_one_file(file, staging_dir, &lease).await?;
            self.set_output_progress(release_id, output_percent(index + 1, total));
        }
        Ok(())
    }

    /// Copy one release file's verbatim bytes to the path its name in the
    /// release gives below `staging_dir`, each name written as coven writes it
    /// (see [`bae_records::stored_name`]). The name may name a subfolder
    /// (e.g. `CD1/CDImage.ape`), so its parent is created first. No per-file
    /// temp is needed: the whole staging directory is the atomic unit, renamed
    /// into place only once every file is written.
    ///
    /// The file is created new, never over one already there
    /// ([`super::output_file::create_new_file`]).
    ///
    /// The bytes stream a window at a time from coven's stream over the file
    /// (the user's own file, the local store, the cache, or the cloud), so a
    /// file of any size costs one window of memory; each write runs on a
    /// blocking thread.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: writes into the folder the person chose, which coven does not own"
    )]
    async fn export_one_file(
        &self,
        file: &DbFile,
        staging_dir: &std::path::Path,
        lease: &coven::FileLease,
    ) -> Result<(), TransferError> {
        let relative = bae_records::stored_name::file_path(&file.original_filename).local_path();
        let stream = bae_store::ReleaseFileSource::open(&self.records, file.file, lease).await?;
        let size = stream.plaintext_size();

        let file_path = staging_dir.join(&relative);
        let file_id = file.id.clone();
        let mut output = self
            .diagnostics
            .blocking("create an exported file", move || -> Result<std::fs::File, TransferError> {
                if let Some(parent) = file_path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                use super::output_file::{create_new_file, CreateFileError};
                match create_new_file(&file_path, &relative, &format!("file {file_id}")) {
                    Ok(output) => Ok(output),
                    Err(clash @ CreateFileError::Clash { .. }) => {
                        Err(TransferError::Export(clash.to_string()))
                    }
                    Err(CreateFileError::Io(error)) => Err(error.into()),
                }
            })
            .await??;
        let mut offset = 0;
        while offset < size {
            let len = EXPORT_WINDOW.min(size - offset);
            let window = stream.read_at(offset, len).await.map_err(bae_store::DbError::from)?;
            output = self
                .diagnostics
                .blocking("write an exported file", move || {
                    std::io::Write::write_all(&mut output, &window).map(|()| output)
                })
                .await??;
            offset += len;
        }
        self.diagnostics.blocking("sync an exported file", move || output.sync_all()).await??;
        Ok(())
    }
}

/// How much of a file an export holds in memory at once.
const EXPORT_WINDOW: u64 = 4 * 1024 * 1024;
