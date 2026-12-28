//! The reading of the lists of a person whose page opens: a list over several
//! pages that goes on after a restart, and a catalog that is down.

use super::*;
use crate::records::person_downloads::tests::{Queued, DISCOGS_ID, PERSON};
use bae_catalogs::catalog::LookupCatalog;

const MUSICBRAINZ_ID: &str = "7c000000-0000-4000-8000-000000000007";

/// A library of one person who links a Discogs and a MusicBrainz artist, whose
/// MusicBrainz works and roles are empty.
async fn linked() -> Queued {
    let library = Queued::new().await;
    library
        .records
        .link_person_catalog_record(PERSON, LookupCatalog::MusicBrainz, MUSICBRAINZ_ID)
        .await
        .unwrap();
    library.fakes.seed_musicbrainz_artist_absent(MUSICBRAINZ_ID);
    library.fakes.seed_work_page(
        MUSICBRAINZ_ID,
        0,
        serde_json::json!({ "work-count": 0, "works": [] }).to_string(),
    );
    library
        .fakes
        .seed_role_relations(MUSICBRAINZ_ID, serde_json::json!({ "relations": [] }).to_string());
    library
}

/// Page `offset` of the two pages of the release-group browse, with the album
/// `number`.
fn seed_album_page(library: &Queued, offset: usize, number: u8) {
    let group = serde_json::json!({
        "id": format!("11111111-0000-4000-8000-00000000000{number}"),
        "title": format!("Title {number}"),
        "first-release-date": "1990",
    });
    library.fakes.seed_release_group_page(
        MUSICBRAINZ_ID,
        offset,
        serde_json::json!({ "release-group-count": 2, "release-groups": [group] }).to_string(),
    );
}

fn seed_discogs_releases(library: &Queued) {
    library.fakes.seed_discogs_artist_releases(
        DISCOGS_ID,
        1,
        serde_json::json!({ "pagination": { "pages": 1, "items": 0 }, "releases": [] }).to_string(),
    );
}

#[tokio::test]
async fn a_list_goes_on_from_where_it_stopped_after_a_restart() {
    let library = linked().await;
    seed_discogs_releases(&library);
    seed_album_page(&library, 0, 1);

    let downloads = library.start_downloads().await;
    let page = downloads.open_person_page(PERSON);
    library
        .records
        .artist_lists_until_for_test(|lists| {
            lists.iter().any(|(list, from, failure)| {
                *list == ArtistList::MusicBrainzAlbums && *from == 1 && failure.is_some()
            })
        })
        .await;
    assert_eq!(
        library.records.listed_titles_for_test(ArtistList::MusicBrainzAlbums).await,
        ["Title 1"]
    );
    drop(page);
    downloads.close().await;

    seed_album_page(&library, 1, 2);
    let downloads = library.start_downloads().await;
    library.records.artist_lists_until_for_test(|lists| lists.is_empty()).await;
    assert_eq!(
        library.records.listed_titles_for_test(ArtistList::MusicBrainzAlbums).await,
        ["Title 1", "Title 2"]
    );
    downloads.close().await;
}

#[tokio::test]
async fn a_catalog_that_is_down_is_asked_again_after_a_wait() {
    let library = linked().await;
    seed_album_page(&library, 0, 1);
    seed_album_page(&library, 1, 2);

    let downloads = library.start_downloads().await;
    let _page = downloads.open_person_page(PERSON);
    library
        .records
        .artist_lists_until_for_test(|lists| matches!(lists, [(ArtistList::Discogs, _, Some(_))]))
        .await;

    seed_discogs_releases(&library);
    library.clock.advance(RETRY_AT_MOST);
    library.records.artist_lists_until_for_test(|lists| lists.is_empty()).await;
    downloads.close().await;
}

/// A wait longer than the first retry of any call.
const RETRY_AT_MOST: Duration = Duration::from_secs(60 * 60);
