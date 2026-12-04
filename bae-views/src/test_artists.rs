//! The artist list and a person's page, read once through the queries their
//! screens follow.

use crate::*;

/// The first 100 rows of the artist list under `sort`, as its window reads
/// them.
pub(crate) async fn listed_artists(
    db: &Store,
    sort: &[ArtistSortCriterion],
) -> Vec<DbArtistSummary> {
    let sort = crate::artist::artist_sort(sort);
    db.read(move |sql| crate::artist::artist_window_on(&sql, &sort, &ListWindow::top(100)))
        .await
        .unwrap()
        .rows
        .into_iter()
        .map(|(row, _key)| row)
        .collect()
}

/// How many artists the artist list holds.
pub(crate) async fn artist_count(db: &Store) -> u64 {
    let length = db.read_row(crate::artist::ArtistListLengthParams {}).await.unwrap();
    crate::list_count(length.entries).unwrap()
}

/// A person's page as its views first read it: the head, the albums section
/// from its top and that section's count.
pub(crate) struct PersonPageRead {
    pub head: Option<crate::person_page::PersonHead>,
    pub albums: Vec<DbAlbumAppearance>,
    pub album_count: u64,
}

/// The page of `artist_id`, read through the queries the person page follows.
pub(crate) async fn person_page(db: &Store, artist_id: &str) -> PersonPageRead {
    use crate::person_page::PersonSectionKind;
    let views = LibraryViews::new(db.clone());
    let head = views
        .subscribe_person_head(Some(artist_id.into()))
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap();
    let albums = views
        .subscribe_person_album_window(
            artist_id,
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
        .subscribe_person_album_count(artist_id, &PersonSectionKind::Albums)
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap();
    PersonPageRead { head, albums, album_count }
}

/// The rows of the composer page of `artist_id` from its top, as its window
/// reads them.
pub(crate) async fn composer_page_rows(db: &Store, artist_id: &str) -> Vec<DbComposerDetailRow> {
    LibraryViews::new(db.clone())
        .subscribe_composer_detail_window(artist_id, ListWindow { from: None, limit: 100 })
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
