//! What one call of each list answers, from what the catalogs answer.

use super::*;
use crate::catalog::LookupCatalog;
use crate::fake_catalogs::FakeCatalogs;
use crate::musicbrainz::DiscogsPage;
use crate::providers::CatalogSession;
use crate::rate_limiter::{CallClass, CallPriority};
use bae_types::credit_role::CreditRoleKind;
use std::sync::Arc;

const ARTIST: &str = "7c000000-0000-4000-8000-000000000007";
const DISCOGS_ARTIST: &str = "4242";
const GROUP: &str = "11111111-0000-4000-8000-000000000001";
const OTHER_GROUP: &str = "11111111-0000-4000-8000-000000000002";

fn album_in(item: &ListedItem) -> &ListedAlbum {
    match item {
        ListedItem::Album(album) => album,
        ListedItem::Work(work) => panic!("an album, not the work {}", work.id),
    }
}

fn session(fakes: &FakeCatalogs) -> CatalogSession {
    CatalogSession::new(
        Some(Arc::new(fakes.discogs_client("test-discogs-token"))),
        vec![LookupCatalog::MusicBrainz, LookupCatalog::Discogs],
        fakes.providers(),
    )
}

async fn read(fakes: &FakeCatalogs, list: ArtistList, artist: &str, from: u32) -> ListRead {
    let session = session(fakes);
    let class = CallClass::of_work(CallPriority::Background, fakes.providers().new_work());
    session.read_artist_list(list, artist, from, class).await.expect("the list answers")
}

fn group(id: &str, title: &str, date: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "title": title,
        "first-release-date": date,
        "artist-credit": [{ "name": "Some Name", "artist": { "id": ARTIST, "name": "Some Name" } }],
    })
}

/// Each page of the release-group browse says where the next starts, and the
/// last one says that none does.
#[tokio::test]
async fn the_album_browse_reads_a_page_at_a_time() {
    let fakes = FakeCatalogs::offline();
    fakes.seed_release_group_page(
        ARTIST,
        0,
        serde_json::json!({
            "release-group-count": 2,
            "release-groups": [group(GROUP, "First Title", "1990-03-01")],
        })
        .to_string(),
    );
    fakes.seed_release_group_page(
        ARTIST,
        1,
        serde_json::json!({
            "release-group-count": 2,
            "release-groups": [group(OTHER_GROUP, "Second Title", "")],
        })
        .to_string(),
    );

    let first = read(&fakes, ArtistList::MusicBrainzAlbums, ARTIST, 0).await;
    assert_eq!(first.next, ListNext::From(1));
    assert_eq!(first.entries, ListEntries { total: 2, fetched: 1 });
    let album = album_in(&first.items[0]);
    assert_eq!(
        (&album.page, album.year),
        (&AlbumPage::ReleaseGroup(GROUP.to_string()), Some(1990))
    );
    assert_eq!(album.credit.as_deref(), Some("Some Name"));
    assert_eq!(album.sections, [AlbumSection::Albums]);
    assert!(album.cover_url.as_deref().is_some_and(|url| url.contains(GROUP)));

    let second = read(&fakes, ArtistList::MusicBrainzAlbums, ARTIST, 1).await;
    assert_eq!(second.next, ListNext::Done);
    assert_eq!(second.entries, ListEntries { total: 2, fetched: 2 });
    assert_eq!(album_in(&second.items[0]).year, None);
}

/// A later page the catalog no longer has starts the list over, and one with
/// no entry before the count is no end of the list.
#[tokio::test]
async fn a_list_is_not_ended_short_of_its_count() {
    let fakes = FakeCatalogs::offline();
    fakes.seed_release_group_page(
        ARTIST,
        5,
        serde_json::json!({ "release-group-count": 9, "release-groups": [] }).to_string(),
    );
    let session = session(&fakes);
    let class = CallClass::of_work(CallPriority::Background, fakes.providers().new_work());
    let read = session.read_artist_list(ArtistList::MusicBrainzAlbums, ARTIST, 5, class).await;
    assert!(read.is_err(), "{read:?}");
}

