//! The downloads of the queued people's data: what they store, a source that
//! is down asked again after a wait, a library closed in between, a person
//! whose page is opened, and what the downloads wait for.

use super::*;
use crate::records::person_download_activity::{
    follow_person_download_activity, PersonDownloadActivity, PersonDownloadWait,
};
use crate::records::person_download_queue::{
    mend_failing_queue_for_test, plant_failing_queue_for_test, refuse_queue_updates,
};
use crate::test_fixtures::library::RecordsFixture;
use bae_catalogs::artist_lists::ArtistList;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_catalogs::providers::{Awaiting, Providers};
use bae_catalogs::remote_image::RemoteImage;
use bae_util::content_type::ContentType;
use bae_util::http::Http;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_host::FakeHost;
use coven::Clock as _;
use tokio::sync::mpsc;

pub(crate) const PERSON: &str = "1a000000-0000-4000-8000-000000000001";
pub(crate) const DISCOGS_ID: &str = "4242";
const PICTURE: &str = "https://img.example.test/person.png";
const COMMONS_FILE: &str = "https://commons.wikimedia.org/wiki/Special:FilePath/Some_Picture.jpg";
const OTHER_PERSON: &str = "2b000000-0000-4000-8000-000000000002";
const OTHER_DISCOGS_ID: &str = "4343";
const THIRD_DISCOGS_ID: &str = "4444";
/// A picture the image host never finishes serving.
const HUNG_PICTURE: &str = "https://img.example.test/hung.png";
/// An address that serves no image.
const NO_PICTURE: &str = "https://img.example.test/no-image";
const MUSICBRAINZ_ID: &str = "7c000000-0000-4000-8000-000000000007";

/// The fakes as a session asks them, with a Discogs key, in English.
struct FakeSources {
    fakes: Arc<FakeCatalogs>,
    providers: Providers,
    /// Told each time a download asks for a session, once for each ask about
    /// a person, when the test counts them.
    asked: Option<mpsc::UnboundedSender<()>>,
}

#[async_trait::async_trait]
impl DownloadSources for FakeSources {
    async fn session(&self) -> Result<CatalogSession, DownloadSessionError> {
        if let Some(asked) = &self.asked {
            asked.send(()).expect("the test counts the asks while the downloads run");
        }
        Ok(CatalogSession::new(
            Some(Arc::new(self.fakes.discogs_client("test-discogs-token"))),
            vec![LookupCatalog::MusicBrainz, LookupCatalog::Discogs],
            self.providers.clone(),
        ))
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

/// An image host that serves a picture larger than bae stores, at
/// [`PICTURE`] and at [`COMMONS_FILE`] asked at Commons' width.
#[derive(Default)]
struct FakeImages {
    /// Told as a fetch of [`HUNG_PICTURE`] begins.
    hung: tokio::sync::Notify,
}

#[async_trait::async_trait]
impl PictureImages for FakeImages {
    async fn fetch(&self, url: &str) -> Result<Option<RemoteImage>, CategorizedError> {
        if url == HUNG_PICTURE {
            self.hung.notify_one();
            std::future::pending::<()>().await;
        }
        if url == NO_PICTURE {
            return Ok(None);
        }
        assert!(url == PICTURE || url == format!("{COMMONS_FILE}?width=960"), "{url}");
        let image = image::RgbImage::from_pixel(1200, 800, image::Rgb([90, 30, 160]));
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(image)
            .write_to(&mut bytes, image::ImageFormat::Png)
            .expect("the picture encodes");
        Ok(Some(RemoteImage { bytes: bytes.into_inner(), content_type: ContentType::Png }))
    }
}

/// A library of one person who links a Discogs artist and is queued.
pub(crate) struct Queued {
    pub(crate) store: bae_store::Store,
    pub(crate) records: Records,
    pub(crate) fakes: Arc<FakeCatalogs>,
    images: Arc<FakeImages>,
    pub(crate) clock: Arc<coven::FixedClock>,
    /// The device, whose network a test takes away.
    pub(crate) installation: coven::Coven,
    /// The library's directory.
    folder: bae_util::test_files::TestFolder,
}

impl Queued {
    pub(crate) async fn new() -> Self {
        let library = Self::of_nobody().await;
        RecordsFixture::new().artist(PERSON, "Some Name").write(&library.records).await;
        library
            .records
            .link_person_catalog_record(PERSON, LookupCatalog::Discogs, DISCOGS_ID)
            .await
            .unwrap();
        library
    }

    /// A library of nobody, so that nothing is queued.
    pub(crate) async fn of_nobody() -> Self {
        let folder = bae_util::test_files::TestFolder::new();
        let sources = bae_store::TestSources::system();
        let (installation, handle) = bae_store::test_fixtures::kept_store::blank_store_in(
            crate::test_fixtures::TEST_SCHEMA,
            folder.path(),
            &sources,
            |builder| builder,
        )
        .await;
        let store = sources.store(handle);
        let records = crate::test_fixtures::test_records(&store);
        let clock = Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH));
        let fakes = Arc::new(FakeCatalogs::offline());
        let images = Arc::new(FakeImages::default());
        Self { store, records, fakes, images, clock, installation, folder }
    }

