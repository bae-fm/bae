//! The window that shows the storage inspector over the fake core, with the selection of one
//! release.

use std::{cell::RefCell, collections::BTreeSet, rc::Rc, sync::Arc, time::SystemTime};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    theme::{AccentChoice, GpuiWindowTheme},
    BridgeDownloadKind, BridgeDownloadOp, BridgeDownloadState, BridgeFile, BridgeFileKind,
    BridgeFileUpload, BridgeInspectedRelease, BridgeMoveFailure, BridgeOutputKind, BridgeOutputOp,
    BridgeOutputState, BridgeQueuedRelease, BridgeReleaseUpload, BridgeStorageFilter,
    BridgeStorageInspector, BridgeStorageInspectorFile, BridgeStorageInspectorTransfer,
    BridgeTransfersFastValue, BridgeTransfersFastValueChange, BridgeUploadFileState,
    BridgeUploadStep, LibraryHome, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    KeyedDetailDelivery, LibrarySessionHandle, PreparedLibrary, StorageInspector,
    StorageManagerStore,
};
use bae_gpui_bae_kit_store::{DownloadStore, LatestFeed, OutboxStore, UnansweredCount};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_components::ErrorAlert;
use bae_gpui_fake_core::{FakeAppHandle, FakeLibrary, FakeOutbox, FakeStorage, FakeStream};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert, desktop_services::DesktopServices, output_store::OutputStore,
    outputs::Outputs, ui_store::UiStore,
};
use bae_gpui_storage_manager::{
    GpuiStorageInspector, ShowOriginal, StorageInspectorCommands, StorageInspectorServices,
};
use bae_gpui_test_support::panicking_bug_reports;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    Window,
};

use super::window_stage::hand_on;
use crate::{
    component_window::{dark_theme, ComponentWindow},
    storage_fixtures::{request, selection, storage_row},
    test_strings::english,
    FakeApp,
};

/// The release the window's selection holds.
pub(super) const RELEASE: &str = "rel-1";

pub(super) struct InspectorWindow {
    root: FocusHandle,
    stack: Entity<Presentations>,
    _error_alert: Entity<ErrorAlert>,
    pub(super) pane: Entity<GpuiStorageInspector>,
}

impl Render for InspectorWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(
            focus::window_root(
                div()
                    .size_full()
                    .relative()
                    .child(div().w(px(440.)).h_full().child(self.pane.clone()))
                    .child(self.stack.clone()),
                &self.root,
            ),
            cx,
        )
    }
}

pub(super) struct InspectorTest {
    pub(super) view: ComponentWindow<InspectorWindow>,
    pub(super) handle: Arc<FakeAppHandle>,
    /// The library that the window reaches, through which a test answers its commands.
    pub(super) library: Arc<FakeLibrary>,
    pub(super) storage: FakeStorage,
    pub(super) inspector: Entity<StorageInspector>,
    /// The shares of the files being sent.
    pub(super) shares: Arc<FakeStream<BridgeTransfersFastValueChange>>,
    /// Each original the window asked to show, by its release and its file's name.
    pub(super) shown_originals: Rc<RefCell<Vec<(String, String)>>>,
    _share_feed: LatestFeed<f64>,
}

