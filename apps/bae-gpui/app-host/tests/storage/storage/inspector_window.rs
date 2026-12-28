//! The window that shows the storage inspector over the fake core, with the selection of one
//! release.

use std::{collections::BTreeSet, rc::Rc, sync::Arc, time::SystemTime};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    theme::{AccentChoice, GpuiWindowTheme},
    BridgeDownloadKind, BridgeDownloadOp, BridgeDownloadState, BridgeError, BridgeFile,
    BridgeFileKind, BridgeFileUpload, BridgeInspectedRelease, BridgeMoveFailure, BridgeOutputKind,
    BridgeOutputOp, BridgeOutputState, BridgeQueuedRelease, BridgeReleaseUpload,
    BridgeStorageFilter, BridgeStorageInspector, BridgeStorageInspectorFile,
    BridgeStorageInspectorTransfer, BridgeTransfersFastValue, BridgeTransfersFastValueChange,
    BridgeUploadFileState, BridgeUploadStep, RecordingBugReporter,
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
    GpuiStorageInspector, StorageInspectorCommands, StorageInspectorServices,
};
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
    pub(super) storage: FakeStorage,
    pub(super) inspector: Entity<StorageInspector>,
    /// The shares of the files being sent.
    pub(super) shares: Arc<FakeStream<BridgeTransfersFastValueChange>>,
    _share_feed: LatestFeed<f64>,
}

impl InspectorTest {
    /// The window with [`RELEASE`] selected, whose read `value` answered.
    pub(super) async fn open(value: BridgeStorageInspector) -> Self {
        Self::reporting(value, |error| panic!("{error}")).await
    }

    /// [`Self::open`], with an inspector that reports its errors to `on_error`.
    pub(super) async fn reporting(
        value: BridgeStorageInspector,
        on_error: impl Fn(BridgeError) + 'static,
    ) -> Self {
        let mut app = FakeApp::open(bae_gpui_fake_core::FakeBridgeHost::empty_device()).await;
        let line = app.host.line.clone();
        let library = Arc::new(FakeLibrary::new("storage"));
        let handle = app.host.prepared(library).open(false).expect("the fake library opens");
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
            StorageInspector::new(&manager, storage.reads(), count.clone(), on_error, cx)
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
        let output_calls = app.cx.new(|_| Outputs::new(calls));
        let commands = StorageInspectorCommands::new(
            LibrarySessionHandle::sync(handle.as_ref()),
            LibrarySessionHandle::downloads(handle.as_ref()),
            output_calls,
        );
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
            let services = StorageInspectorServices::new(
                theme,
                strings,
                stack.clone(),
                ui,
                count,
                commands,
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
        let mut test = Self { view, handle, storage, inspector, shares, _share_feed: share_feed };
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
                test.storage
                    .inspector_read()
                    .owe(Ok(KeyedDetailDelivery { id: Some(RELEASE.into()), value: Some(value) }));
            },
        );
        test
    }

    /// Hand on a newer value of the release's read, within the budget of one answer.
    pub(super) fn counted_delivery(&mut self, label: &'static str, value: BridgeStorageInspector) {
        let storage = self.storage.clone();
        self.view.counted(WorkBudget::discrete(label), |input| {
            storage
                .inspector_read()
                .owe(Ok(KeyedDetailDelivery { id: Some(RELEASE.into()), value: Some(value) }));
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
    BridgeStorageInspector { transfers, waiting_file: None, has_files: true, files }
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
    let summary = (!matches!(state, BridgeDownloadState::Failed { .. })).then(Vec::new);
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