/// The works list keeps the works the artist holds a writing role on, with
/// their writers and the work each is a part of.
#[tokio::test]
async fn the_works_list_keeps_what_the_artist_wrote() {
    let fakes = FakeCatalogs::offline();
    let writer = |kind: &str, id: &str, name: &str| {
        serde_json::json!({
            "type": kind,
            "direction": "backward",
            "artist": { "id": id, "name": name },
        })
    };
    fakes.seed_work_page(
        ARTIST,
        0,
        serde_json::json!({
            "work-count": 3,
            "works": [
                {
                    "id": "w1",
                    "title": "Written Work",
                    "relations": [
                        writer("composer", ARTIST, "Some Name"),
                        writer("lyricist", "other-artist", "Other Name"),
                    ],
                },
                {
                    "id": "w2",
                    "title": "Its Part",
                    "relations": [
                        writer("composer", ARTIST, "Some Name"),
                        {
                            "type": "parts",
                            "direction": "backward",
                            "work": { "id": "w1", "title": "Written Work" },
                        },
                    ],
                },
                {
                    "id": "w3",
                    "title": "Someone Else's",
                    "relations": [
                        writer("composer", "other-artist", "Other Name"),
                        writer("dedication", ARTIST, "Some Name"),
                    ],
                },
            ],
        })
        .to_string(),
    );

    let read = read(&fakes, ArtistList::MusicBrainzWorks, ARTIST, 0).await;
    assert_eq!(read.next, ListNext::Done);
    let listed: Vec<_> = read
        .items
        .iter()
        .map(|item| match item {
            ListedItem::Work(work) => {
                (work.id.as_str(), work.credit.as_deref(), work.part_of.as_deref())
            }
            ListedItem::Album(album) => panic!("a work, not the album {}", album.title),
        })
        .collect();
    assert_eq!(
        listed,
        [("w1", Some("Some Name, Other Name"), None), ("w2", Some("Some Name"), Some("w1"))]
    );
}

/// A relationship to a release group is an item at once, and one to a release
/// or a recording waits to be resolved; a writing role is none of them.
#[tokio::test]
async fn the_roles_list_names_what_is_still_to_resolve() {
    let fakes = FakeCatalogs::offline();
    fakes.seed_role_relations(
        ARTIST,
        serde_json::json!({
            "id": ARTIST,
            "relations": [
                { "type": "producer", "release_group": group(GROUP, "First Title", "1990") },
                { "type": "producer", "release": { "id": "r1" } },
                { "type": "producer", "recording": { "id": "c1" } },
                { "type": "composer", "work": { "id": "w1", "title": "Written Work" } },
            ],
        })
        .to_string(),
    );

    let read = read(&fakes, ArtistList::MusicBrainzRoles, ARTIST, 0).await;
    let producer = CreditRole::Kind(CreditRoleKind::Producer);
    // The release and the recording left to resolve are the list's entries.
    assert_eq!(read.entries, ListEntries { total: 2, fetched: 0 });
    assert_eq!(read.items.len(), 1);
    assert_eq!(album_in(&read.items[0]).sections, [AlbumSection::Role(producer.clone())]);
    assert_eq!(
        read.unresolved,
        [
            UnresolvedRole {
                kind: RoleTargetKind::Release,
                id: "r1".to_string(),
                role: producer.clone()
            },
            UnresolvedRole {
                kind: RoleTargetKind::Recording,
                id: "c1".to_string(),
                role: producer
            },
        ]
    );
}

/// A recording's album is that of its earliest official release that is no
/// compilation.
#[tokio::test]
async fn a_recording_is_on_its_first_album() {
    let fakes = FakeCatalogs::offline();
    let release = |id: &str, date: &str, group: &str, secondary: &[&str]| {
        serde_json::json!({
            "id": id,
            "status": "Official",
            "date": date,
            "release-group": {
                "id": group,
                "title": format!("Title of {group}"),
                "secondary-types": secondary,
            },
        })
    };
    let ids = vec!["c1".to_string()];
    fakes.seed_recordings_by_id(
        &ids,
        serde_json::json!({
            "recordings": [{
                "id": "c1",
                "artist-credit": [{ "name": "Some Name" }],
                "releases": [
                    release("r1", "1985", OTHER_GROUP, &["Compilation"]),
                    release("r2", "1991", GROUP, &[]),
                ],
            }],
        })
        .to_string(),
    );

    let session = session(&fakes);
    let class = CallClass::of_work(CallPriority::Background, fakes.providers().new_work());
    let producer = CreditRole::Kind(CreditRoleKind::Producer);
    let targets = BTreeMap::from([("c1".to_string(), vec![producer.clone()])]);
    let items = session
        .resolve_roles(RoleTargetKind::Recording, &targets, class)
        .await
        .expect("the recordings resolve");
    assert_eq!(items.len(), 1);
    let album = album_in(&items[0]);
    assert_eq!((album.page.key().as_str(), album.year), (GROUP, Some(1991)));
    assert_eq!(album.credit.as_deref(), Some("Some Name"));
    assert_eq!(album.sections, [AlbumSection::Role(producer)]);
}