impl InspectorTest {
    /// The window with [`RELEASE`] selected, whose read `value` answered.
    pub(super) async fn open(value: BridgeStorageInspector) -> Self {
        let mut app = FakeApp::open(bae_gpui_fake_core::FakeBridgeHost::empty_device()).await;
        let line = app.host.line.clone();
        let library = Arc::new(FakeLibrary::new("storage"));
        let handle =
            app.host.prepared(library.clone()).open(false).expect("the fake library opens");
        let mut storage = FakeStorage::new(line.clone());
        storage.rows = vec![storage_row(RELEASE)];
        let count = UnansweredCount::default();
        let counted = count.clone();
        app.also_await(move |_| counted.value());
        let manager = app.cx.new(|_| {
            StorageManagerStore::new(storage.manager_reads(), count.clone(), |error| {
                panic!("{error}")
            })
        });
        let inspector = app.cx.new(|cx| {
            let failed = |error| panic!("{error}");
            StorageInspector::new(&manager, storage.reads(), count.clone(), failed, cx)
        });
        let outbox = app.cx.new(|_| OutboxStore::new(false));
        // The outbox's other streams feed nothing the inspector reads here.
        let FakeOutbox { files, .. } = FakeOutbox::new(&line);
        let shares = files.clone();
        let share_feed = outbox.read_with(&app.cx, |store, cx| {
            store.file_shares().fed(
                files,
                BugReports::new(Arc::new(RecordingBugReporter::default())),
                |error, _| panic!("{error}"),
                cx,
            )
        });
        let downloads = app.cx.new(|_| DownloadStore::default());
        let outputs = app.cx.new(|_| OutputStore::default());
        let calls = DesktopServices::outputs(handle.as_ref());
        let output_calls = app.cx.new(|_| Outputs::new(calls, panicking_bug_reports()));
        let commands = StorageInspectorCommands::new(
            LibrarySessionHandle::sync(handle.as_ref()),
            LibrarySessionHandle::downloads(handle.as_ref()),
            output_calls,
        );
        let shown_originals: Rc<RefCell<Vec<(String, String)>>> = Rc::default();
        let show_original: ShowOriginal = {
            let shown = shown_originals.clone();
            Rc::new(move |release, file, _, _| shown.borrow_mut().push((release, file)))
        };
        let shown = inspector.clone();
        let view = ComponentWindow::open_in(app, move |window, cx| {
            let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::Mint), cx);
            let strings = english().into_entity(cx);
            let root = cx.focus_handle();
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings.clone(), true, window, cx)
            });
            let alert = cx.new(AppErrorAlert::new);
            let ui = cx.new(|cx| UiStore::new(alert.clone(), cx));
            let error_alert =
                cx.new(|cx| ErrorAlert::new(alert, stack.clone(), strings.clone(), window, cx));
            let home = cx.new(|_| LibraryHome::Cloud);
            let services = StorageInspectorServices::new(
                home,
                theme,
                strings,
                stack.clone(),
                ui,
                count,
                commands,
                show_original,
                outbox,
                downloads,
                outputs,
                Rc::new(|| SystemTime::UNIX_EPOCH),
                Rc::new(|bug| panic!("{bug}")),
            );
            let pane = cx.new(|cx| GpuiStorageInspector::new(shown, services, window, cx));
            InspectorWindow { root, stack, _error_alert: error_alert, pane }
        })
        .await;
        let mut test = Self {
            view,
            handle,
            library,
            storage,
            inspector,
            shares,
            shown_originals,
            _share_feed: share_feed,
        };
        test.view.app.counted(
            WorkBudget::discrete("Select a release")
                .allow_draws(4, "The pane draws as the selection and then the release answer"),
            |app| {
                manager.update(&mut app.cx, |store, cx| {
                    store.select(BTreeSet::from([RELEASE.into()]), cx);
                    store.update(request(BridgeStorageFilter::All), cx);
                });
                test.storage.selection_read().owe(Ok(selection(&[RELEASE], &[RELEASE])));
                // The inspector's read opens, and awaits the answer below.
                app.cx.run_until_parked();
                while line.hand_on_next() {
                    app.cx.run_until_parked();
                }
                test.storage.answer_inspector(Some(value));
            },
        );
        test
    }

    /// Hand on a newer value of the release's read, within the budget of one answer.
    pub(super) fn counted_delivery(&mut self, label: &'static str, value: BridgeStorageInspector) {
        let storage = self.storage.clone();
        self.view.counted(WorkBudget::discrete(label), |input| {
            storage.answer_inspector(Some(value));
            input.visual.run_until_parked();
        });
    }

    pub(super) fn finish(self) {
        // Each holds reads open: the inspector's, the library's sync and the share feed.
        let Self { view, handle, inspector, _share_feed, .. } = self;
        drop((handle, inspector, _share_feed));
        view.finish();
    }
}

/// Push the share of the file `file` being sent.
pub(super) fn push_share(
    shares: &FakeStream<BridgeTransfersFastValueChange>,
    file: &str,
    fraction: f64,
) {
    shares.owe(Ok(vec![BridgeTransfersFastValueChange {
        key: file.as_bytes().to_vec(),
        value: Some(BridgeTransfersFastValue::FileShare { fraction }),
    }]));
}

/// The inspector of the release whose files are `files` and whose transfers are `transfers`.
pub(super) fn inspector(
    transfers: Vec<BridgeStorageInspectorTransfer>,
    files: Vec<BridgeStorageInspectorFile>,
) -> BridgeStorageInspector {
    let release_id = RELEASE.into();
    BridgeStorageInspector {
        release_id,
        transfers,
        waiting_file: None,
        unavailable: None,
        has_files: true,
        files,
    }
}

