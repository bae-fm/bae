//! The artist list and a person's page, read once through the queries their
//! screens follow.

use crate::*;

/// Each artist the artist list shows, with its count of albums, by name.
pub(crate) async fn listed_people(db: &Store) -> Vec<(String, i64)> {
    db.read_rows(crate::fragments::EveryArtistListingParams {})
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.listed.person_id, row.listed.album_count))
        .collect()
}

/// How many artists the artist list holds.
pub(crate) async fn person_count(db: &Store) -> u64 {
    LibraryViews::new(db.clone()).listed_artist_count().await.unwrap()
}

/// A person's page as its views first read it: the head, the albums section
/// from its top and that section's count.
pub(crate) struct PersonPageRead {
    pub head: Option<crate::person_page::PersonHead>,
    pub albums: Vec<DbAlbumAppearance>,
    pub album_count: u64,
}

/// The page of `person_id`, read through the queries the person page follows.
pub(crate) async fn person_page(db: &Store, person_id: &str) -> PersonPageRead {
    use crate::person_page::PersonSectionKind;
    let views = LibraryViews::new(db.clone());
    let head = views
        .subscribe_person_head(Some(person_id.into()))
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap();
    let albums = views
        .subscribe_person_album_window(
            person_id,
            &PersonSectionKind::Albums,
            ListWindow { from: None, limit: 100 },
        )
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
        .rows
        .into_iter()
        .map(|(album, _key)| album)
        .collect();
    let album_count = views
        .subscribe_person_album_count(person_id, &PersonSectionKind::Albums)
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap();
    PersonPageRead { head, albums, album_count }
}

/// The rows of the composer page of `person_id` from its top, as its window
/// reads them.
pub(crate) async fn composer_page_rows(db: &Store, person_id: &str) -> Vec<DbComposerDetailRow> {
    LibraryViews::new(db.clone())
        .subscribe_composer_detail_window(person_id, ListWindow { from: None, limit: 100 })
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
        .rows
        .into_iter()
        .map(|(row, _key)| row)
        .collect()
}
