//! The reading of the lists of a person whose page opens: a list over several
//! pages that goes on after a restart, a catalog that is down, the server a
//! list is read at, and an artist that a mirror lacks.

use super::*;
use crate::records::person_downloads::tests::{Queued, DISCOGS_ID, PERSON};
use bae_catalogs::artist_lists::{AlbumPage, AlbumSection, ListedAlbum};
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::discogs::client::Discogs;
use bae_catalogs::musicbrainz::MusicBrainz;
use bae_catalogs::providers::{CatalogSession, Providers};
use bae_catalogs::servers::AskedServers;
use bae_catalogs::wikidata::Wikidata;
use bae_util::http::Http;
use bae_util::test_host::FakeHost;
use std::sync::Mutex;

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

/// Each catalog's mirror and own service, each a host, asked at the server the
/// test picks for both, with a stored Discogs key where it says so.
#[derive(Clone)]
struct Picked {
    mirror: Arc<FakeHost>,
    /// The catalogs' own services, and Wikidata and Wikipedia.
    official: Arc<FakeHost>,
    providers: Providers,
    server: Arc<Mutex<CatalogServer>>,
    keyed: bool,
}

impl Picked {
    async fn new(server: CatalogServer, keyed: bool) -> Self {
        let mirror = Arc::new(FakeHost::start().await);
        let official = Arc::new(FakeHost::start().await);
        let http = Http::for_test()
            .serve("mirror.test", mirror.base_url())
            .serve("musicbrainz.org", official.base_url())
            .serve("api.discogs.com", official.base_url())
            .serve("www.wikidata.org", official.base_url())
            .serve("en.wikipedia.org", official.base_url());
        let providers = Providers::for_test(
            http.clone(),
            Arc::new(MusicBrainz::for_test(http.clone())),
            Arc::new(Discogs::for_test(http.clone())),
            Arc::new(Wikidata::for_test(http.clone())),
        )
        .with_test_mirrors(
            Arc::new(MusicBrainz::mirror_for_test(http.clone(), "https://mirror.test")),
            Arc::new(Discogs::mirror_for_test(http, "https://mirror.test")),
        );
        Self { mirror, official, providers, server: Arc::new(Mutex::new(server)), keyed }
    }

    fn pick(&self, server: CatalogServer) {
        *self.server.lock().unwrap() = server;
    }
}

#[async_trait::async_trait]
impl DownloadSources for Picked {
    async fn session(&self) -> Result<CatalogSession, DownloadSessionError> {
        let server = *self.server.lock().unwrap();
        let client = self
            .keyed
            .then(|| Arc::new(self.providers.discogs_client("the-key".to_string(), None)));
        let asked = AskedServers::new(Some(server), Some(server));
        Ok(CatalogSession::with_servers(client, asked, self.providers.clone()))
    }

    async fn languages(&self) -> Result<Vec<String>, DbError> {
        Ok(vec!["en".to_string()])
    }

    fn new_work(&self) -> CallWork {
        self.providers.new_work()
    }

    fn await_work(&self, by: Awaiting, works: &BTreeSet<CallWork>) {
        self.providers.await_work(by, works);
    }

    async fn musicbrainz_held_up(&self, work: CallWork, waiting: bool) {
        self.providers.musicbrainz_held_up(work, waiting).await;
    }
}

/// The first call of the person's Discogs list, and the second.
const FIRST_PAGE: &str = "/releases?sort=year&sort_order=asc&page=1&";
const SECOND_PAGE: &str = "/releases?sort=year&sort_order=asc&page=2&";

/// A page of Discogs' list of `pages` pages, with the album `number`.
fn discogs_page(pages: u32, number: u8) -> String {
    let release = serde_json::json!({
        "id": number,
        "type": "master",
        "title": format!("Title {number}"),
        "role": "Main",
    });
    let pagination = serde_json::json!({ "pages": pages, "items": pages });
    serde_json::json!({ "pagination": pagination, "releases": [release] }).to_string()
}

/// A library of one person who links a Discogs artist, whose list was saved
/// with the album `Title 0` long enough ago that opening their page reads it
/// again.
async fn saved_long_ago() -> Queued {
    let clock = Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH));
    let library = Queued::on(bae_store::TestSources::on(&(clock.clone() as coven::ClockRef))).await;
    let saved = ListedItem::Album(ListedAlbum {
        page: AlbumPage::ReleaseGroup("group-0".to_string()),
        title: "Title 0".to_string(),
        year: None,
        credit: None,
        cover_url: None,
        sections: vec![AlbumSection::Albums],
    });
    let list = ArtistList::Discogs;
    library.records.save_artist_list_for_test(list, DISCOGS_ID, vec![saved]).await.unwrap();
    clock.advance(Duration::from_secs(31 * 24 * 60 * 60));
    library
}

