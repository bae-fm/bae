use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeCloudProvider, BridgeDropboxLocation, BridgeError, BridgeErrorCategory,
    BridgeStorageFailure, BridgeStorageFolder, BridgeStorageLocation,
};
use bae_gpui_bae_kit_services::{StorageFolderBrowser, StorageFolderProvider, StorageFolderWork};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeSync, OwedAnswers};
use bae_gpui_services::cloud_sync_setup::CloudSyncSetup;
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Entity, TestAppContext};

use crate::test_strings::english;

struct BrowserTest {
    browser: Entity<StorageFolderBrowser>,
    fake: Arc<FakeSync>,
    line: OwedAnswers,
    settling: Settling,
    count: UnansweredCount,
    work: ViewWorkCounter,
}

impl BrowserTest {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let fake = Arc::new(FakeSync::open(&line));
        fake.replies.lock().unwrap().sign_in.set(BridgeCloudProvider::Dropbox, vec![Ok(())]);
        let count = UnansweredCount::default();
        let browser =
            fake.clone().folder_browser(BridgeCloudProvider::Dropbox, count.clone()).unwrap();
        let browser = cx.new(|_| browser);
        Self { browser, fake, line, settling, count, work }
    }

    fn folders(&self, folders: Vec<BridgeStorageFolder>) {
        self.fake.replies.lock().unwrap().dropbox_folders.set((), vec![Ok(folders)]);
    }

    fn making(&self, name: &str, answer: Result<BridgeStorageFolder, BridgeError>) {
        self.fake.replies.lock().unwrap().make_dropbox_folder.set(name.into(), vec![answer]);
    }

    fn sign_in(&self, cx: &mut TestAppContext) {
        self.browser.update(cx, |browser, cx| browser.sign_in(cx));
        self.wait(cx);
    }

    fn create_folder(&self, name: &str, cx: &mut TestAppContext) {
        self.browser.update(cx, |browser, cx| browser.create_folder(name, cx));
        self.wait(cx);
    }

    /// Let the held call `name` answer.
    fn hand_on(&self, name: &str, cx: &TestAppContext) {
        self.line.release(name);
        assert!(self.line.hand_on_next(), "{name}");
        self.wait(cx);
    }

    fn wait(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| 0).unwrap();
    }

    fn listed(&self, cx: &TestAppContext) -> Option<Vec<BridgeStorageLocation>> {
        self.browser.read_with(cx, |browser, _| {
            Some(browser.listing()?.folders.iter().map(|folder| folder.location.clone()).collect())
        })
    }

    fn selected(&self, cx: &TestAppContext) -> Option<BridgeStorageLocation> {
        self.browser.read_with(cx, |browser, _| Some(browser.selected()?.location.clone()))
    }

    fn target(&self, cx: &TestAppContext) -> Option<BridgeStorageLocation> {
        self.browser.read_with(cx, |browser, _| Some(browser.target()?.location.clone()))
    }

    fn check(&self, name: &'static str) {
        assert_eq!(self.count.value(), 0);
        WorkBudget::discrete(name)
            .allow_draws(0, "The model opens no window")
            .check(&self.work.take())
            .unwrap();
    }
}

fn folder(name: &str) -> BridgeStorageFolder {
    BridgeStorageFolder {
        name: name.into(),
        location: BridgeStorageLocation::Dropbox {
            location: BridgeDropboxLocation::SharedFolder { namespace_id: name.into() },
            account_label: None,
            folder_label: None,
        },
    }
}

fn storage_failure(failure: BridgeStorageFailure) -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Storage { failure }, "The fixture refused")
}