/// A release that MusicBrainz' search doesn't answer is looked up by itself.
#[tokio::test]
async fn a_release_a_search_misses_is_looked_up() {
    let fakes = FakeCatalogs::offline();
    let ids = vec!["r1".to_string()];
    fakes.seed_releases_by_id(&ids, serde_json::json!({ "releases": [] }).to_string());
    fakes.seed_listed_release(
        "r1",
        serde_json::json!({
            "id": "r1",
            "date": "1990",
            "release-group": { "id": GROUP, "title": "First Title" },
        })
        .to_string(),
    );

    let session = session(&fakes);
    let class = CallClass::of_work(CallPriority::Background, fakes.providers().new_work());
    let producer = CreditRole::Kind(CreditRoleKind::Producer);
    let targets = BTreeMap::from([("r1".to_string(), vec![producer])]);
    let items = session
        .resolve_roles(RoleTargetKind::Release, &targets, class)
        .await
        .expect("the release resolves");
    assert_eq!(album_in(&items[0]).page.key(), GROUP);
}

/// Discogs lists the artist's own albums and their roles on others, and a
/// master takes the release group that links it, which makes it one with
/// MusicBrainz's row of the album. A master that none links stays its own.
#[tokio::test]
async fn a_discogs_master_takes_the_release_group_that_links_it() {
    let fakes = FakeCatalogs::offline();
    let entry = |id: u64, kind: &str, role: &str, title: &str| {
        serde_json::json!({
            "id": id,
            "type": kind,
            "role": role,
            "title": title,
            "year": 1990,
            "artist": "Some Name (2)",
        })
    };
    fakes.seed_discogs_artist_releases(
        DISCOGS_ARTIST,
        1,
        serde_json::json!({
            "pagination": { "pages": 2, "items": 104 },
            "releases": [
                entry(10, "master", "Main", "Linked Title"),
                entry(11, "master", "Main", "Unlinked Title"),
                entry(12, "release", "Producer", "Produced Title"),
                entry(13, "release", "TrackAppearance", "Appeared Title"),
            ],
        })
        .to_string(),
    );
    fakes.seed_discogs_page_lookup(&[
        (DiscogsPage::Master("10".to_string()), Some(GROUP)),
        (DiscogsPage::Master("11".to_string()), None),
        (DiscogsPage::Release("12".to_string()), Some("r12")),
    ]);
    fakes.seed_releases_by_id(
        &["r12".to_string()],
        serde_json::json!({
            "releases": [{ "id": "r12", "release-group": { "id": OTHER_GROUP, "title": "T" } }],
        })
        .to_string(),
    );

    let read = read(&fakes, ArtistList::Discogs, DISCOGS_ARTIST, 0).await;
    assert_eq!(read.next, ListNext::From(2));
    // Each entry of the page counts, also the appearance that is no item.
    assert_eq!(read.entries, ListEntries { total: 104, fetched: 4 });
    let listed: Vec<_> = read
        .items
        .iter()
        .map(album_in)
        .map(|album| {
            let group = album.page.release_group().map(str::to_string);
            (album.page.key(), group, album.sections.clone())
        })
        .collect();
    assert_eq!(
        listed,
        [
            ("master:10".to_string(), Some(GROUP.to_string()), vec![AlbumSection::Albums]),
            ("master:11".to_string(), None, vec![AlbumSection::Albums]),
            (
                "release:12".to_string(),
                Some(OTHER_GROUP.to_string()),
                vec![AlbumSection::Role(CreditRole::Kind(CreditRoleKind::Producer))]
            ),
        ]
    );
    assert_eq!(album_in(&read.items[0]).credit.as_deref(), Some("Some Name"));
}

/// A master that the release groups of two albums link is neither's.
#[tokio::test]
async fn a_master_that_two_albums_link_stays_its_own() {
    let fakes = FakeCatalogs::offline();
    fakes.seed_discogs_artist_releases(
        DISCOGS_ARTIST,
        1,
        serde_json::json!({
            "pagination": { "pages": 1, "items": 1 },
            "releases": [{ "id": 10, "type": "master", "role": "Main", "title": "Title" }],
        })
        .to_string(),
    );
    fakes.seed_discogs_page_links(&DiscogsPage::Master("10".to_string()), &[GROUP, OTHER_GROUP]);

    let read = read(&fakes, ArtistList::Discogs, DISCOGS_ARTIST, 0).await;
    assert_eq!(album_in(&read.items[0]).page.release_group(), None);
}
