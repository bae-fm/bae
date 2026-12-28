//! The page of an album the library lacks: what the lists say before bae reads it, and the
//! release it keeps once it has.

use super::subscribe_lacked_album;
use crate::types::{BridgeCreditsSection, BridgeLackedAlbum, BridgeLackedAlbumContent};
use bae_bridge_shared::BridgeWorkPage;
use bae_catalogs::artist_lists::{AlbumPage, AlbumSection, ArtistList, ListedAlbum, ListedItem};
use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_catalogs::listed_albums::ListedAlbumKey;
use bae_catalogs::providers::CatalogSession;
use bae_catalogs::rate_limiter::{CallClass, CallPriority};
use bae_catalogs::records::{MetadataRef, ReleaseRecord};
use bae_records::test_fixtures::library::RecordsFixture;
use bae_store::test_fixtures::temp_db;

const GROUP: &str = "0c4a9f9c-1111-4222-8333-944455556666";
const RELEASE: &str = "0c4a9f9c-7777-4222-8333-944455556666";

async fn next(
    live: &mut coven::ReconfigurableLiveQuery<
        Option<String>,
        Option<BridgeLackedAlbum>,
        bae_store::DbError,
    >,
) -> Option<BridgeLackedAlbum> {
    live.next_inline().await.expect("the query stays open").result.expect("the query reads")
}

/// A kept page has the release's tracks, and its works with their tracks.
#[tokio::test]
async fn a_kept_page_has_the_releases_tracks_and_works() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let fakes = FakeCatalogs::offline();
    let mut document = bae_catalogs::test_releases::mb_release_with_works(
        RELEASE,
        "lacked",
        &["Track One", "Track Two"],
        &[1_000, 2_000],
    );
    document["release-group"] = serde_json::json!({ "id": GROUP, "title": "Album Title" });
    // The first track's work has a writer, and the second's has none.
    document["media"][0]["tracks"][0]["recording"]["relations"][1]["work"]["relations"] = serde_json::json!([{
        "target-type": "artist",
        "type": "composer",
        "artist": { "id": "lacked-writer", "name": "Writer Name" },
    }]);
    fakes.seed_musicbrainz_release(RELEASE, document.to_string());
    let releases = serde_json::json!({
        "release-count": 1,
        "releases": [{ "id": RELEASE, "status": "Official" }],
    });
    fakes.seed_group_releases(GROUP, 0, releases.to_string());
    let session = CatalogSession::new(None, vec![LookupCatalog::MusicBrainz], fakes.providers());
    let class = CallClass::of_work(CallPriority::Background, fakes.providers().new_work());
    let release = session
        .read_listed_album(&ListedAlbumKey::of(GROUP), class)
        .await
        .expect("the release answers");
    let mut live = subscribe_lacked_album(&db);
    live.requests().set(Some(GROUP.to_string())).unwrap();
    assert_eq!(next(&mut live).await, None, "nothing lists the album yet");

    records.save_lacked_album(GROUP, release).await.unwrap();

    let page = next(&mut live).await.expect("the page is kept");
    assert_eq!(page.title, "Album Title");
    let BridgeLackedAlbumContent::Kept { album } = page.content else {
        panic!("a kept page: {:?}", page.content);
    };
    let [group] = album.track_groups.as_slice() else {
        panic!("one medium: {:?}", album.track_groups);
    };
    assert_eq!((&group.heading, group.second_column_start), (&None, None));
    let titles: Vec<_> = group.tracks.iter().map(|track| track.title.as_str()).collect();
    assert_eq!(titles, ["Track One", "Track Two"]);
    assert_eq!(album.artist_line.names.len(), 1);
    let works = album.sections.iter().find_map(|section| match section {
        BridgeCreditsSection::Works { works, .. } => Some(works),
        _ => None,
    });
    assert_eq!(works.map(Vec::len), Some(2));
    let writers: Vec<Option<Vec<&str>>> = works
        .into_iter()
        .flatten()
        .map(|work| {
            let line = work.composers.as_ref()?;
            Some(line.people.iter().map(|person| person.name.as_str()).collect())
        })
        .collect();
    assert_eq!(writers, [Some(vec!["Writer Name"]), None]);
    // The library holds neither work, so each row opens the page of a lacked one.
    for work in works.into_iter().flatten() {
        assert_eq!(work.page, BridgeWorkPage::Lacked { work_key: work.work_id.clone() });
    }
}

/// An album that the library gains while its page is open says which album it holds.
#[tokio::test]
async fn a_page_says_which_album_the_library_has_gained_of_it() {
    const ARTIST: &str = "7c000000-0000-4000-8000-000000000007";
    const PERSON: &str = "0a1b2c3d-0001-4000-8000-000000000001";
    const ALBUM: &str = "0a1b2c3d-0002-4000-8000-000000000001";
    const HELD_RELEASE: &str = "0a1b2c3d-0003-4000-8000-000000000001";
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let listed = ListedItem::Album(ListedAlbum {
        page: AlbumPage::ReleaseGroup(GROUP.to_string()),
        title: "Album Title".to_string(),
        credit: None,
        year: None,
        cover_url: None,
        sections: vec![AlbumSection::Albums],
    });
    records
        .save_artist_list_for_test(ArtistList::MusicBrainzAlbums, ARTIST, vec![listed])
        .await
        .unwrap();
    let mut live = subscribe_lacked_album(&db);
    live.requests().set(Some(GROUP.to_string())).unwrap();
    assert_eq!(next(&mut live).await.expect("the lists name it").held_album_id, None);

    RecordsFixture::new()
        .artist(PERSON, "Artist Name")
        .album(ALBUM, "Album Title", None, &[PERSON])
        .release(ALBUM, HELD_RELEASE)
        .write(&records)
        .await;
    let group = MetadataRef::new(Catalog::MusicBrainz, GROUP).expect("a MusicBrainz id");
    records.insert_release_records(HELD_RELEASE, &[ReleaseRecord::album(&group)]).await.unwrap();

    let page = next(&mut live).await.expect("the lists name it");
    assert_eq!(page.held_album_id.as_deref(), Some(ALBUM));
}
