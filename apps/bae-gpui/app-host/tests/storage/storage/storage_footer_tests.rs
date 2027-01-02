use std::{any::type_name, cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeDownloadTransferProgress, BridgeError, BridgeQueueWait,
    BridgeReleaseQueueRun, BridgeTransferWait, BridgeTransfersFastValue,
    BridgeTransfersFastValueChange, BridgeUploadQueueRun, BridgeUploadTransfer,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{LibrarySessionHandle, PreparedLibrary, StorageQueues};
use bae_gpui_bae_kit_store::{DownloadStore, OutboxStore, UnansweredCount};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, TickingLabel};
use bae_gpui_fake_core::{FakeAppHandle, FakeBridgeHost, FakeDownloads, FakeLibrary, FakeOutbox};
use bae_gpui_services::{
    desktop_services::DesktopServices, output_store::OutputStore, outputs::Outputs,
};
use bae_gpui_storage_manager::{
    GpuiStorageFooter, GpuiTransferQueueRate, QueuePauseButton, QueuePauses, QueueStores,
    StorageSummary,
};
use bae_gpui_test_support::panicking_bug_reports;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, TestAppContext, Window,
};

use super::{look, tab_stops, time_zone};
use crate::{component_window::ComponentWindow, FakeApp};

struct FooterHost {
    footer: Entity<GpuiStorageFooter>,
    queues: Entity<StorageQueues>,
    stores: QueueStores,
}

impl Render for FooterHost {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(gpui::div().size_full().child(self.footer.clone()), cx)
    }
}

struct Footer {
    test: ComponentWindow<FooterHost>,
    /// The library the pauses reach, and its host.
    library: Arc<FakeAppHandle>,
    host: Arc<FakeBridgeHost>,
    errors: Rc<RefCell<Vec<BridgeError>>>,
}

impl Footer {
    /// A footer over `queues`, whose pauses reach a fake library of its own.
    async fn open(queues: StorageQueues) -> Self {
        let host = Arc::new(FakeBridgeHost::with_library(FakeLibrary::new("library-1")));
        // The window's app answers on the library's line, so that it settles the pause calls.
        let mut screen = FakeBridgeHost::empty_device();
        screen.line = host.line.clone();
        let library = host.prepared(host.libraries[0].clone()).open(false).unwrap();
        let errors = Rc::new(RefCell::new(Vec::new()));
        let unanswered = UnansweredCount::default();
        let (handle, refused, count) = (library.clone(), errors.clone(), unanswered.clone());
        let mut test = ComponentWindow::open_in(FakeApp::open(screen).await, move |_, cx| {
            let calls = handle.outputs();
            let pauses = QueuePauses::new(
                LibrarySessionHandle::sync(handle.as_ref()),
                handle.downloads(),
                cx.new(|_| Outputs::new(calls, panicking_bug_reports())),
                count,
                move |error, _| refused.borrow_mut().push(error),
            );
            let queues = cx.new(|_| queues);
            let stores = QueueStores {
                outbox: cx.new(|_| OutboxStore::new(false)),
                downloads: cx.new(|_| DownloadStore::default()),
                outputs: cx.new(|_| OutputStore::default()),
            };
            let look = look("en-US", cx);
            let zone = time_zone(cx);
            let summary = Ok(StorageSummary { releases: 12, total_size: 4_800_000_000 });
            let footer = cx.new(|cx| {
                GpuiStorageFooter::new(
                    Some(summary),
                    queues.clone(),
                    stores.clone(),
                    pauses,
                    look,
                    zone,
                    cx,
                )
            });
            FooterHost { footer, queues, stores }
        })
        .await;
        test.app.also_await(move |_| unanswered.value());
        Self { test, library, host, errors }
    }

    /// The calls the library heard by the name `name`, as their arguments.
    fn calls(&self, name: &str) -> Vec<String> {
        self.host.line.arguments(name)
    }

    /// Hand the footer the queues' next answer.
    fn answer(&mut self, label: &'static str, change: impl FnOnce(&mut StorageQueues)) {
        self.test.update(label, |host, _, cx| {
            host.queues.update(cx, |queues, cx| {
                change(queues);
                cx.notify();
            })
        });
    }

    fn words(&mut self) -> Vec<String> {
        self.test.input.painted_words()
    }

    /// Let go of the library, whose reads end with it, then close the window.
    fn finish(self) {
        let Self { test, library, host, errors: _ } = self;
        drop((library, host));
        test.finish();
    }
}

fn moving() -> StorageQueues {
    StorageQueues { uploads: uploads(None), downloads: run(None), outputs: None }
}