async fn titles(library: &Queued) -> Vec<String> {
    library.records.listed_titles_for_test(ArtistList::Discogs).await
}

/// Wait until the person's Discogs list is held for `failure`.
async fn discogs_list_held(library: &Queued, failure: ListFailure) {
    library
        .records
        .artist_lists_until_for_test(|lists| {
            lists.iter().any(|(list, _, held)| {
                *list == ArtistList::Discogs && held.as_deref() == Some(failure.key())
            })
        })
        .await;
}

#[tokio::test]
async fn a_list_held_for_a_key_is_read_once_the_mirror_is_picked() {
    let library = Queued::new().await;
    let sources = Picked::new(CatalogServer::Official, false).await;
    sources.mirror.route(FIRST_PAGE, 200, discogs_page(1, 1));
    let downloads = library.start_asking(Arc::new(sources.clone())).await;
    let page = downloads.open_person_page(PERSON);
    discogs_list_held(&library, ListFailure::NeedsKey).await;
    drop(page);

    sources.pick(CatalogServer::Mirror);
    let _page = downloads.open_person_page(PERSON);
    library.records.artist_lists_until_for_test(|lists| lists.is_empty()).await;

    assert_eq!(titles(&library).await, ["Title 1"]);
    assert_eq!(sources.official.count_containing("/releases"), 0);
    downloads.close().await;
}

/// The list and the person's data are each asked for once as the page opens,
/// and once more as it opens again.
#[tokio::test]
async fn an_artist_the_mirror_lacks_keeps_their_saved_list() {
    const ARTIST: &str = "/artists/4242";
    let library = saved_long_ago().await;
    let sources = Picked::new(CatalogServer::Mirror, false).await;
    let downloads = library.start_asking(Arc::new(sources.clone())).await;
    // The library's opening asks about the queued person.
    library.records.people_downloaded_for_test().await;
    let asked = |releases: usize, documents: usize| {
        let requests = sources.mirror.requests();
        let lists = requests.iter().filter(|target| target.contains(FIRST_PAGE)).count();
        let data = requests.iter().filter(|target| target.ends_with(ARTIST)).count();
        assert_eq!((lists, data), (releases, documents), "{requests:?}");
    };

    let page = downloads.open_person_page(PERSON);
    discogs_list_held(&library, ListFailure::NoRecord).await;
    sources.mirror.wait_for_request(ARTIST, 3).await;
    library.records.people_downloaded_for_test().await;
    asked(1, 2);
    drop(page);

    let _page = downloads.open_person_page(PERSON);
    sources.mirror.wait_for_request(ARTIST, 5).await;
    library.records.people_downloaded_for_test().await;
    downloads.close().await;

    asked(2, 3);
    assert_eq!(titles(&library).await, ["Title 0"]);
    assert_eq!(sources.official.requests(), Vec::<String>::new());
}

#[tokio::test]
async fn a_mirrors_404_on_a_later_page_reads_the_list_from_its_start() {
    let library = saved_long_ago().await;
    let sources = Picked::new(CatalogServer::Mirror, false).await;
    sources.mirror.route(FIRST_PAGE, 200, discogs_page(2, 1));
    sources.mirror.hold(FIRST_PAGE);
    let downloads = library.start_asking(Arc::new(sources.clone())).await;
    let _page = downloads.open_person_page(PERSON);
    sources.mirror.wait_for_request(FIRST_PAGE, 1).await;
    sources.mirror.let_one_through();

    // The second page is answered 404, and the first is asked again.
    sources.mirror.wait_for_request(FIRST_PAGE, 2).await;
    assert_eq!(sources.mirror.count_containing(SECOND_PAGE), 1);
    assert_eq!(titles(&library).await, ["Title 0", "Title 1"]);

    sources.mirror.reroute(FIRST_PAGE, 200, discogs_page(1, 2));
    sources.mirror.release();
    library.records.artist_lists_until_for_test(|lists| lists.is_empty()).await;
    assert_eq!(titles(&library).await, ["Title 2"]);
    downloads.close().await;
}

