//! Readers for a release file: the coven file its row references, read
//! through coven from wherever coven has it.
use super::*;

impl Records {
    /// The library's release files, which a reader of their bytes opens
    /// streams of and asks which other device holds one.
    pub fn release_files(&self) -> bae_store::ReleaseFiles {
        self.store.release_files()
    }

    /// The bytes of the release file whose row references the coven file
    /// `file`, read in one place of `lease`.
    pub async fn read_release_file(
        &self,
        file: coven::FileId,
        lease: &coven::FileLease,
    ) -> Result<Vec<u8>, DbError> {
        let stream = self.release_files().open(file, lease).await?;
        Ok(stream.read_at(0, stream.plaintext_size()).await?)
    }
}
