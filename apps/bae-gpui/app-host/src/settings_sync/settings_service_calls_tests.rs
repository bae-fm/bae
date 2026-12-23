use std::{cell::RefCell, future::Future, path::Path, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    path_bytes, BridgeCloudProvider, BridgeDropboxLocation, BridgeError, BridgeSaveFilenamePattern,
    BridgeSaveFolderPattern, BridgeSaveFormat, BridgeSavePreset, BridgeSavePresetWrite,
    BridgeSaveSyncConfig, BridgeServerStatus, BridgeStorageFolder, BridgeStorageLocation,
    BridgeSubsonicStatus, BridgeSubsonicView, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    Library, LibrarySessionHandle, LibrarySettings, PreparedLibrary, Sync,
};
use bae_gpui_bae_kit_store::{PulledSubscription, UnansweredCount};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{
    FakeAppHandle, FakeAppHandleSync, FakeBridgeHost, FakeOutputs, OwedAnswers, RecordedCall,
};
use bae_gpui_services::{
    automation::Automation,
    cloud_sync_setup::CloudSyncSetup,
    desktop_services::DesktopServices,
    library_name_store::LibraryNameStore,
    outputs::{AddedSavePreset, Outputs},
    subsonic_server::SubsonicServer,
};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Entity, TestAppContext};

use crate::test_strings::english;

struct ServiceTest {
    host: Arc<FakeBridgeHost>,
    handle: Arc<FakeAppHandle>,
    line: OwedAnswers,
    settling: Settling,
    work: ViewWorkCounter,
}

impl ServiceTest {
    fn new(cx: &mut TestAppContext) -> Self {
        let host = Arc::new(FakeBridgeHost::device_with_a_library());
        let handle = host.prepared(host.libraries[0].clone()).open(false).unwrap();
        let line = host.line.clone();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        Self { host, handle, line, settling, work }
    }

    /// The library's export queue and save formats, as a screen calls them.
    fn outputs(&self, cx: &mut TestAppContext) -> Entity<Outputs<FakeOutputs>> {
        let calls = self.handle.outputs(self.host.clone());
        cx.new(|_| Outputs::new(calls))
    }

