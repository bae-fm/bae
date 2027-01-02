//! The title bar's Activity button and its panel, in a window with the stores a library follows.

mod activity_button_tests;
mod desktop_move_words;

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui::{ActivityParts, GpuiActivityButton};
use bae_gpui_bae_kit::{
    strings::DesktopTimeZone, BridgeActivityBar, BridgeActivityLine, BridgeActivityRing,
    BridgeDownloadQueueActivity, BridgeError, BridgeErrorCategory, BridgeFastValue,
    BridgeFastValueChange, BridgeMetadataActivity, BridgeMetadataWait, BridgeQueueWait,
    BridgeRingLine, BridgeSyncIndicator, BridgeTransferBatch, BridgeTransferWait,
    BridgeUploadQueueActivity,
};
use bae_gpui_bae_kit_services::{
    DeviceTimeZone, LaunchProblems, LibrarySessionHandle, PreparedLibrary,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary, FakeSync};
use bae_gpui_services::{
    desktop_services::DesktopServices,
    load_error::LoadError,
    network_names::NetworkNames,
    outputs::Outputs,
    settings_navigation::{SettingsNavigation, SettingsPage},
    subsonic_store::SubsonicStore,
};
use bae_gpui_storage_manager::{QueuePauses, StorageBarLook};
use bae_gpui_test_support::panicking_bug_reports;
use bae_gpui_work_budgets::{activity_push, WorkBudget};
use gpui::{
    div, px, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    Task, Window,
};

use crate::{
    followed_stores::{follow_library, idle_sources, no_failure, stopped_sources, Followed},
    layer_window::LayerWindow,
    FakeApp,
};

/// The button near the window's trailing edge, as the title bar has it, over the stack that opens
/// its panel.
struct ActivityHost {
    button: Entity<GpuiActivityButton>,
    stack: Entity<Presentations>,
    root: FocusHandle,
    followed: Followed,
}

impl Render for ActivityHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let bar = div().flex().justify_end().px(px(40.)).child(self.button.clone());
        let content = div().size_full().relative().child(bar).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// What the person's presses asked of the window.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Asked {
    Settings(SettingsPage),
    StorageManager,
}

struct Activity {
    layers: LayerWindow<ActivityHost>,
    /// The library, through which a test answers its commands.
    library: Arc<FakeLibrary>,
    /// The library's sync, which its pauses reach too.
    sync: Arc<FakeSync>,
    subsonic: Entity<SubsonicStore>,
    asked: Rc<RefCell<Vec<Asked>>>,
}

impl Activity {
    /// The button over a library that is up to date, or over one whose switch to another library
    /// failed with `load`.
    async fn open(load: Option<LoadError>) -> Self {
        let host = Arc::new(FakeBridgeHost::with_library(FakeLibrary::new("library-1")));
        let answered = host.libraries[0].clone();
        // The window's app answers on the library's line, so that it settles the pause calls.
        let mut screen = FakeBridgeHost::empty_device();
        screen.line = host.line.clone();
        let library = host.prepared(host.libraries[0].clone()).open(false).unwrap();
        let sync = library.sync();
        let sources = sync.sync_sources();
        let line = host.line.clone();
        let unanswered = UnansweredCount::default();
        let count = unanswered.clone();
        let asked = Rc::new(RefCell::new(Vec::new()));
        let heard = asked.clone();
        let app = FakeApp::open(screen).await;
        let subsonic = app.cx.update(|cx| cx.new(|_| SubsonicStore::default()));
        let store = subsonic.clone();
        let mut layers = LayerWindow::open_in(app, "en-US", move |parts, window, cx| {
            let followed = follow_library(
                idle_sources(stopped_sources(), sources, &line),
                &line,
                &count,
                no_failure,
                |_, _| {},
                cx,
            );
            let outputs = library.outputs();
            let pauses = QueuePauses::new(
                LibrarySessionHandle::sync(library.as_ref()),
                library.downloads(),
                cx.new(|_| Outputs::new(outputs, panicking_bug_reports())),
                count,
                |error, _| panic!("a pause was refused: {error}"),
            );
            let zone = DeviceTimeZone::default();
            zone.set(Some(DesktopTimeZone::UTC));
            let look = StorageBarLook {
                strings: parts.strings,
                theme: parts.theme,
                report_bug: Rc::new(|bug| panic!("{bug}")),
            };
            let navigation = cx.new(|_| SettingsNavigation::default());
            let (settings, manager) = (heard.clone(), heard);
            let page = navigation.clone();
            let button_parts = ActivityParts {
                activity: followed.stores.sync_activity.clone(),
                subsonic: store,
                launch: LaunchProblems::default(),
                library_load: cx.new(|_| load),
                read_names: Rc::new(|interfaces, _| {
                    let names = interfaces.into_iter().map(|name| (name, "Home Wi-Fi".into()));
                    Task::ready(NetworkNames(names.collect()))
                }),
                stack: parts.stack.clone(),
                navigation,
                open_settings: Rc::new(move |_, cx| {
                    settings.borrow_mut().push(Asked::Settings(page.read(cx).selected_page()));
                }),
                open_storage_manager: Rc::new(move |_, _| {
                    manager.borrow_mut().push(Asked::StorageManager);
                }),
                look,
                time_zone: cx.new(|_| zone),
            };
            let button = cx.new(|cx| GpuiActivityButton::new(button_parts, pauses, window, cx));
            ActivityHost { button, stack: parts.stack, root: parts.root, followed }
        })
        .await;
        layers.component.app.also_await(move |_| unanswered.value());
        layers.component.app.settle().unwrap();
        Self { layers, library: answered, sync, subsonic, asked }
    }