#[gpui::test]
fn names_each_call(cx: &mut TestAppContext) {
    let test = BrowserTest::new(cx);
    test.folders(Vec::new());
    test.line.hold("sign_in");
    test.line.hold("dropbox_shared_folders");
    let working = |cx: &TestAppContext| {
        test.browser.read_with(cx, |browser, _| match browser.working() {
            None => "nothing",
            Some(StorageFolderWork::SigningIn) => "signing in",
            Some(StorageFolderWork::Listing) => "listing",
            Some(StorageFolderWork::MakingFolder(_)) => "making a folder",
        })
    };

    test.sign_in(cx);
    assert_eq!(working(cx), "signing in");
    test.hand_on("sign_in", cx);
    assert_eq!(working(cx), "listing");
    test.hand_on("dropbox_shared_folders", cx);
    assert_eq!(working(cx), "nothing");
    assert_eq!(test.listed(cx), Some(Vec::new()));
    test.check("Sign in and list the provider's folders");
}

#[gpui::test]
fn taken_name_is_said(cx: &mut TestAppContext) {
    let test = BrowserTest::new(cx);
    let existing = folder("Music");
    test.folders(vec![existing.clone()]);
    test.making("Music", Err(storage_failure(BridgeStorageFailure::AlreadyExists)));
    test.sign_in(cx);

    test.create_folder(" Music ", cx);

    test.browser.read_with(cx, |browser, _| {
        assert!(browser.name_taken());
        assert!(browser.error().is_none());
        assert!(browser.working().is_none());
    });
    assert_eq!(test.listed(cx), Some(vec![existing.location]));
    assert_eq!(test.selected(cx), None);
    test.check("Refuse a folder name that is taken");
}

#[gpui::test]
fn made_folder_is_chosen(cx: &mut TestAppContext) {
    let test = BrowserTest::new(cx);
    let made = folder("bae");
    test.folders(Vec::new());
    test.making("bae", Ok(made.clone()));
    test.sign_in(cx);

    test.create_folder("bae", cx);

    assert_eq!(test.listed(cx), Some(vec![made.location.clone()]));
    assert_eq!(test.selected(cx), Some(made.location.clone()));
    assert_eq!(test.target(cx), Some(made.location));
    test.check("Make a folder and choose it");
}

#[gpui::test]
fn not_empty_folder_is_named(cx: &mut TestAppContext) {
    let test = BrowserTest::new(cx);
    let music = folder("Music");
    let other = folder("Photos");
    test.folders(vec![music.clone(), other.clone()]);
    test.sign_in(cx);
    test.browser.update(cx, |browser, cx| browser.select(music.clone(), cx));

    let taken = storage_failure(BridgeStorageFailure::OwnLocationRequired);
    assert!(test.browser.update(cx, |browser, cx| browser.place(&taken, cx)));
    assert_eq!(test.selected(cx), Some(music.location));
    assert_eq!(test.target(cx), None);

    test.browser.update(cx, |browser, cx| browser.select(other.clone(), cx));
    assert_eq!(test.target(cx), Some(other.location));
    let refused = storage_failure(BridgeStorageFailure::Authentication);
    assert!(!test.browser.update(cx, |browser, cx| browser.place(&refused, cx)));
    test.wait(cx);
    test.check("Refuse a folder that holds other files");
}

#[test]
fn line_names_the_call() {
    let strings = english();
    let dropbox = StorageFolderProvider::Dropbox;
    let one_drive = StorageFolderProvider::OneDrive {
        children: Rc::new(|_| Box::pin(async { Ok(Vec::new()) })),
    };
    let title = |work: StorageFolderWork, provider| work.title(provider, &strings);
    assert_eq!(
        title(StorageFolderWork::SigningIn, &dropbox),
        "Signing in to Dropbox in your browser…"
    );
    assert_eq!(title(StorageFolderWork::Listing, &dropbox), "Reading your shared Dropbox folders…");
    assert_eq!(
        title(StorageFolderWork::Listing, &one_drive),
        "Reading the folders on your OneDrive…"
    );
    assert_eq!(
        title(StorageFolderWork::MakingFolder("bae".into()), &dropbox),
        "Making and sharing the bae folder…"
    );
    assert_eq!(
        title(StorageFolderWork::MakingFolder("bae".into()), &one_drive),
        "Making the bae folder…"
    );
}