    /// Start the downloads, as opening the library does.
    pub(crate) async fn start_downloads(&self) -> PersonDownloads {
        self.start_downloads_telling(None).await
    }

    /// [`Self::start_downloads`], with `asked` told of each ask about a person.
    #[expect(
        clippy::disallowed_methods,
        reason = "test code: it takes the runtime the test runs on"
    )]
    pub(crate) async fn start_downloads_telling(
        &self,
        asked: Option<mpsc::UnboundedSender<()>>,
    ) -> PersonDownloads {
        PersonDownloads::start(
            self.records.clone(),
            Arc::new(FakeSources {
                fakes: self.fakes.clone(),
                providers: self.fakes.providers(),
                asked,
            }),
            self.images.clone(),
            Diagnostics::noop(),
            self.clock.clone(),
            tokio::runtime::Handle::current(),
            CancellationToken::new(),
        )
        .await
        .expect("the downloads start")
    }

    /// Discogs answers the person with a bio and a picture.
    fn answer(&self) {
        self.fakes.seed_discogs_artist(
            DISCOGS_ID,
            serde_json::json!({
                "id": 4242,
                "name": "Some Name",
                "profile": "A person made up for tests.",
                "images": [{ "type": "primary", "uri": PICTURE }],
            })
            .to_string(),
        );
    }

    /// Download the queued person, whom Discogs names two members of, and
    /// give the members' ids: people the library holds with a name and a
    /// Discogs record alone, whom nothing has queued. Their lists of albums are
    /// saved, so opening one of their pages asks about their data alone.
    async fn members(&self, asked: &mut mpsc::UnboundedReceiver<()>) -> [String; 2] {
        asked_about_one(asked).await;
        self.records.people_downloaded_for_test().await;
        assert!(self.records.queued_downloads_for_test().await.is_empty());
        for id in [OTHER_DISCOGS_ID, THIRD_DISCOGS_ID] {
            let list = ArtistList::Discogs;
            self.records.save_artist_list_for_test(list, id, Vec::new()).await.unwrap();
        }
        let members = crate::test_fixtures::person_fills::members_of(&self.store, PERSON).await;
        members.try_into().expect("the person has two members")
    }

    /// Discogs answers the person with two members, and each member with a
    /// bio.
    fn answer_with_members(&self) {
        self.fakes.seed_discogs_artist(
            DISCOGS_ID,
            serde_json::json!({
                "id": 4242,
                "name": "Some Name",
                "members": [
                    { "id": 4343, "name": "Other Name", "active": true },
                    { "id": 4444, "name": "Third Name", "active": true },
                ],
            })
            .to_string(),
        );
        for (id, name) in [(OTHER_DISCOGS_ID, "Other Name"), (THIRD_DISCOGS_ID, "Third Name")] {
            self.fakes.seed_discogs_artist(id, member_document(id, name));
        }
    }

    /// Wait until the Activity panel's read of the downloads satisfies
    /// `reached`, and return it.
    async fn activity_until(
        &self,
        reached: impl Fn(&PersonDownloadActivity) -> bool,
    ) -> PersonDownloadActivity {
        let mut activity = self.store.results(follow_person_download_activity(&self.store));
        tokio::time::timeout(HANG_GUARD, async {
            loop {
                let event = activity.next().await.expect("the activity is followed");
                let read = event.expect("the activity reads");
                if reached(&read) {
                    return read;
                }
            }
        })
        .await
        .expect("the downloads reach the state")
    }

    async fn bios(&self) -> Vec<String> {
        self.bios_of(PERSON).await
    }

    async fn bios_of(&self, person: &str) -> Vec<String> {
        crate::test_fixtures::person_fills::texts_of(&self.store, person)
            .await
            .into_iter()
            .filter_map(|text| text.bio.map(|bio| bio.text))
            .collect()
    }
}

