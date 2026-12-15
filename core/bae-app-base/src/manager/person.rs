//! Artist domain operations for [`LibraryManager`].

use super::*;

impl LibraryManager {
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_person(&self, artist: &DbPerson) -> Result<(), LibraryError> {
        self.records.insert_person(artist).await?;
        Ok(())
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub async fn get_people_for_album(
        &self,
        album_id: &str,
    ) -> Result<Vec<bae_records::credits::LibraryCredit>, LibraryError> {
        Ok(self.records.get_people_for_album(album_id).await?)
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub async fn get_person_by_id(
        &self,
        person_id: &str,
    ) -> Result<Option<DbPerson>, LibraryError> {
        Ok(self.records.find_person_by_id(person_id).await?)
    }

    /// Resolve `people` as credits and write the new and filled-in rows, in
    /// one transaction, returning the artist each resolved to. The artist rule
    /// every import and edit commits by, for tests that need library artists
    /// without writing a release.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_or_create_people(
        &self,
        artists: &[DbPerson],
    ) -> Result<Vec<String>, LibraryError> {
        Ok(self.records.find_or_create_people(artists).await?)
    }
}

#[cfg(test)]
#[path = "person_tests.rs"]
mod tests;