    /// The library's sync, as a screen calls it.
    fn sync(&self) -> Arc<FakeAppHandleSync> {
        LibrarySessionHandle::sync(self.handle.as_ref())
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
    let setup = test.handle.cloud_sync_setup();
    let browser = setup
        .clone()
        .folder_browser(BridgeCloudProvider::Dropbox, UnansweredCount::default())
        .unwrap();
    let browser = cx.new(|_| browser);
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
    browser.update(cx, |browser, cx| browser.look_again(cx));
    test.wait(cx);
    browser.read_with(cx, |browser, _| {
        let listing = browser.listing().expect("The folders were listed");
        assert_eq!(listing.folders.len(), 1);
        assert_eq!(listing.folders[0].location, folder.location);
    });
    let library = Library::new(test.handle.clone(), Arc::new(RecordingBugReporter::default()));
    let run = library.sync().follow_storage_setup();
    let connected =
        test.held("setup_oauth_storage", setup.connect(folder.location.clone(), run), cx).unwrap();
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
    let server = test.handle.subsonic();
    test.held("set_subsonic_password", server.set_password("fixture-password".into()), cx).unwrap();
    assert!(status.borrow().as_ref().expect("The status was read").password_saved);
    test.finish("Save the Subsonic password and read it as saved");
}

#[gpui::test]
fn automation_config_is_saved(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let automation = test.handle.automation();
    let status = test.follow(automation.mcp_server_status(), cx);
    assert!(matches!(status.borrow().as_ref(), Some(BridgeServerStatus::Disabled)));
    test.held("set_mcp_server_config", automation.set_mcp_server_config(true, 4000), cx).unwrap();
    let config = test.answered(test.handle.settings().get_config(), cx).unwrap();
    assert_eq!((config.mcp.enabled, config.mcp.port), (true, 4000));
    test.finish("Turn the automation server on");
}

#[gpui::test]
fn library_rename_reaches_the_name(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let names = cx.new(|_| LibraryNameStore::new(test.handle.library_name_calls()));
    test.held("rename_library", test.sync().rename_library("Fixture name".into()), cx).unwrap();
    let current = names.read_with(cx, |names, _| names.current());
    let name = test.answered(current, cx).unwrap();
    assert_eq!(name, "Fixture name");
    test.finish("Rename the library and read its name");
}

#[gpui::test]
fn library_name_is_read_while_followed(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let names = cx.new(|_| LibraryNameStore::new(test.handle.library_name_calls()));
    let count = UnansweredCount::default();
    let read = RecordedCall::new("subscribe_library_name", "");
    assert!(!test.line.calls().contains(&read), "nothing reads the name unasked");
    let [first, second] = [(); 2].map(|()| {
        names.update(cx, |names, cx| names.follow(&count, |error| panic!("{error}"), cx))
    });
    test.wait(cx);
    let name = test.host.libraries[0].library.name.clone();
    names.read_with(cx, |names, _| assert_eq!(names.name(), name.as_deref()));
    assert_eq!(test.line.calls().iter().filter(|call| **call == read).count(), 1);
    let end = names.update(cx, |names, cx| names.suspend(first, cx));
    assert!(end.is_none(), "a screen still follows");
    names.read_with(cx, |names, _| assert_eq!(names.name(), name.as_deref()));
    drop(names.update(cx, |names, cx| names.suspend(second, cx)).expect("The read ends"));
    test.wait(cx);
    names.read_with(cx, |names, _| assert_eq!(names.name(), None));
    assert!(test.line.snapshot().open_reads.is_empty());
    test.finish("Read the library's name while a screen follows it");
}

#[gpui::test]
fn library_name_is_kept_after_a_failed_read(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let names = cx.new(|_| LibraryNameStore::new(test.handle.library_name_calls()));
    let count = UnansweredCount::default();
    let follower =
        names.update(cx, |names, cx| names.follow(&count, |error| panic!("{error}"), cx));
    test.wait(cx);
    let name = test.host.libraries[0].library.name.clone();
    let failure = BridgeError::internal("The name could not be read");
    test.handle.settings().personal.publish_library_name(Err(failure.clone()));
    test.wait(cx);
    names.read_with(cx, |names, _| {
        assert_eq!(names.name(), name.as_deref());
        assert_eq!(names.read_error(), Some(&failure));
    });
    drop(names.update(cx, |names, cx| names.suspend(follower, cx)));
    test.finish("Keep the library's name after a failed read");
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

const EXPORT_FOLDER: &str = "/fixture/exports";

fn preset(id: &str, name: &str, like: &BridgeSavePreset) -> BridgeSavePreset {
    BridgeSavePreset { id: id.into(), name: name.into(), codec: like.codec.clone() }
}

/// The one preset the fake library has.
fn stored_preset(test: &ServiceTest, cx: &TestAppContext) -> BridgeSavePreset {
    test.answered(test.handle.settings().get_saving(), cx).unwrap().last_save_preset
}

fn preset_names(test: &ServiceTest, cx: &TestAppContext) -> Vec<String> {
    let saving = test.answered(test.handle.settings().get_saving(), cx).unwrap();
    saving.save_presets.into_iter().map(|preset| preset.name).collect()
}

#[gpui::test]
fn enqueue_export_reaches_the_queue(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let folder = Path::new(EXPORT_FOLDER);
    let call = test
        .outputs(cx)
        .read_with(cx, |outputs, _| outputs.enqueue_export("release-1".into(), folder));
    let arguments = format!("release-1, {:?}", path_bytes(folder));
    test.reaches("enqueue_export", &arguments, call, cx);
    test.finish("Export a release");
}

#[gpui::test]
fn enqueue_release_save_reaches_the_queue(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let folder = Path::new(EXPORT_FOLDER);
    let call = test.outputs(cx).read_with(cx, |outputs, _| {
        outputs.enqueue_release_save("release-1".into(), folder, "flac".into())
    });
    let arguments = format!("release-1, {:?}, flac", path_bytes(folder));
    test.reaches("enqueue_release_save", &arguments, call, cx);
    test.finish("Save a release under a preset");
}

#[gpui::test]
fn set_outputs_paused_reaches_the_queue(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let call = test.outputs(cx).read_with(cx, |outputs, _| outputs.set_outputs_paused(true));
    test.reaches("set_outputs_paused", "true", call, cx);
    test.finish("Pause the output queue");
}

#[gpui::test]
fn cancel_output_reaches_the_queue(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let call =
        test.outputs(cx).read_with(cx, |outputs, _| outputs.cancel_output("release-1".into()));
    test.reaches("cancel_output", "release-1", call, cx);
    test.finish("Cancel an export");
}

#[gpui::test]
fn new_save_preset_is_cores(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let strings = english();
    let new = preset("new", "FLAC (2)", &stored_preset(&test, cx));
    test.handle
        .settings()
        .stored
        .new_presets
        .lock()
        .unwrap()
        .set((Vec::new(), strings.zero_digit()), vec![Ok(new.clone())]);
    let outputs = test.outputs(cx);
    let made = outputs.read_with(cx, |outputs, _| outputs.new_save_preset(Vec::new(), &strings));
    assert_eq!(made.unwrap(), new);
    test.finish("Make a preset for a new format");
}

#[gpui::test]
fn save_preset_read_answers_the_preset(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let stored = stored_preset(&test, cx);
    let read = test
        .outputs(cx)
        .read_with(cx, |outputs, _| outputs.subscribe_save_preset(stored.id.clone()));
    let answer = test.follow(read, cx);
    assert_eq!(*answer.borrow(), Some(Some(stored)));
    test.finish("Read one save preset");
}

#[gpui::test]
fn save_choice_read_answers_the_rows(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let stored = stored_preset(&test, cx);
    let choice = test
        .outputs(cx)
        .read_with(cx, |outputs, _| outputs.subscribe_save_choice(stored.id.clone()));
    let rows = test.follow(choice.values, cx);
    let chosen: Vec<_> = rows.borrow().as_ref().expect("The rows were read").to_vec();
    assert_eq!(chosen.len(), 1);
    assert!(chosen[0].chosen);
    (choice.select)(stored.id.clone()).unwrap();
    assert!(test.line.calls().contains(&RecordedCall::new("save_choice.select", &stored.id)));
    test.finish("Read the save formats a save panel lists");
}

#[gpui::test]
fn add_save_preset_emits_the_added_preset(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let added = preset("added", "Added", &stored_preset(&test, cx));
    let outputs = test.outputs(cx);
    let heard = Rc::new(RefCell::new(Vec::new()));
    let events = heard.clone();
    cx.update(|cx| {
        cx.subscribe(&outputs, move |_, AddedSavePreset(id), _| {
            events.borrow_mut().push(id.clone())
        })
        .detach();
    });
    let call = outputs.update(cx, |outputs, cx| outputs.add_save_preset(added, cx));
    assert_eq!(test.answered(call, cx).unwrap(), BridgeSavePresetWrite::Saved);
    assert_eq!(*heard.borrow(), ["added"]);
    assert_eq!(preset_names(&test, cx), ["FLAC", "Added"]);
    test.finish("Add a save preset");
}

#[gpui::test]
fn replace_save_preset_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let stored = stored_preset(&test, cx);
    let renamed = preset(&stored.id, "Renamed", &stored);
    let call = test.outputs(cx).read_with(cx, |outputs, _| outputs.replace_save_preset(renamed));
    assert_eq!(test.answered(call, cx).unwrap(), BridgeSavePresetWrite::Saved);
    assert_eq!(preset_names(&test, cx), ["Renamed"]);
    test.finish("Replace a save preset");
}

#[gpui::test]
fn change_save_preset_format_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let strings = english();
    let stored = stored_preset(&test, cx);
    test.handle.settings().stored.formats.lock().unwrap().set(
        (stored.id.clone(), BridgeSaveFormat::Wav),
        vec![Ok(preset(&stored.id, "WAV", &stored))],
    );
    let call = test.outputs(cx).read_with(cx, |outputs, _| {
        outputs.change_save_preset_format(stored.id.clone(), BridgeSaveFormat::Wav, &strings)
    });
    test.answered(call, cx).unwrap();
    let arguments = format!("{}, Wav, {}", stored.id, strings.zero_digit());
    let recorded = RecordedCall::new("change_save_preset_format", &arguments);
    assert!(test.line.calls().contains(&recorded), "{:?}", test.line.calls());
    assert_eq!(preset_names(&test, cx), ["WAV"]);
    test.finish("Change a save preset's format");
}

