use std::{cell::RefCell, future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeCloudProvider, BridgeDropboxLocation, BridgeError, BridgeSaveSyncConfig,
    BridgeServerStatus, BridgeStorageFolder, BridgeStorageLocation, BridgeSubsonicStatus,
    BridgeSubsonicView,
};
use bae_gpui_bae_kit_services::{
    Automation, CloudSyncSetup, LibraryNameStore, LibrarySessionHandle, LibrarySettings,
    PreparedLibrary, SubsonicServer, Sync,
};
use bae_gpui_bae_kit_store::PulledSubscription;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeAppHandle, FakeBridgeHost, FakeStorageSetupRun, OwedAnswers};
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
fn sync_commands_reach_sync_and_settings(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let sync = Rc::new(Sync::new(test.handle.sync(), test.handle.settings()));
    let paused = sync.clone();
    test.held("set_sync_paused", async move { paused.set_sync_paused(true).await }, cx).unwrap();
    let limited = sync.clone();
    test.answered(async move { limited.set_max_concurrent_uploads(5).await }, cx).unwrap();
    let handle = test.handle.clone();
    assert!(test.answered(async move { handle.get_uploads_paused().await }, cx).unwrap());
    assert_eq!(
        test.answered(test.handle.settings().get_config(), cx).unwrap().max_concurrent_uploads,
        5
    );
    test.finish("Pause sync and limit uploads");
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
    let run = setup.new_run();
    let config = BridgeSaveSyncConfig {
        bucket: "fixture-bucket".into(),
        region: "fixture-region".into(),
        endpoint: None,
        access_key: "public-id".into(),
        secret_key: "fixture-secret".into(),
        profile: None,
    };
    let saved = test
        .held("save_sync_config", async move { setup.save_sync_config(config, run).await }, cx)
        .unwrap();
    assert!(matches!(saved.location, BridgeStorageLocation::S3 { .. }));
    let listing = test.answered((operations.top)(), cx).unwrap();
    assert_eq!(listing.folders.len(), 1);
    assert_eq!(listing.folders[0].location, folder.location);
    test.finish("Save the storage and list the provider's folders");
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
fn automation_config_reaches_the_status(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let automation = Rc::new(Automation::new(test.handle.settings()));
    let configured = automation.clone();
    test.held("set_mcp_server_config", async move { configured.set_config(true, 4000).await }, cx)
        .unwrap();
    let status = test.answered(async move { automation.status().await }, cx).unwrap();
    assert!(matches!(
        status,
        BridgeServerStatus::Running { url } if url == "http://127.0.0.1:4000/mcp"
    ));
    test.finish("Turn the automation server on and read its status");
}

#[gpui::test]
fn library_rename_reaches_the_name(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let names = LibraryNameStore::new(test.handle.settings());
    let renamed = names.clone();
    test.held("rename_library", async move { renamed.rename("Fixture name".into()).await }, cx)
        .unwrap();
    let name = test.answered(async move { names.current().await }, cx).unwrap();
    assert_eq!(name, "Fixture name");
    test.finish("Rename the library and read its name");
}