const SUMMARY: &str = "12 releases · Total: 4.8 GB";

fn run(wait: Option<BridgeQueueWait>) -> Option<BridgeReleaseQueueRun> {
    let paused = wait == Some(BridgeQueueWait::Transfer { wait: BridgeTransferWait::Paused });
    Some(BridgeReleaseQueueRun { wait, paused, active: Some("rel-1".into()) })
}

/// Uploads that `wait` holds and the person did not pause.
fn uploads(wait: Option<BridgeTransferWait>) -> Option<BridgeUploadQueueRun> {
    Some(BridgeUploadQueueRun { wait, paused: false })
}

/// Whether the footer paints a control named `name`.
fn has_control(footer: &mut Footer, name: &str) -> bool {
    footer.test.input.painted_elements().iter().any(|(_, label, _)| label == name)
}

#[gpui::test]
async fn a_pause_sends_one_call_and_shows_paused_in_place_of_the_rate(_cx: &mut TestAppContext) {
    let mut footer = Footer::open(moving()).await;
    footer.host.libraries[0].answer_downloads(|answers| answers.pause = Some(Ok(())));
    assert!(footer.words().contains(&SUMMARY.to_owned()), "{:?}", footer.words());

    footer.test.input("Pause uploads", |input| input.click("pause-uploads"));
    assert_eq!(footer.calls("set_sync_paused"), ["true"]);
    footer.answer("Hand on the paused uploads", |queues| {
        let wait = Some(BridgeTransferWait::Paused);
        queues.uploads = Some(BridgeUploadQueueRun { wait, paused: true })
    });
    assert!(footer.words().contains(&"Paused".to_owned()), "{:?}", footer.words());
    assert!(has_control(&mut footer, "Resume uploads"));

    footer.test.input("Resume uploads", |input| input.click("pause-uploads"));
    assert_eq!(footer.calls("set_sync_paused"), ["true", "false"]);
    footer.answer("Hand on the resumed uploads", |queues| queues.uploads = uploads(None));
    assert!(!footer.words().contains(&"Paused".to_owned()), "{:?}", footer.words());
    assert!(has_control(&mut footer, "Pause uploads"));
    assert!(!has_control(&mut footer, "Resume uploads"));
    footer.test.input("Pause downloads", |input| input.click("pause-downloads"));
    assert_eq!(footer.calls("set_downloads_paused"), ["true"]);
    footer.answer("Hand on an export", |queues| queues.outputs = run(None));
    footer.test.input("Pause exports", |input| input.click("pause-exports"));
    assert_eq!(footer.calls("set_outputs_paused"), ["true"]);
    assert!(footer.errors.borrow().is_empty());
    footer.finish();
}

#[gpui::test]
async fn uploads_held_by_a_stopped_sync_read_paused_and_offer_pause(_cx: &mut TestAppContext) {
    let mut footer = Footer::open(StorageQueues {
        uploads: uploads(Some(BridgeTransferWait::Paused)),
        downloads: None,
        outputs: None,
    })
    .await;

    assert!(footer.words().contains(&"Paused".to_owned()), "{:?}", footer.words());
    assert!(has_control(&mut footer, "Pause uploads"));
    assert!(!has_control(&mut footer, "Resume uploads"));
    assert!(!has_control(&mut footer, "Pause downloads"));
    footer.finish();
}

#[gpui::test]
async fn a_refused_pause_reaches_the_handler_for_errors(_cx: &mut TestAppContext) {
    let mut footer = Footer::open(moving()).await;
    let refusal = BridgeError::config("The library is closing".to_string());
    footer.library.sync().replies.lock().unwrap().pause = Err(refusal.clone());

    footer.test.input("Pause uploads", |input| input.click("pause-uploads"));

    assert_eq!(footer.calls("set_sync_paused"), ["true"]);
    assert_eq!(*footer.errors.borrow(), [refusal]);
    assert!(has_control(&mut footer, "Pause uploads"));
    footer.finish();
}