#[gpui::test]
fn delete_save_preset_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let added = preset("added", "Added", &stored_preset(&test, cx));
    let outputs = test.outputs(cx);
    let add = outputs.update(cx, |outputs, cx| outputs.add_save_preset(added, cx));
    test.answered(add, cx).unwrap();
    let delete = outputs.read_with(cx, |outputs, _| outputs.delete_save_preset("added".into()));
    test.answered(delete, cx).unwrap();
    assert_eq!(preset_names(&test, cx), ["FLAC"]);
    test.finish("Delete a save preset");
}

#[gpui::test]
fn set_filename_pieces_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let saving = test.answered(test.handle.settings().get_saving(), cx).unwrap();
    let pattern = BridgeSaveFilenamePattern { add_values: None, ..saving.filename_pattern };
    test.handle
        .settings()
        .stored
        .filenames
        .lock()
        .unwrap()
        .set(Vec::new(), vec![Ok(pattern.clone())]);
    let call = test.outputs(cx).read_with(cx, |outputs, _| outputs.set_filename_pieces(Vec::new()));
    test.answered(call, cx).unwrap();
    let saving = test.answered(test.handle.settings().get_saving(), cx).unwrap();
    assert_eq!(saving.filename_pattern, pattern);
    test.finish("Set the file name pattern");
}