    /// Hand on one answer core pushes, and hold the window to the draws that show it.
    fn push(&mut self, label: &'static str, answer: impl FnOnce(&FakeSync)) {
        let sync = &self.sync;
        self.layers.component.counted(activity_push(label), |_| answer(sync));
    }

    fn indicator(&mut self, held: bool, failure: Option<BridgeError>) {
        self.push("Deliver the sync indicator", |sync| {
            sync.indicator.owe(Ok(BridgeSyncIndicator {
                ring: None,
                held,
                metadata_waiting: false,
                failure,
                full_disk: None,
            }))
        });
    }

    /// The Uploading line, with its queue running.
    fn uploading(&mut self) {
        self.push("Deliver the Uploading line", |sync| {
            sync.uploading.owe(Ok(Some(uploads(false))))
        });
    }

    /// Core's word while it downloads metadata, or while the downloads wait for `wait`: the
    /// indicator and the Downloading metadata line, three of twelve people done.
    fn metadata(&mut self, wait: Option<BridgeMetadataWait>) {
        self.push("Deliver the sync indicator", |sync| {
            sync.indicator.owe(Ok(BridgeSyncIndicator {
                ring: wait.is_none().then_some(BridgeActivityRing::Fills {
                    line: BridgeRingLine::DownloadingMetadata,
                }),
                held: false,
                metadata_waiting: wait.is_some(),
                failure: None,
                full_disk: None,
            }))
        });
        self.push("Deliver the Downloading metadata line", |sync| {
            let batch = BridgeTransferBatch { done: 3, total: 12 };
            sync.metadata.owe(Ok(Some(BridgeMetadataActivity { batch, share: 0.25, wait })))
        });
    }

    fn press(&mut self, id: &'static str) {
        self.layers.component.counted(WorkBudget::discrete(id), |window| window.click(id));
    }

    fn open_panel(&mut self) {
        self.press("activity-button");
    }

    fn shows(&mut self, id: &'static str) -> bool {
        self.layers.component.shows(id)
    }

    fn words(&mut self) -> Vec<String> {
        self.layers.component.input.painted_words()
    }

    fn finish(self) {
        let host = self.layers.component.window;
        self.layers
            .component
            .app
            .cx
            .update(|cx| host.update(cx, |host, _, cx| drop(host.followed.stop(cx))))
            .unwrap();
        self.layers.component.app.settle().unwrap();
        self.layers.close();
    }
}

/// The Uploading line, paused by the person when `paused`.
fn uploads(paused: bool) -> BridgeUploadQueueActivity {
    let batch = BridgeTransferBatch { done: 1, total: 3 };
    let wait = paused.then_some(BridgeTransferWait::Paused);
    BridgeUploadQueueActivity { batch, wait, paused }
}

/// A pin's or move's line, paused by the person when `paused`.
fn downloads(paused: bool) -> BridgeDownloadQueueActivity {
    let batch = BridgeTransferBatch { done: 0, total: 2 };
    let wait = paused.then_some(BridgeQueueWait::Transfer { wait: BridgeTransferWait::Paused });
    BridgeDownloadQueueActivity { batch, wait, paused }
}

fn dns_failure() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Internal, "dns error")
}

/// One line's bar as the stream pushes it, under the line's number as decimal text.
fn share(line: BridgeActivityLine, fraction: f64) -> BridgeFastValueChange {
    let number = match line {
        BridgeActivityLine::Uploads => 0,
        BridgeActivityLine::Pins => 1,
        BridgeActivityLine::MovingToThisDevice => 2,
        BridgeActivityLine::SyncingChanges => 3,
    };
    BridgeFastValueChange {
        key: number.to_string().into_bytes(),
        value: Some(BridgeFastValue::ActivityBar { bar: BridgeActivityBar::Share { fraction } }),
    }
}