/// Discogs' document of the member `id`, with a bio.
fn member_document(id: &str, name: &str) -> String {
    serde_json::json!({
        "id": id.parse::<u32>().expect("a Discogs id is a number"),
        "name": name,
        "profile": "A member made up for tests.",
    })
    .to_string()
}

/// Wait until a download asks about a person.
pub(crate) async fn asked_about_one(asked: &mut mpsc::UnboundedReceiver<()>) {
    tokio::time::timeout(HANG_GUARD, asked.recv())
        .await
        .expect("a person is asked about")
        .expect("the downloads run");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_queued_persons_data_is_downloaded_and_stored() {
    let library = Queued::new().await;
    library.answer();

    let downloads = library.start_downloads().await;
    library.records.people_downloaded_for_test().await;

    assert_eq!(library.bios().await, ["A person made up for tests."]);
    let picture = library
        .records
        .library_image_file(PERSON, &crate::LibraryImageType::Artist)
        .await
        .unwrap()
        .expect("the person has a picture");
    let stored = library.store.read_file(&picture, &bae_util::test_files::lease()).await.unwrap();
    let stored = image::load_from_memory(&stored).expect("the stored picture decodes");
    assert_eq!((stored.width(), stored.height()), (600, 400));
    downloads.close().await;
}

/// A person Discogs has no picture of takes the one Wikimedia Commons has for
/// their Wikidata item, named by the file's own address.
#[tokio::test(flavor = "multi_thread")]
async fn a_person_without_a_discogs_picture_takes_the_one_on_commons() {
    let library = Queued::new().await;
    library.fakes.seed_discogs_artist(
        DISCOGS_ID,
        serde_json::json!({
            "id": 4242,
            "name": "Some Name",
            "urls": ["https://www.wikidata.org/wiki/Q42"],
        })
        .to_string(),
    );
    library.fakes.seed_wikidata_entity(
        "Q42",
        Some(
            serde_json::json!({ "entities": { "Q42": {
                "type": "item",
                "id": "Q42",
                "claims": { "P18": [{ "mainsnak": {
                    "snaktype": "value",
                    "property": "P18",
                    "datavalue": { "value": "Some Picture.jpg", "type": "string" },
                    "datatype": "commonsMedia",
                }, "type": "statement", "rank": "normal" }] },
                "sitelinks": {},
            } } })
            .to_string(),
        ),
    );

    let downloads = library.start_downloads().await;
    library.records.people_downloaded_for_test().await;

    assert_eq!(
        crate::test_fixtures::person_fills::picture_origins_of(&library.store, PERSON).await,
        [Some(COMMONS_FILE.to_string())]
    );
    downloads.close().await;
}

/// A source that is down keeps the person queued, and bae asks it again once
/// the wait has passed.
#[tokio::test(flavor = "multi_thread")]
async fn a_source_that_was_down_is_asked_again_after_a_wait() {
    let library = Queued::new().await;
    library.fakes.seed_discogs_artist_down(DISCOGS_ID);
    let downloads = library.start_downloads().await;
    let (_, end) = tokio::time::timeout(HANG_GUARD, library.clock.sleep_begun_after(0))
        .await
        .expect("the worker waits before it asks again");
    assert_eq!(library.records.queued_downloads_for_test().await, [PERSON]);
    assert!(library.bios().await.is_empty());
    let waiting = library.activity_until(|read| read.wait.is_some()).await;
    let at_ms = i64::try_from((end - coven::Clock::elapsed(&*library.clock)).as_millis()).unwrap()
        + epoch_ms(coven::Clock::now(&*library.clock));
    assert_eq!(
        waiting,
        PersonDownloadActivity {
            done: 0,
            total: 1,
            wait: Some(PersonDownloadWait::Retrying { at_ms }),
        }
    );

    library.answer();
    library.clock.advance(end - coven::Clock::elapsed(&*library.clock));
    library.records.people_downloaded_for_test().await;

    assert_eq!(library.bios().await, ["A person made up for tests."]);
    downloads.close().await;
}

/// A library closed while a source is down loses no person: opening it again
/// asks at once.
#[tokio::test(flavor = "multi_thread")]
async fn a_library_opened_again_downloads_the_people_still_queued() {
    let library = Queued::new().await;
    library.fakes.seed_discogs_artist_down(DISCOGS_ID);
    let downloads = library.start_downloads().await;
    tokio::time::timeout(HANG_GUARD, library.clock.sleep_begun_after(0))
        .await
        .expect("the worker waits before it asks again");
    downloads.close().await;

    library.answer();
    let downloads = library.start_downloads().await;
    library.records.people_downloaded_for_test().await;

    assert_eq!(library.bios().await, ["A person made up for tests."]);
    downloads.close().await;
}

/// The person credited on the release looked at is downloaded while the one
/// credited on the release looked at before is still being asked about.
#[tokio::test(flavor = "multi_thread")]
async fn looking_at_another_release_downloads_its_people_first() {
    let library = Queued::new().await;
    RecordsFixture::new()
        .artist(OTHER_PERSON, "Other Name")
        .album("3c000000-0000-4000-8000-000000000003", "Album Title", None, &[PERSON])
        .release("3c000000-0000-4000-8000-000000000003", "5e000000-0000-4000-8000-000000000005")
        .album("4d000000-0000-4000-8000-000000000004", "Other Title", None, &[OTHER_PERSON])
        .release("4d000000-0000-4000-8000-000000000004", "6f000000-0000-4000-8000-000000000006")
        .write(&library.records)
        .await;
    library
        .records
        .link_person_catalog_record(OTHER_PERSON, LookupCatalog::Discogs, OTHER_DISCOGS_ID)
        .await
        .unwrap();
    library.fakes.seed_discogs_artist(
        DISCOGS_ID,
        serde_json::json!({
            "id": 4242,
            "name": "Some Name",
            "images": [{ "type": "primary", "uri": HUNG_PICTURE }],
        })
        .to_string(),
    );
    library.fakes.seed_discogs_artist(
        OTHER_DISCOGS_ID,
        serde_json::json!({ "id": 4343, "name": "Other Name" }).to_string(),
    );
    let downloads = library.start_downloads().await;
    let looked_at = downloads.looking_at_release();
    looked_at.at(Some("5e000000-0000-4000-8000-000000000005"));
    tokio::time::timeout(HANG_GUARD, library.images.hung.notified())
        .await
        .expect("the first person's picture is asked for");

    looked_at.at(Some("6f000000-0000-4000-8000-000000000006"));

    let mut queue = library.store.results(library.records.follow_download_queue());
    tokio::time::timeout(HANG_GUARD, async {
        while library.records.queued_downloads_for_test().await != [PERSON] {
            queue.next().await.expect("the queue is followed").expect("the queue reads");
        }
    })
    .await
    .expect("the other person is downloaded");
    downloads.close().await;
}

/// Opening the page of a member whom the library holds by name alone downloads
/// their data, and opening it again asks nothing.
#[tokio::test(flavor = "multi_thread")]
async fn opening_a_members_page_downloads_their_data_once() {
    let library = Queued::new().await;
    library.answer_with_members();
    let (tell, mut asked) = mpsc::unbounded_channel();
    let downloads = library.start_downloads_telling(Some(tell)).await;
    let [member, other] = library.members(&mut asked).await;
    assert!(library.bios_of(&member).await.is_empty());

    let page = downloads.open_person_page(&member);
    asked_about_one(&mut asked).await;
    library.records.people_downloaded_for_test().await;
    assert_eq!(library.bios_of(&member).await, ["A member made up for tests."]);
    drop(page);

    // The other member's page, opened after the first one again, is the one
    // ask that follows: the first member is not queued again.
    let _again = downloads.open_person_page(&member);
    let _other = downloads.open_person_page(&other);
    asked_about_one(&mut asked).await;
    library.records.people_downloaded_for_test().await;
    assert_eq!(library.bios_of(&other).await, ["A member made up for tests."]);
    downloads.close().await;
    assert!(asked.try_recv().is_err(), "a person was asked about again");
}

/// A member's page opened while a source is down keeps them queued, and
/// opening it once the source answers asks at once.
#[tokio::test(flavor = "multi_thread")]
async fn a_members_page_opened_again_asks_a_source_that_was_down() {
    let library = Queued::new().await;
    library.answer_with_members();
    library.fakes.seed_discogs_artist_down(OTHER_DISCOGS_ID);
    library.fakes.seed_discogs_artist_down(THIRD_DISCOGS_ID);
    let (tell, mut asked) = mpsc::unbounded_channel();
    let downloads = library.start_downloads_telling(Some(tell)).await;
    let [member, _] = library.members(&mut asked).await;

    let page = downloads.open_person_page(&member);
    asked_about_one(&mut asked).await;
    tokio::time::timeout(HANG_GUARD, library.clock.sleep_begun_after(0))
        .await
        .expect("the worker waits before it asks again");
    assert_eq!(library.records.queued_downloads_for_test().await, [member.as_str()]);
    drop(page);

    for (id, name) in [(OTHER_DISCOGS_ID, "Other Name"), (THIRD_DISCOGS_ID, "Third Name")] {
        library.fakes.seed_discogs_artist(id, member_document(id, name));
    }
    let _page = downloads.open_person_page(&member);
    library.records.people_downloaded_for_test().await;

    assert_eq!(library.bios_of(&member).await, ["A member made up for tests."]);
    downloads.close().await;
}

/// The person whose page opens is downloaded while the one ahead of them in
/// the queue is still being asked about.
#[tokio::test(flavor = "multi_thread")]
async fn opening_a_page_downloads_that_person_first() {
    let library = Queued::new().await;
    RecordsFixture::new().artist(OTHER_PERSON, "Other Name").write(&library.records).await;
    library
        .records
        .link_person_catalog_record(OTHER_PERSON, LookupCatalog::Discogs, OTHER_DISCOGS_ID)
        .await
        .unwrap();
    library.fakes.seed_discogs_artist(
        DISCOGS_ID,
        serde_json::json!({
            "id": 4242,
            "name": "Some Name",
            "images": [{ "type": "primary", "uri": HUNG_PICTURE }],
        })
        .to_string(),
    );
    library
        .fakes
        .seed_discogs_artist(OTHER_DISCOGS_ID, member_document(OTHER_DISCOGS_ID, "Other Name"));
    let downloads = library.start_downloads().await;
    tokio::time::timeout(HANG_GUARD, library.images.hung.notified())
        .await
        .expect("the first person's picture is asked for");

    let _page = downloads.open_person_page(OTHER_PERSON);

    let mut queue = library.store.results(library.records.follow_download_queue());
    tokio::time::timeout(HANG_GUARD, async {
        while library.records.queued_downloads_for_test().await != [PERSON] {
            queue.next().await.expect("the queue is followed").expect("the queue reads");
        }
    })
    .await
    .expect("the person of the page is downloaded");
    assert_eq!(library.bios_of(OTHER_PERSON).await, ["A member made up for tests."]);
    downloads.close().await;
}

/// A member's page whose person the queue could not be given stays asked for:
/// they are queued after a wait, without the page opening again.
#[tokio::test(flavor = "multi_thread")]
async fn a_member_the_queue_could_not_take_is_queued_after_a_wait() {
    let library = Queued::new().await;
    library.answer_with_members();
    let (tell, mut asked) = mpsc::unbounded_channel();
    let downloads = library.start_downloads_telling(Some(tell)).await;
    let [member, _] = library.members(&mut asked).await;
    plant_failing_queue_for_test(library.folder.path());

    let _page = downloads.open_person_page(&member);
    let (_, end) = tokio::time::timeout(HANG_GUARD, library.clock.sleep_begun_after(0))
        .await
        .expect("the worker waits before it queues again");
    assert!(library.records.queued_downloads_for_test().await.is_empty());

    mend_failing_queue_for_test(library.folder.path());
    library.clock.advance(end - coven::Clock::elapsed(&*library.clock));
    asked_about_one(&mut asked).await;
    library.records.people_downloaded_for_test().await;

    assert_eq!(library.bios_of(&member).await, ["A member made up for tests."]);
    downloads.close().await;
}

/// A picture that is no image can never download, so its person is done.
#[tokio::test(flavor = "multi_thread")]
async fn a_person_whose_picture_is_no_image_counts_as_done() {
    let library = Queued::new().await;
    RecordsFixture::new().artist(OTHER_PERSON, "Other Name").write(&library.records).await;
    library
        .records
        .link_person_catalog_record(OTHER_PERSON, LookupCatalog::Discogs, OTHER_DISCOGS_ID)
        .await
        .unwrap();
    for (id, picture) in [(DISCOGS_ID, NO_PICTURE), (OTHER_DISCOGS_ID, HUNG_PICTURE)] {
        library.fakes.seed_discogs_artist(
            id,
            serde_json::json!({
                "id": id.parse::<u32>().unwrap(),
                "name": "Some Name",
                "images": [{ "type": "primary", "uri": picture }],
            })
            .to_string(),
        );
    }

    let downloads = library.start_downloads().await;
    let read = library.activity_until(|read| read.done > 0).await;

    assert_eq!(read, PersonDownloadActivity { done: 1, total: 2, wait: None });
    downloads.close().await;
}

/// Nobody is asked about while the device has no network, and the downloads
/// go on as soon as it has one.
#[tokio::test(flavor = "multi_thread")]
async fn the_downloads_wait_for_a_network() {
    let library = Queued::new().await;
    library.installation.lose_network();
    let downloads = library.start_downloads().await;
    let waiting = library.activity_until(|read| read.wait.is_some()).await;
    assert_eq!(
        waiting,
        PersonDownloadActivity { done: 0, total: 1, wait: Some(PersonDownloadWait::Offline) }
    );

    library.answer();
    library.installation.join_network(false);
    library.records.people_downloaded_for_test().await;

    assert_eq!(library.bios().await, ["A person made up for tests."]);
    downloads.close().await;
}

/// While MusicBrainz turns everyone away, the downloads say it is busy, until
/// it answers.
#[tokio::test(flavor = "multi_thread")]
async fn the_downloads_say_musicbrainz_is_busy_until_it_answers() {
    let artist = format!("/ws/2/artist/{MUSICBRAINZ_ID}");
    let host = FakeHost::start().await;
    host.reroute_with_headers(&artist, 503, "x-ratelimit-zone: global\r\nretry-after: 1\r\n");
    let http = Http::for_test().serve("musicbrainz.org", host.base_url());
    let mut library = Queued::new().await;
    library.fakes = Arc::new(FakeCatalogs::over(http));
    // The other person links a Discogs artist too, whose picture keeps their
    // download running once MusicBrainz has answered.
    RecordsFixture::new()
        .artist(OTHER_PERSON, "Other Name")
        .catalog_ids(OTHER_PERSON, None, Some(MUSICBRAINZ_ID))
        .write(&library.records)
        .await;
    library
        .records
        .link_person_catalog_record(OTHER_PERSON, LookupCatalog::Discogs, OTHER_DISCOGS_ID)
        .await
        .unwrap();
    library.fakes.seed_discogs_artist(
        OTHER_DISCOGS_ID,
        serde_json::json!({
            "id": 4343,
            "name": "Other Name",
            "images": [{ "type": "primary", "uri": HUNG_PICTURE }],
        })
        .to_string(),
    );
    library.answer();
    host.hold(&artist);

    let downloads = library.start_downloads().await;
    // The first refusal begins MusicBrainz's row of refusals, and the second
    // goes on with it.
    host.wait_for_request(&artist, 1).await;
    host.let_one_through();
    host.wait_for_request(&artist, 2).await;
    let waiting = library.activity_until(|read| read.wait.is_some()).await;
    assert_eq!(
        waiting,
        PersonDownloadActivity {
            done: 1,
            total: 2,
            wait: Some(PersonDownloadWait::MusicBrainzBusy),
        }
    );

    host.reroute(
        &artist,
        200,
        serde_json::json!({ "id": MUSICBRAINZ_ID, "name": "Other Name" }).to_string(),
    );
    host.release();
    assert_eq!(
        library.activity_until(|read| read.wait.is_none()).await,
        PersonDownloadActivity { done: 1, total: 2, wait: None }
    );
    downloads.close().await;
}

/// A queue that takes no wait, as on a full disk, holds the worker back on its
/// own clock instead of having it ask again at once.
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_write_of_a_wait_holds_the_downloads_back() {
    let library = Queued::new().await;
    refuse_queue_updates(library.folder.path());

    // No source is reachable, so the download stores a wait, which fails.
    let (tell, mut asked) = mpsc::unbounded_channel();
    let downloads = library.start_downloads_telling(Some(tell)).await;
    let (begun, ends) = tokio::time::timeout(HANG_GUARD, library.clock.sleep_begun_after(0))
        .await
        .expect("the worker waits");
    asked_about_one(&mut asked).await;
    assert!(asked.try_recv().is_err(), "the person was asked about again at once");

    library.clock.advance(ends - library.clock.elapsed());
    tokio::time::timeout(HANG_GUARD, library.clock.sleep_begun_after(begun))
        .await
        .expect("the worker waits again");
    asked_about_one(&mut asked).await;
    assert!(asked.try_recv().is_err(), "the person was asked about again at once");
    downloads.close().await;
}
