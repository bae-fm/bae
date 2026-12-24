//! A window over the fake core with the Storage sheet of one release open.

use std::{rc::Rc, sync::Arc};

use bae_gpui_album_page::{AlbumStorageServices, GpuiAlbumStorage};
use bae_gpui_bae_kit::{
    BridgeFile, BridgeFileKind, BridgeReleaseFileColumn, BridgeReleaseFileOrder,
    BridgeReleaseFilesRequest, BridgeReleaseStorageAction, BridgeReleaseStorageBand,
    BridgeReleaseStorageState, BridgeReleaseUpload, BridgeReleaseUploadTransfer,
    BridgeStorageRowStatus, BridgeTransfersFastValue, BridgeTransfersFastValueChange,
    BridgeUploadActivity, BridgeUploadBar, BridgeUploadProgress, BridgeUploadStep,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::KeyedDetailDelivery;
use bae_gpui_bae_kit_store::{DownloadStore, LatestFeed, OutboxStore};
use bae_gpui_fake_core::{FakeOutbox, FakeReleaseEditor, FakeStorage};
use bae_gpui_storage_cells::StorageChipParts;
use bae_gpui_work_budgets::{storage_sheet_answer, WorkBudget};
use gpui::{AppContext, WindowId};

use crate::storage_action_stage::Actions;

pub(super) const RELEASE: &str = "release-1";
pub(super) const TITLE: &str = "Low Tide Hours";

/// The files' read in `column` and direction.
pub(super) fn request(
    column: BridgeReleaseFileColumn,
    descending: bool,
) -> BridgeReleaseFilesRequest {
    let order = BridgeReleaseFileOrder { column, descending };
    BridgeReleaseFilesRequest { release_id: RELEASE.into(), order }
}

/// The files' read, as the sheet first asks for it.
pub(super) fn first_request() -> BridgeReleaseFilesRequest {
    request(BridgeReleaseFileColumn::Name, false)
}

/// A band of a release resting in `state`, which offers `actions`.
pub(super) fn band(
    state: BridgeReleaseStorageState,
    actions: &[BridgeReleaseStorageAction],
) -> BridgeReleaseStorageBand {
    BridgeReleaseStorageBand {
        storage_state: state,
        storage_actions: actions.to_vec(),
        upload: None,
        change: None,
        transitioning: false,
        unplayable_line: None,
        shows_transfer_lines: false,
        download_status: None,
        move_to_this_device: None,
    }
}

/// A local release whose one file is on its way to the cloud.
pub(super) fn uploading() -> BridgeReleaseStorageBand {
    let progress =
        BridgeUploadProgress { queued: 0, uploading: 1, activity: BridgeUploadActivity::Uploading };
    let step = BridgeUploadStep::Sending;
    let change = Some(BridgeStorageRowStatus::Uploading { step: step.clone() });
    let upload = BridgeReleaseUpload { progress, summary: Vec::new(), step };
    BridgeReleaseStorageBand {
        upload: Some(upload),
        change,
        transitioning: true,
        ..band(BridgeReleaseStorageState::OnOneDevice, &[])
    }
}

/// A file named `name`, whose id is its name.
pub(super) fn file(name: &str) -> BridgeFile {
    BridgeFile {
        id: name.to_owned(),
        original_filename: name.to_owned(),
        name: name.to_owned(),
        folder: None,
        kind: BridgeFileKind::Other,
        file_size: 2_000,
        content_type: "text/plain".to_owned(),
        is_image: false,
        audio_format: None,
    }
}

pub(super) struct Sheet {
    pub(super) actions: Actions,
    pub(super) storage: FakeStorage,
    outbox: FakeOutbox,
    _upload_feed: LatestFeed<BridgeReleaseUploadTransfer>,
}

impl Sheet {
    /// The sheet open on a release whose band reads as `first`, with no files.
    pub(super) async fn open(first: BridgeReleaseStorageBand) -> Self {
        Self::open_with(first, Vec::new(), |_| {}).await
    }

    /// The sheet open on a release with `files`, over a release editor that `script` sets up.
    pub(super) async fn open_with(
        first: BridgeReleaseStorageBand,
        files: Vec<BridgeFile>,
        script: impl FnOnce(&mut FakeReleaseEditor),
    ) -> Self {
        let mut actions = Actions::open(|_, editor| script(editor)).await;
        let line = actions.stage.app.host.line.clone();
        let storage = FakeStorage::new(line.clone());
        let outbox = FakeOutbox::new(&line);
        let store = actions.stage.app.cx.update(|cx| cx.new(|_| OutboxStore::new(false)));
        let (upload_feed, _) = store.read_with(&actions.stage.app.cx, |store, cx| {
            store.feed_transfers(
                outbox.releases.clone(),
                outbox.total.clone(),
                Arc::new(RecordingBugReporter::default()),
                |error, _| panic!("{error}"),
                cx,
            )
        });
        let reads = storage.reads();
        let runner = actions.runner.clone();
        let (window, count) = (actions.stage.window, actions.count.clone());
        let fake = storage.clone();
        let budget = WorkBudget::discrete("Open the storage sheet")
            .allow_draws(3, "GPUI draws the sheet, then the band and the files as each answers");
        actions.stage.app.counted(budget, |app| {
            app.cx
                .update(|cx| {
                    window.update(cx, |stage, window, cx| {
                        let chips = StorageChipParts {
                            outbox: store,
                            downloads: cx.new(|_| DownloadStore::default()),
                            strings: stage.strings.clone(),
                            theme: stage.theme.clone(),
                        };
                        let services = AlbumStorageServices::new(
                            reads,
                            chips,
                            stage.stack.clone(),
                            count,
                            Rc::new(|error| panic!("{error}")),
                        );
                        let (release, title) = (RELEASE.to_owned(), TITLE.to_owned());
                        GpuiAlbumStorage::open(release, title, runner, services, window, cx);
                    })
                })
                .unwrap();
            app.cx.run_until_parked();
            fake.release_band_read()
                .owe(Ok(KeyedDetailDelivery { id: Some(RELEASE.into()), value: Some(first) }));
            fake.release_files_read()
                .owe(Ok(KeyedDetailDelivery { id: Some(first_request()), value: Some(files) }));
        });
        Self { actions, storage, outbox, _upload_feed: upload_feed }
    }

    /// Core's next answer to the band's read.
    pub(super) fn answer_band(&mut self, band: Option<BridgeReleaseStorageBand>) {
        let storage = self.storage.clone();
        self.actions.stage.counted(storage_sheet_answer("Answer the band's read"), |_| {
            storage
                .release_band_read()
                .owe(Ok(KeyedDetailDelivery { id: Some(RELEASE.into()), value: band }));
        });
    }

    /// Hand on the upload's share of its bytes sent.
    pub(super) fn upload_progress(
        &mut self,
        fraction: f64,
    ) -> std::collections::HashMap<WindowId, bae_gpui_bae_kit_views::view_work_counter::WindowWork>
    {
        let bar = BridgeUploadBar { bytes_done: 0, bytes_total: 100, fraction };
        let transfer = BridgeReleaseUploadTransfer { bar, throughput_bps: 0 };
        let change = BridgeTransfersFastValueChange {
            key: RELEASE.as_bytes().to_vec(),
            value: Some(BridgeTransfersFastValue::ReleaseUpload { transfer }),
        };
        let releases = self.outbox.releases.clone();
        self.actions.stage.app.counted(storage_sheet_answer("Push the upload's progress"), |_| {
            releases.owe(Ok(vec![change]));
        })
    }

    /// Click the element `id`, within the budget of a discrete input.
    pub(super) fn click(&mut self, label: &'static str, id: &'static str) {
        self.actions.stage.input(label, |window| window.click(id));
    }

    pub(super) fn words(&mut self) -> Vec<String> {
        self.actions.stage.input.painted_words()
    }

    pub(super) fn shows(&mut self, id: &'static str) -> bool {
        self.actions.stage.shows(id)
    }

    /// The arguments of each call named `name` that core received.
    pub(super) fn arguments(&self, name: &str) -> Vec<String> {
        self.actions.stage.calls(name)
    }

    pub(super) fn finish(self) {
        let Self { actions, outbox, _upload_feed, storage } = self;
        drop((outbox, _upload_feed, storage));
        actions.finish();
    }
}
