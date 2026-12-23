use std::{cell::RefCell, future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeActiveDevice, BridgeCloudProvider, BridgeDropboxLocation, BridgeError,
    BridgeHistorySharing, BridgeInviteAccess, BridgeInviteLifetime, BridgeMemberRef,
    BridgeMemberRole, BridgeSaveSyncConfig, BridgeStorageFolder, BridgeStorageLocation,
    BridgeSubsonicStatus, BridgeSubsonicView,
};
use bae_gpui_bae_kit_services::{
    Automation, CloudSyncSetup, Downloads, Library, LibraryNameStore, LibrarySessionHandle,
    LibrarySettings, PreparedLibrary, SubsonicServer, Sync,
};
use bae_gpui_bae_kit_store::PulledSubscription;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{
    fake_alone, FakeAppHandle, FakeAppHandleSync, FakeBridgeHost, FakeLibrary, FakeStorageSetupRun,
    OwedAnswers, RecordedCall,
};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

struct ServiceTest {
    handle: Arc<FakeAppHandle>,
    library: Arc<FakeLibrary>,
    line: OwedAnswers,
    settling: Settling,
    work: ViewWorkCounter,
}

impl ServiceTest {
    fn new(cx: &mut TestAppContext) -> Self {
        let host = FakeBridgeHost::device_with_a_library();
        let library = host.libraries[0].clone();
        let handle = host.prepared(library.clone()).open(false).unwrap();
        let line = host.line.clone();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        Self { handle, library, line, settling, work }
    }

    /// The library's sync, as a screen calls it.
    fn sync(&self) -> Arc<FakeAppHandleSync> {
        LibrarySessionHandle::sync(self.handle.as_ref())
    }

    /// Gives the library a second person, `other`, with one device, 9.
    fn add_other_person(&self) {
        let mut view = fake_alone(BridgeMemberRef {
            member: "member-1".into(),
            name: "First".into(),
            initials: "F".into(),
            avatar_version: None,
        });
        let mut other = view.own.clone().expect("The fixture has an owner");
        other.membership.id = "other".into();
        other.membership.role = BridgeMemberRole::Member;
        other.membership.is_self = false;
        other.membership.active_devices.push(BridgeActiveDevice {
            id: 9,
            name: "Other device".into(),
            is_self: false,
            can_remove: true,
        });
        view.members = 2;
        view.devices = 2;
        view.others.push(other);
        self.library.set_members(Ok(view));
    }

    /// Holds `call` at the fake's `name` and returns its answer, once the fake recorded it with
    /// `arguments`.
    fn reaches<T: 'static>(
        &self,
        name: &str,
        arguments: &str,
        call: impl Future<Output = Result<T, BridgeError>> + 'static,
        cx: &TestAppContext,
    ) -> T {
        let answer = self.held(name, call, cx).unwrap();
        let recorded = RecordedCall::new(name, arguments);
        assert!(self.line.calls().contains(&recorded), "{:?}", self.line.calls());
        answer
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
    test.held("set_sync_paused", test.sync().set_sync_paused(true), cx).unwrap();
    test.answered(test.sync().set_max_concurrent_uploads(5), cx).unwrap();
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
    let run = Library::new(test.handle.clone()).sync().follow_storage_setup();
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
fn download_limit_is_saved(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let downloads = LibrarySessionHandle::downloads(test.handle.as_ref());
    test.held("set_max_concurrent_downloads", downloads.set_max_concurrent_downloads(5), cx)
        .unwrap();
    let config = test.answered(test.handle.settings().get_config(), cx).unwrap();
    assert_eq!(config.max_concurrent_downloads, 5);
    test.finish("Limit the downloads");
}

#[gpui::test]
fn invite_member_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let invite = test.reaches(
        "invite_member",
        "Member, held key, SevenDays",
        test.sync().invite_member(
            BridgeMemberRole::Member,
            BridgeInviteAccess::HeldS3AccessKey,
            BridgeInviteLifetime::SevenDays,
        ),
        cx,
    );
    assert_eq!(invite, "invite-1");
    test.finish("Invite a person");
}

#[gpui::test]
fn cancel_invite_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    test.reaches("cancel_invite", "invite-1", test.sync().cancel_invite("invite-1".into()), cx);
    test.finish("cancel_invite_reaches_the_library");
}

#[gpui::test]
fn dismiss_refused_invite_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    test.reaches("dismiss_refused_invite", "7", test.sync().dismiss_refused_invite(7), cx);
    test.finish("dismiss_refused_invite_reaches_the_library");
}

#[gpui::test]
fn acknowledge_admin_change_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    test.reaches("acknowledge_admin_change", "7", test.sync().acknowledge_admin_change(7), cx);
    test.finish("acknowledge_admin_change_reaches_the_library");
}

#[gpui::test]
fn set_member_role_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    test.add_other_person();
    test.reaches(
        "set_member_role",
        "other, Admin",
        test.sync().set_member_role("other".into(), BridgeMemberRole::Admin),
        cx,
    );
    test.finish("set_member_role_reaches_the_library");
}

#[gpui::test]
fn remove_member_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    test.add_other_person();
    test.reaches("remove_member", "other", test.sync().remove_member("other".into()), cx);
    test.finish("remove_member_reaches_the_library");
}

#[gpui::test]
fn remove_device_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    test.add_other_person();
    test.reaches("remove_device", "9", test.sync().remove_device(9), cx);
    test.finish("remove_device_reaches_the_library");
}

#[gpui::test]
fn confirm_device_cut_off_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    test.reaches("confirm_device_cut_off", "9", test.sync().confirm_device_cut_off(9), cx);
    test.finish("confirm_device_cut_off_reaches_the_library");
}

#[gpui::test]
fn rename_profile_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    test.reaches(
        "rename_profile",
        "Fixture name",
        test.sync().rename_profile("Fixture name".into()),
        cx,
    );
    test.finish("rename_profile_reaches_the_library");
}

#[gpui::test]
fn set_avatar_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    test.reaches("set_avatar", "picture", test.sync().set_avatar(Some(vec![1])), cx);
    test.finish("set_avatar_reaches_the_library");
}

#[gpui::test]
fn set_history_sharing_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    test.reaches(
        "set_history_sharing",
        "Off",
        test.sync().set_history_sharing(BridgeHistorySharing::Off),
        cx,
    );
    test.finish("set_history_sharing_reaches_the_library");
}