#[tokio::test]
async fn a_list_half_read_at_one_server_starts_again_at_the_other() {
    let library = saved_long_ago().await;
    let sources = Picked::new(CatalogServer::Mirror, true).await;
    sources.mirror.route(FIRST_PAGE, 200, discogs_page(2, 1));
    // A refusal that asking again does not change holds the list.
    sources.mirror.route(SECOND_PAGE, 400, "{}");
    sources.official.route(FIRST_PAGE, 200, discogs_page(2, 2));
    sources.official.route(SECOND_PAGE, 200, discogs_page(2, 3));
    let downloads = library.start_asking(Arc::new(sources.clone())).await;
    let page = downloads.open_person_page(PERSON);
    discogs_list_held(&library, ListFailure::Unreachable).await;
    drop(page);

    sources.pick(CatalogServer::Official);
    sources.official.hold(SECOND_PAGE);
    let _page = downloads.open_person_page(PERSON);
    sources.official.wait_for_request(SECOND_PAGE, 1).await;
    let requests = sources.official.requests();
    let pages: Vec<_> = requests.iter().filter(|target| target.contains("/releases?")).collect();
    assert!(pages[0].contains(FIRST_PAGE), "{pages:?}");
    assert_eq!(titles(&library).await, ["Title 0", "Title 1", "Title 2"]);

    sources.official.release();
    library.records.artist_lists_until_for_test(|lists| lists.is_empty()).await;
    assert_eq!(titles(&library).await, ["Title 2", "Title 3"]);
    downloads.close().await;
}

/// What Discogs' answer alone would give is kept back until MusicBrainz' mirror
/// has the artist, so that the person then takes Wikipedia's bio and
/// MusicBrainz' links.
#[tokio::test]
async fn an_artist_musicbrainz_mirror_lacks_takes_their_data_once_it_has_them() {
    let library = linked().await;
    let sources = Picked::new(CatalogServer::Mirror, false).await;
    sources.mirror.route(
        &format!("/artists/{DISCOGS_ID}/releases"),
        200,
        serde_json::json!({ "pagination": { "pages": 1, "items": 0 }, "releases": [] }).to_string(),
    );
    sources.mirror.route(
        &format!("/artists/{DISCOGS_ID}"),
        200,
        serde_json::json!({
            "id": 4242,
            "name": "Some Name",
            "profile": "Discogs says so.",
            "urls": ["https://example.test/discogs"],
        })
        .to_string(),
    );
    let downloads = library.start_asking(Arc::new(sources.clone())).await;
    library.records.people_downloaded_for_test().await;
    let texts = crate::test_fixtures::person_fills::texts_of(&library.store, PERSON).await;
    assert!(texts.is_empty(), "{texts:?}");

    sources.mirror.route(
        &format!("/ws/2/artist/{MUSICBRAINZ_ID}?inc=url-rels"),
        200,
        serde_json::json!({
            "id": MUSICBRAINZ_ID,
            "name": "Some Name",
            "relations": [
                { "type": "wikidata", "url": { "resource": "https://www.wikidata.org/wiki/Q42" } },
                { "type": "official homepage", "url": { "resource": "https://example.test/home" } },
            ],
        })
        .to_string(),
    );
    let item = serde_json::json!({
        "type": "item",
        "id": "Q42",
        "claims": {},
        "sitelinks": { "enwiki": { "site": "enwiki", "title": "Some Name", "badges": [] } },
    });
    sources.official.route(
        "Special:EntityData/Q42",
        200,
        serde_json::json!({ "entities": { "Q42": item } }).to_string(),
    );
    sources.official.route(
        "/summary/Some_Name",
        200,
        serde_json::json!({
            "title": "Some Name",
            "extract": "Wikipedia says so.",
            "content_urls": { "desktop": { "page": "https://en.wikipedia.org/wiki/Some_Name" } },
        })
        .to_string(),
    );
    let _page = downloads.open_person_page(PERSON);
    sources.official.wait_for_request("/summary/Some_Name", 1).await;
    library.records.people_downloaded_for_test().await;

    let texts = crate::test_fixtures::person_fills::texts_of(&library.store, PERSON).await;
    let [text] = texts.as_slice() else { panic!("one language: {texts:?}") };
    assert_eq!(text.bio.as_ref().map(|bio| bio.text.as_str()), Some("Wikipedia says so."));
    assert!(text.links.contains(&"https://example.test/home".to_string()), "{:?}", text.links);
    downloads.close().await;
}
