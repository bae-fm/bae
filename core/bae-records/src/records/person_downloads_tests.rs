//! The downloads of the queued people's data: what they store, a source that
//! is down asked again after a wait, a library closed in between, and a
//! person whose page is opened.

use super::*;
use crate::records::person_download_queue::{
    mend_failing_queue_for_test, plant_failing_queue_for_test,
};
use crate::test_fixtures::library::RecordsFixture;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_catalogs::providers::{Awaiting, Providers};
use bae_catalogs::remote_image::RemoteImage;
use bae_util::content_type::ContentType;
use bae_util::test_channels::HANG_GUARD;
use tokio::sync::mpsc;

const PERSON: &str = "1a000000-0000-4000-8000-000000000001";
const DISCOGS_ID: &str = "4242";
const PICTURE: &str = "https://img.example.test/person.png";
const COMMONS_FILE: &str = "https://commons.wikimedia.org/wiki/Special:FilePath/Some_Picture.jpg";
const OTHER_PERSON: &str = "2b000000-0000-4000-8000-000000000002";
const OTHER_DISCOGS_ID: &str = "4343";
const THIRD_DISCOGS_ID: &str = "4444";
/// A picture the image host never finishes serving.
const HUNG_PICTURE: &str = "https://img.example.test/hung.png";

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

    fn await_work(&self, works: &BTreeSet<CallWork>) {
        self.providers.await_work(Awaiting::PersonDownloads, works);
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
struct Queued {
    store: bae_store::Store,
    records: Records,
    fakes: Arc<FakeCatalogs>,
    images: Arc<FakeImages>,
    clock: Arc<coven::FixedClock>,
    folder: bae_util::test_files::TestFolder,
}

impl Queued {
    async fn new() -> Self {
        let (store, folder) =
            bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
        let records = crate::test_fixtures::test_records(&store);
        RecordsFixture::new().artist(PERSON, "Some Name").write(&records).await;
        records
            .link_person_catalog_record(PERSON, LookupCatalog::Discogs, DISCOGS_ID)
            .await
            .unwrap();
        let clock = Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH));
        let fakes = Arc::new(FakeCatalogs::offline());
        let images = Arc::new(FakeImages::default());
        Self { store, records, fakes, images, clock, folder }
    }

    /// Start the downloads, as opening the library does.
    fn start_downloads(&self) -> PersonDownloads {
        self.start_downloads_telling(None)
    }

    /// [`Self::start_downloads`], with `asked` told of each ask about a person.
    #[expect(
        clippy::disallowed_methods,
        reason = "test code: it takes the runtime the test runs on"
    )]
    fn start_downloads_telling(&self, asked: Option<mpsc::UnboundedSender<()>>) -> PersonDownloads {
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
    /// Discogs record alone, whom nothing has queued.
    async fn members(&self, asked: &mut mpsc::UnboundedReceiver<()>) -> [String; 2] {
        asked_about_one(asked).await;
        self.records.people_downloaded_for_test().await;
        assert!(self.records.queued_downloads_for_test().await.is_empty());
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
async fn asked_about_one(asked: &mut mpsc::UnboundedReceiver<()>) {
    tokio::time::timeout(HANG_GUARD, asked.recv())
        .await
        .expect("a person is asked about")
        .expect("the downloads run");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_queued_persons_data_is_downloaded_and_stored() {
    let library = Queued::new().await;
    library.answer();

    let downloads = library.start_downloads();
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

    let downloads = library.start_downloads();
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
    let downloads = library.start_downloads();
    let (_, end) = tokio::time::timeout(HANG_GUARD, library.clock.sleep_begun_after(0))
        .await
        .expect("the worker waits before it asks again");
    assert_eq!(library.records.queued_downloads_for_test().await, [PERSON]);
    assert!(library.bios().await.is_empty());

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
    let downloads = library.start_downloads();
    tokio::time::timeout(HANG_GUARD, library.clock.sleep_begun_after(0))
        .await
        .expect("the worker waits before it asks again");
    downloads.close().await;

    library.answer();
    let downloads = library.start_downloads();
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
    let downloads = library.start_downloads();
    let looked_at = downloads.looking_at_release();
    looked_at.at(Some("5e000000-0000-4000-8000-000000000005"));
    tokio::time::timeout(HANG_GUARD, library.images.hung.notified())
        .await
        .expect("the first person's picture is asked for");

    looked_at.at(Some("6f000000-0000-4000-8000-000000000006"));

    let mut queue = library.store.results(library.records.follow_download_queue());
    tokio::time::timeout(HANG_GUARD, async {
        while library.records.queued_downloads_for_test().await != [PERSON] {
            queue.next().await.expect("the queue is followed");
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
    let downloads = library.start_downloads_telling(Some(tell));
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
    let downloads = library.start_downloads_telling(Some(tell));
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
    let downloads = library.start_downloads();
    tokio::time::timeout(HANG_GUARD, library.images.hung.notified())
        .await
        .expect("the first person's picture is asked for");

    let _page = downloads.open_person_page(OTHER_PERSON);

    let mut queue = library.store.results(library.records.follow_download_queue());
    tokio::time::timeout(HANG_GUARD, async {
        while library.records.queued_downloads_for_test().await != [PERSON] {
            queue.next().await.expect("the queue is followed");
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
    let downloads = library.start_downloads_telling(Some(tell));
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