/// The release while its upload waits for the file `missing`.
pub(super) fn waiting_for(
    missing: &str,
    files: Vec<BridgeStorageInspectorFile>,
) -> BridgeStorageInspector {
    let transfers = vec![upload(Some(missing))];
    BridgeStorageInspector { waiting_file: Some(missing.into()), ..inspector(transfers, files) }
}

/// The release's pin in `state`, with its counts while it waits or runs.
pub(super) fn pin(state: BridgeDownloadState) -> BridgeStorageInspectorTransfer {
    let counted = matches!(state, BridgeDownloadState::Queued | BridgeDownloadState::Active);
    let summary = counted.then(Vec::new);
    let operation = BridgeDownloadOp {
        release_id: RELEASE.into(),
        kind: BridgeDownloadKind::Pin,
        file_count: 1,
        total_size: 2,
        release: Some(BridgeQueuedRelease { title: "Album".into() }),
        created_at: 0,
        state,
    };
    BridgeStorageInspectorTransfer::Download { operation, summary }
}

/// The release's export in `state`.
pub(super) fn export(state: BridgeOutputState) -> BridgeStorageInspectorTransfer {
    BridgeStorageInspectorTransfer::Output {
        operation: BridgeOutputOp {
            release_id: RELEASE.into(),
            target_dir: "/exports".into(),
            file_count: 1,
            total_size: 2,
            release: Some(BridgeQueuedRelease { title: "Album".into() }),
            created_at: 0,
            state,
            kind: BridgeOutputKind::Export,
        },
    }
}

/// The release's move to the cloud, which the file `changed` failed.
pub(super) fn move_failed(changed: &str) -> BridgeStorageInspectorTransfer {
    BridgeStorageInspectorTransfer::MoveFailed {
        release: release(),
        failure: BridgeMoveFailure { changed: changed.into(), detail: None },
    }
}

fn release() -> BridgeInspectedRelease {
    BridgeInspectedRelease {
        id: RELEASE.into(),
        title: "Album".into(),
        file_count: 1,
        total_size: 2,
    }
}

/// The release's upload, which waits for the file `missing` while there is one.
pub(super) fn upload(missing: Option<&str>) -> BridgeStorageInspectorTransfer {
    BridgeStorageInspectorTransfer::Upload {
        release: release(),
        upload: BridgeReleaseUpload {
            summary: Vec::new(),
            step: match missing {
                Some(file_name) => BridgeUploadStep::WaitingForFile { file_name: file_name.into() },
                None => BridgeUploadStep::Queued,
            },
        },
    }
}

/// A file at rest.
pub(super) fn file(id: &str) -> BridgeStorageInspectorFile {
    BridgeStorageInspectorFile {
        id: id.into(),
        original_filename: format!("{id}.flac"),
        file_size: 34_100_000,
        upload: None,
        download: None,
        problem: None,
    }
}

/// A file being sent.
pub(super) fn sending(id: &str) -> BridgeStorageInspectorFile {
    BridgeStorageInspectorFile {
        upload: Some(BridgeFileUpload {
            file_id: id.into(),
            state: BridgeUploadFileState::Uploading,
            pending: None,
        }),
        ..file(id)
    }
}

/// Do `act`, which selects the file `id` in the inspector of `view`, and hand on that file's
/// details.
pub(super) fn select_file<View: Render>(
    view: &mut ComponentWindow<View>,
    storage: &FakeStorage,
    label: &'static str,
    act: impl FnOnce(&mut HarnessWindow),
    id: &str,
) {
    let line = view.app.host.line.clone();
    let answer = Ok(KeyedDetailDelivery { id: Some(id.into()), value: Some(details(id)) });
    let budget = WorkBudget::discrete(label)
        .allow_draws(4, "GPUI draws the selection and then the file's details");
    view.counted(budget, |input| {
        act(input);
        storage.file_read().owe(answer);
        hand_on(input, &line);
    });
}

/// The details the file read answers for the file `id`.
pub(super) fn details(id: &str) -> BridgeFile {
    BridgeFile {
        id: id.into(),
        original_filename: format!("{id}.flac"),
        name: format!("{id}.flac"),
        folder: None,
        kind: BridgeFileKind::RipLog,
        file_size: 6_000,
        content_type: "text/plain".into(),
        is_image: false,
        audio_format: None,
    }
}