#[gpui::test]
fn set_folder_pieces_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let saving = test.answered(test.handle.settings().get_saving(), cx).unwrap();
    let pattern = BridgeSaveFolderPattern { add_values: None, ..saving.folder_pattern };
    test.handle
        .settings()
        .stored
        .folders
        .lock()
        .unwrap()
        .set(Vec::new(), vec![Ok(pattern.clone())]);
    let call = test.outputs(cx).read_with(cx, |outputs, _| outputs.set_folder_pieces(Vec::new()));
    test.answered(call, cx).unwrap();
    let saving = test.answered(test.handle.settings().get_saving(), cx).unwrap();
    assert_eq!(saving.folder_pattern, pattern);
    test.finish("Set the folder name pattern");
}

#[gpui::test]
fn set_save_embed_cover_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let call = test.outputs(cx).read_with(cx, |outputs, _| outputs.set_save_embed_cover(false));
    test.reaches("set_save_embed_cover", "false", call, cx);
    let config = test.answered(test.handle.settings().get_config(), cx).unwrap();
    assert!(!config.save_extras.embed_cover);
    test.finish("Embed the cover in saved files");
}

#[gpui::test]
fn set_save_cover_file_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let call = test.outputs(cx).read_with(cx, |outputs, _| outputs.set_save_cover_file(false));
    test.reaches("set_save_cover_file", "false", call, cx);
    let config = test.answered(test.handle.settings().get_config(), cx).unwrap();
    assert!(!config.save_extras.cover_file);
    test.finish("Write the cover beside a saved release");
}

#[gpui::test]
fn set_save_loudness_tags_reaches_the_library(cx: &mut TestAppContext) {
    let test = ServiceTest::new(cx);
    let call = test.outputs(cx).read_with(cx, |outputs, _| outputs.set_save_loudness_tags(false));
    test.reaches("set_save_loudness_tags", "false", call, cx);
    let config = test.answered(test.handle.settings().get_config(), cx).unwrap();
    assert!(!config.save_extras.loudness_tags);
    test.finish("Write ReplayGain tags in saved files");
}