#[gpui::test]
async fn a_new_rate_renders_one_leaf_and_a_changed_queue_one_row(_cx: &mut TestAppContext) {
    let mut footer = Footer::open(moving()).await;
    let line = footer.test.app.host.line.clone();
    let (outbox, downloads) = (FakeOutbox::new(&line), FakeDownloads::new(&line));
    let window = footer.test.window;
    let feeds = footer.test.app.cx.update(|cx| {
        let stores = window.read(cx).unwrap().stores.clone();
        let reporter = BugReports::new(Arc::new(RecordingBugReporter::default()));
        let sent = stores.outbox.read(cx).feed_transfers(
            outbox.releases.clone(),
            outbox.total.clone(),
            reporter.clone(),
            |error, _| panic!("{error}"),
            cx,
        );
        let pinned = stores.downloads.read(cx).release_progress().fed(
            downloads.releases.clone(),
            reporter,
            cx,
        );
        (sent, pinned)
    });
    let total = |throughput_bps| {
        Ok(vec![BridgeTransfersFastValueChange {
            key: Vec::new(),
            value: Some(BridgeTransfersFastValue::UploadTotal {
                transfer: BridgeUploadTransfer { bar: None, throughput_bps },
            }),
        }])
    };
    let pin = Ok(vec![BridgeTransfersFastValueChange {
        key: b"rel-1".to_vec(),
        value: Some(BridgeTransfersFastValue::Download {
            progress: BridgeDownloadTransferProgress {
                bytes_done: 1,
                bytes_total: 2,
                fraction: 0.5,
                throughput_bps: Some(3_100_000),
            },
        }),
    }]);
    footer.test.app.counted(
        WorkBudget::discrete("Hand on the first rates")
            .allow_draws(2, "Each queue's rate arrives in an answer of its own"),
        |_| {
            outbox.total.owe(total(6_400_000));
            downloads.releases.owe(pin);
        },
    );
    let words = footer.words();
    assert!(words.contains(&"6.4 MB/s".to_owned()), "{words:?}");
    assert!(words.contains(&"3.1 MB/s".to_owned()), "{words:?}");

    let work = footer.test.app.counted(
        WorkBudget::discrete("Hand on a new upload rate")
            .allow_draws(1, "The new rate is one visible answer"),
        |_| outbox.total.owe(total(7_200_000)),
    );
    for view in [type_name::<TickingLabel>(), type_name::<GpuiTransferQueueRate>()] {
        let rendered: usize = work.values().map(|window| window.renders[view].len()).sum();
        assert_eq!(rendered, 1, "{view}: {work:#?}");
    }
    let button = type_name::<QueuePauseButton>();
    assert!(work.values().all(|window| !window.renders.contains_key(button)), "{work:#?}");
    assert!(footer.words().contains(&"7.2 MB/s".to_owned()));

    let window = footer.test.window;
    // The uploads' row is the leftmost, so no other row moves as its width changes.
    let work = footer.test.app.counted(WorkBudget::discrete("Hand on held uploads"), |app| {
        app.cx.update(|cx| {
            let queues = window.read(cx).unwrap().queues.clone();
            queues.update(cx, |queues, cx| {
                queues.uploads = uploads(Some(BridgeTransferWait::Offline));
                cx.notify();
            })
        })
    });
    let rows = type_name::<GpuiTransferQueueRate>();
    let rendered: usize = work.values().map(|window| window.renders[rows].len()).sum();
    assert_eq!(rendered, 1, "{work:#?}");

    drop((feeds, outbox, downloads));
    footer.finish();
}

#[gpui::test]
async fn a_failed_count_shows_in_its_place(_cx: &mut TestAppContext) {
    let mut footer = Footer::open(moving()).await;
    let failure = BridgeError::config("The library is closing".to_string());
    footer.test.update("Hand on a failed count", |host, _, cx| {
        host.footer.update(cx, |footer, cx| footer.show_summary(Some(Err(failure)), cx))
    });
    let words = footer.words();
    assert!(!words.contains(&SUMMARY.to_owned()), "{words:?}");
    let line = "Something went wrong with your settings.";
    assert!(words.contains(&line.to_owned()), "{words:?}");
    footer.finish();
}

#[gpui::test]
async fn footer_names_its_parts_and_tabs_through_the_pauses(_cx: &mut TestAppContext) {
    let mut footer = Footer::open(moving()).await;
    footer.test.input.activate_accessibility();
    footer.test.app.settle().unwrap();

    let tree = footer.test.input.tree();
    let nodes = tree["nodes"].as_object().unwrap();
    let named = |role: &str, field: &str, name: &str| {
        nodes.values().any(|node| node["aria"]["role"] == role && node["aria"][field] == name)
    };
    assert!(named("Label", "value", SUMMARY), "{tree}");
    for (role, name) in [
        ("Image", "Uploads"),
        ("Button", "Pause uploads"),
        ("Image", "Downloads"),
        ("Button", "Pause downloads"),
    ] {
        assert!(named(role, "label", name), "{role} {name}: {tree}");
    }
    let reached = tab_stops(&mut footer.test, 2);
    assert_eq!(reached, ["Pause uploads", "Pause downloads"]);
    footer.finish();
}
