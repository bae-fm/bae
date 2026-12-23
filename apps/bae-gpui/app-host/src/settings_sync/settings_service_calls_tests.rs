use std::{cell::RefCell, future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeCloudProvider, BridgeDropboxLocation, BridgeError, BridgeSaveSyncConfig,
    BridgeStorageFolder, BridgeStorageLocation, BridgeSubsonicStatus, BridgeSubsonicView,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    Automation, CloudSyncSetup, Library, LibraryNameStore, LibrarySessionHandle, LibrarySettings,
    PreparedLibrary, SubsonicServer, Sync,
};
use bae_gpui_bae_kit_store::PulledSubscription;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{
    FakeAppHandle, FakeAppHandleSync, FakeBridgeHost, FakeStorageSetupRun, OwedAnswers,
};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

struct ServiceTest {
    handle: Arc<FakeAppHandle>,
    line: OwedAnswers,
    settling: Settling,
    work: ViewWorkCounter,
}

impl ServiceTest {
    fn new(cx: &mut TestAppContext) -> Self {
        let host = FakeBridgeHost::device_with_a_library();
        let handle = host.prepared(host.libraries[0].clone()).open(false).unwrap();
        let line = host.line.clone();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        Self { handle, line, settling, work }
    }

    /// The library's sync, as a screen calls it.
    fn sync(&self) -> Arc<FakeAppHandleSync> {
        LibrarySessionHandle::sync(self.handle.as_ref())
    }

    /// Starts `call` and returns where its answer arrives.
    fn start<T: 'static>(
        &self,
        call: impl Future<Output = T> + 'static,
        cx: &TestAppContext,
    ) -> Rc<RefCell<Option<T>>> {
        let answer = Rc::new(RefCell::new(None));
        let received = answer.clone();
        cx.foreground_executor()
            .spawn(async move {
                let value = call.await;
                *received.borrow_mut() = Some(value);
            })
            .detach();
        answer
    }

    /// Follows `read` as a screen does and returns where its latest value is.
    fn follow<T: 'static>(
        &self,
        read: Arc<impl PulledSubscription<Value = T>>,
        cx: &TestAppContext,
    ) -> Rc<RefCell<Option<T>>> {
        let latest = Rc::new(RefCell::new(None));
        let received = latest.clone();
        cx.foreground_executor()
            .spawn(async move {
                loop {
                    match read.clone().next().await {
                        Ok(value) => *received.borrow_mut() = Some(value),
                        Err(BridgeError::Cancelled) => break,
                        Err(error) => panic!("{error}"),
                    }
                }
            })
            .detach();
        self.wait(cx);
        latest
    }

    fn answered<T: 'static>(
        &self,
        call: impl Future<Output = T> + 'static,
        cx: &TestAppContext,
    ) -> T {
        let answer = self.start(call, cx);
        self.wait(cx);
        answer.take().expect("The call was answered")
    }

    /// Holds the fake's answer to `name` while `command` waits for it.
    fn held<T: 'static>(
        &self,
        name: &str,
        command: impl Future<Output = T> + 'static,
        cx: &TestAppContext,
    ) -> T {
        self.line.hold(name);
        let answer = self.start(command, cx);
        self.wait(cx);
        assert!(answer.borrow().is_none(), "{name} was answered while the fake held it");
        self.line.release(name);
        assert!(self.line.hand_on_next(), "{name}");
        self.wait(cx);
        answer.take().expect("The released call was answered")
    }

    fn wait(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| 0).unwrap();
    }

    fn finish(self, name: &'static str) {
        self.handle.close_library(None).unwrap();
        WorkBudget::discrete(name)
            .allow_draws(0, "The service opens no window")
            .check(&self.work.take())
            .unwrap();
    }
}

#[gpui::test]
fn storage_setup_saves_and_lists_folders(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let folder = BridgeStorageFolder {
        name: "Fixture folder".into(),
        location: BridgeStorageLocation::Dropbox {
            location: BridgeDropboxLocation::SharedFolder { namespace_id: "fixture-space".into() },
            account_label: None,
            folder_label: None,
        },
    };
    test.handle
        .sync()
        .replies
        .lock()
        .unwrap()
        .dropbox_folders
        .set((), vec![Ok(vec![folder.clone()])]);
    let setup: CloudSyncSetup<FakeStorageSetupRun> = CloudSyncSetup::new(test.handle.sync());
    let operations = setup.folder_operations(BridgeCloudProvider::Dropbox).unwrap();
    let run = test.sync().follow_storage_setup();
    let config = BridgeSaveSyncConfig {
        bucket: "fixture-bucket".into(),
        region: "fixture-region".into(),
        endpoint: None,
        access_key: "public-id".into(),
        secret_key: "fixture-secret".into(),
        profile: None,
    };
    let saved =
        test.held("save_sync_config", test.sync().save_sync_config(config, run), cx).unwrap();
    assert!(matches!(saved.location, BridgeStorageLocation::S3 { .. }));
    let listing = test.answered((operations.top)(), cx).unwrap();
    assert_eq!(listing.folders.len(), 1);
    assert_eq!(listing.folders[0].location, folder.location);
    let library = Library::new(test.handle.clone(), Arc::new(RecordingBugReporter::default()));
    let run = library.sync().follow_storage_setup();
    let location = folder.location.clone();
    let connected = test
        .held("setup_oauth_storage", async move { setup.connect(location, run).await }, cx)
        .unwrap();
    assert_eq!(connected.location, folder.location);
    test.finish("Save the storage, list the provider's folders and connect one");
}

#[gpui::test]
fn subsonic_password_reaches_the_status_read(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let settings = test.handle.settings();
    settings.config.answer_subsonic_password(BridgeSubsonicView {
        status: BridgeSubsonicStatus::Off,
        networks: Vec::new(),
        password_saved: true,
    });
    let status = test.follow(settings.subscribe_subsonic(), cx);
    assert!(!status.borrow().as_ref().expect("The status was read").password_saved);
    let server = SubsonicServer::new(settings);
    test.held(
        "set_subsonic_password",
        async move { server.set_password("fixture-password".into()).await },
        cx,
    )
    .unwrap();
    assert!(status.borrow().as_ref().expect("The status was read").password_saved);
    test.finish("Save the Subsonic password and read it as saved");
}

#[gpui::test]
fn automation_config_is_saved(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let automation = Automation::new(test.handle.settings());
    test.held("set_mcp_server_config", async move { automation.set_config(true, 4000).await }, cx)
        .unwrap();
    let config = test.answered(test.handle.settings().get_config(), cx).unwrap();
    assert_eq!((config.mcp.enabled, config.mcp.port), (true, 4000));
    test.finish("Turn the automation server on");
}

#[gpui::test]
fn library_rename_reaches_the_name(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let names = LibraryNameStore::new(test.handle.settings());
    test.held("rename_library", test.sync().rename_library("Fixture name".into()), cx).unwrap();
    let name = test.answered(async move { names.current().await }, cx).unwrap();
    assert_eq!(name, "Fixture name");
    test.finish("Rename the library and read its name");
}

#[gpui::test]
async fn opening_a_library_reads_no_library_name(_cx: &mut TestAppContext) {
    let app = crate::FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().unwrap();
    let calls = app.host.line.calls();
    assert!(calls.iter().any(|call| call.name == "subscribe_members"));
    assert!(calls.iter().any(|call| call.name == "subscribe_members_view"));
    assert!(!calls.iter().any(|call| call.name == "subscribe_library_name"));
    app.finish();
}
