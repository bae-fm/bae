//! Album domain operations for [`LibraryManager`].

use super::*;

impl LibraryManager {
    /// Test-only. Production reads albums through the library views'
    /// album page reads (`subscribe_album_head` and its siblings), never as a
    /// bare row.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn get_album_by_id(&self, album_id: &str) -> Result<Option<DbAlbum>, LibraryError> {
        Ok(self.records.find_album_by_id(album_id).await?)
    }

    /// Test-only: delete an album as the apps' service does.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn delete_album(&self, album_id: &str) -> Result<(), LibraryError> {
        Ok(self.records.delete_requested_album(album_id).await?)
    }
}

#[cfg(test)]
#[path = "album_tests.rs"]
mod tests;
