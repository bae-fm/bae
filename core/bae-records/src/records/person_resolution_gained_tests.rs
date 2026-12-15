//! Which artists a write's credits give a MusicBrainz or Discogs id they
//! lacked: the artists the write fills with their sources' data.

use super::tests::{add_person, credit, library, resolve};

/// A write that gives a library artist a catalog id it lacked is a write that
/// fills the artist, as one that creates them is.
#[tokio::test]
async fn a_credit_giving_a_library_artist_a_missing_catalog_id_fills_the_artist() {
    let (db, _tmp) = library().await;
    add_person(&db, "library-artist", "Artist Name", Some("discogs-1"), None).await;

    let resolved =
        resolve(&db, &[credit("credit", "Artist Name", Some("discogs-1"), Some("mb-1"))]).await;

    let gained: Vec<_> = resolved
        .gained_records
        .iter()
        .map(|artist| (artist.id.as_str(), artist.musicbrainz_artist_id.as_deref()))
        .collect();
    assert_eq!(gained, [("library-artist", Some("mb-1"))]);
    assert_eq!(resolved.people_to_fill().count(), 1);
}

/// A credit that adds no catalog id to the artist it names leaves the artist
/// unfilled, even where it fills in their sort name.
#[tokio::test]
async fn a_credit_giving_a_library_artist_no_new_catalog_id_fills_no_one() {
    let (db, _tmp) = library().await;
    add_person(&db, "library-artist", "Artist Name", Some("discogs-1"), Some("mb-1")).await;
    let mut named = credit("credit", "Artist Name", Some("discogs-1"), Some("mb-1"));
    named.sort_name = Some("Name, Artist".to_string());

    let resolved = resolve(&db, &[named]).await;

    assert_eq!(resolved.external_id_updates.len(), 1);
    assert!(resolved.gained_records.is_empty());
    assert_eq!(resolved.people_to_fill().count(), 0);
}

/// A merge that gives the surviving artist the other's catalog id fills them.
#[tokio::test]
async fn a_merge_giving_the_survivor_a_catalog_id_fills_the_survivor() {
    let (db, _tmp) = library().await;
    add_person(&db, "first", "Artist Name", Some("discogs-1"), None).await;
    add_person(&db, "second", "Artist Name", Some("discogs-1"), Some("mb-2")).await;

    let resolved = resolve(&db, &[credit("credit", "Artist Name", Some("discogs-1"), None)]).await;

    let gained: Vec<_> = resolved
        .gained_records
        .iter()
        .map(|artist| (artist.id.as_str(), artist.musicbrainz_artist_id.as_deref()))
        .collect();
    assert_eq!(gained, [("first", Some("mb-2"))]);
}
