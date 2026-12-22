use std::sync::{Arc, Mutex};

use bae_gpui_bae_kit::{
    BridgeFile, BridgeReleaseFilesRequest, BridgeReleaseQueueRun, BridgeReleaseStorageBand,
    BridgeStorageInspector, BridgeStorageRow, BridgeStorageSelection,
    BridgeTransfersListCountExtra, BridgeUploadQueueRun,
};
use bae_gpui_bae_kit_services::{
    BridgeListQueries, KeyedDetailDelivery, KeyedDetailQuery, LibraryListCount, ListViewDelivery,
    ListViewQuery, StorageManagerReads, StorageReads, StorageSelectionQuery,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{OwedAnswers, PullQueue, RecordedCall};

type DetailSource<I, V> = Arc<PullQueue<KeyedDetailDelivery<I, V>>>;

#[derive(Default)]
struct Reads {
    selection: Option<Arc<PullQueue<BridgeStorageSelection>>>,
    inspector: Option<DetailSource<String, BridgeStorageInspector>>,
    file: Option<DetailSource<String, BridgeFile>>,
    release_band: Option<DetailSource<String, BridgeReleaseStorageBand>>,
    release_files: Option<DetailSource<BridgeReleaseFilesRequest, Vec<BridgeFile>>>,
}

/// Script the bridge's storage answers while its subscriptions use the fake's delivery order.
#[derive(Clone)]
pub struct FakeStorage {
    line: OwedAnswers,
    reads: Arc<Mutex<Reads>>,
    pub rows: Vec<BridgeStorageRow>,
    pub total_size: u64,
    pub upload_queue: Option<BridgeUploadQueueRun>,
    pub download_queue: Option<BridgeReleaseQueueRun>,
    pub output_queue: Option<BridgeReleaseQueueRun>,
}

impl FakeStorage {
    pub fn new(line: OwedAnswers) -> Self {
        Self {
            line,
            reads: Arc::default(),
            rows: Vec::new(),
            total_size: 0,
            upload_queue: None,
            download_queue: None,
            output_queue: None,
        }
    }

    pub fn selection_read(&self) -> Arc<PullQueue<BridgeStorageSelection>> {
        self.reads.lock().unwrap().selection.clone().expect("The test opened a selection")
    }

    pub fn inspector_read(&self) -> DetailSource<String, BridgeStorageInspector> {
        self.reads.lock().unwrap().inspector.clone().expect("The test opened an inspector")
    }

    pub fn file_read(&self) -> DetailSource<String, BridgeFile> {
        self.reads.lock().unwrap().file.clone().expect("The test opened a file read")
    }

    pub fn release_band_read(&self) -> DetailSource<String, BridgeReleaseStorageBand> {
        self.reads.lock().unwrap().release_band.clone().expect("The test opened a storage band")
    }

    pub fn release_files_read(&self) -> DetailSource<BridgeReleaseFilesRequest, Vec<BridgeFile>> {
        self.reads.lock().unwrap().release_files.clone().expect("The test opened release files")
    }

    pub fn manager_reads(&self) -> StorageManagerReads {
        let list = self.clone();
        let selection = self.clone();
        let ranges = self.clone();
        let ids = self.clone();
        let uploads = self.clone();
        let downloads = self.clone();
        let outputs = self.clone();
        StorageManagerReads {
            list: Box::new(move |request| {
                let rows = list.rows.clone();
                let views = list.line.clone();
                let counts = list.line.clone();
                let count = LibraryListCount {
                    rows: rows.len(),
                    items: rows.len(),
                    extra: BridgeTransfersListCountExtra::Storage {
                        total_size: list.total_size,
                        searching: !request.search.is_empty(),
                    },
                };
                let view_request = format!("{request:?}");
                let count_request = view_request.clone();
                BridgeListQueries {
                    view: Box::new(move |first, last| {
                        let source = PullQueue::with_arguments(
                            &views,
                            "subscribe_list_view",
                            &format!("{view_request}, {first}..={last}"),
                        );
                        let publish = source.clone();
                        let rows = rows.clone();
                        let views = views.clone();
                        offer_window(&source, &rows, first, last);
                        let set_visible = move |first, last| {
                            views.record_infallible("storage_list.set_visible");
                            offer_window(&publish, &rows, first, last);
                        };
                        Ok(ListViewQuery {
                            set_visible: Box::new(set_visible),
                            values: PulledValues::map(source, std::convert::identity),
                        })
                    }),
                    count: Box::new(move || {
                        let source = PullQueue::with_arguments(
                            &counts,
                            "subscribe_list_count",
                            &count_request,
                        );
                        source.owe(Ok(count.clone()));
                        Ok(PulledValues::map(source, std::convert::identity))
                    }),
                    sections: None,
                }
            }),
            selection: Box::new(move |filter, search| {
                let source = PullQueue::with_arguments(
                    &selection.line,
                    "subscribe_storage_selection",
                    &format!("{filter:?}, {search:?}"),
                );
                selection.reads.lock().unwrap().selection = Some(source.clone());
                let line = selection.line.clone();
                let values = PulledValues::map(source, std::convert::identity);
                StorageSelectionQuery {
                    set_selected: Box::new(move |ids| {
                        line.record(&RecordedCall::new(
                            "storage_selection.set_selected",
                            &format!("{ids:?}"),
                        ))
                    }),
                    values,
                }
            }),
            ids_between: Box::new(move |request, from, to| {
                let fixture = ranges.clone();
                Box::pin(async move {
                    fixture
                        .line
                        .call(
                            "storage_ids_between",
                            &format!("{request:?}, {from:?}, {to:?}"),
                            || Ok(vec![from.clone(), to.clone()]),
                        )
                        .await
                })
            }),
            ids: Box::new(move |filter, search| {
                let fixture = ids.clone();
                Box::pin(async move {
                    fixture
                        .line
                        .call("storage_ids", &format!("{filter:?}, {search:?}"), || {
                            Ok(fixture.rows.iter().map(|row| row.release.id.clone()).collect())
                        })
                        .await
                })
            }),
            upload_queue: Box::new(move || {
                fixed(&uploads.line, "subscribe_storage_upload_queue", uploads.upload_queue.clone())
            }),
            download_queue: Box::new(move || {
                fixed(
                    &downloads.line,
                    "subscribe_storage_download_queue",
                    downloads.download_queue.clone(),
                )
            }),
            output_queue: Box::new(move || {
                fixed(&outputs.line, "subscribe_storage_output_queue", outputs.output_queue.clone())
            }),
        }
    }

    pub fn reads(&self) -> StorageReads {
        let inspector = self.clone();
        let file = self.clone();
        let band = self.clone();
        let files = self.clone();
        StorageReads {
            inspector: Box::new(move || {
                detail(
                    &inspector.line,
                    "subscribe_storage_inspector",
                    &mut inspector.reads.lock().unwrap().inspector,
                )
            }),
            file: Box::new(move || {
                detail(&file.line, "subscribe_storage_file", &mut file.reads.lock().unwrap().file)
            }),
            release_band: Box::new(move || {
                detail(
                    &band.line,
                    "subscribe_release_storage_band",
                    &mut band.reads.lock().unwrap().release_band,
                )
            }),
            release_files: Box::new(move || {
                detail(
                    &files.line,
                    "subscribe_release_files",
                    &mut files.reads.lock().unwrap().release_files,
                )
            }),
        }
    }
}

fn offer_window(
    source: &PullQueue<ListViewDelivery<BridgeStorageRow>>,
    rows: &[BridgeStorageRow],
    first: u64,
    last: u64,
) {
    let start = (first as usize).min(rows.len());
    let end = (last as usize).saturating_add(1).min(rows.len());
    source.owe(Ok(ListViewDelivery { start, rows: rows[start..end].to_vec() }));
}

fn fixed<V: Send + 'static>(line: &OwedAnswers, name: &str, value: V) -> Arc<PulledValues<V>> {
    let source = PullQueue::new(line, name);
    source.owe(Ok(value));
    PulledValues::map(source, std::convert::identity)
}

fn detail<I: Send + std::fmt::Debug + 'static, V: Send + 'static>(
    line: &OwedAnswers,
    name: &str,
    opened: &mut Option<DetailSource<I, V>>,
) -> KeyedDetailQuery<I, V> {
    let source = PullQueue::new(line, name);
    *opened = Some(source.clone());
    let name = format!("{name}.set_request");
    let line = line.clone();
    KeyedDetailQuery {
        set_id: Box::new(move |id| line.record(&RecordedCall::new(&name, &format!("{id:?}")))),
        values: PulledValues::map(source, std::convert::identity),
    }
}

pub struct FakeDeviceStorage {
    pub usage: Arc<PullQueue<bae_gpui_bae_kit::BridgeDeviceStorage>>,
}

impl FakeDeviceStorage {
    pub fn new(line: &OwedAnswers) -> Self {
        Self { usage: PullQueue::new(line, "subscribe_device_storage") }
    }

    pub fn subscribe(&self) -> Arc<PulledValues<bae_gpui_bae_kit::BridgeDeviceStorage>> {
        PulledValues::map(self.usage.clone(), std::convert::identity)
    }
}

pub struct FakeStorageSetupRun {
    pub steps: Arc<crate::FakeStream<bae_gpui_bae_kit::BridgeStorageSetupChange>>,
    pub finishing: Arc<PullQueue<bool>>,
    phase: Mutex<SetupPhase>,
}

impl FakeStorageSetupRun {
    pub fn new(line: &OwedAnswers) -> Arc<Self> {
        line.record_infallible("new_storage_setup_run");
        Arc::new(Self {
            steps: crate::FakeStream::new(line, "feed_setup_steps"),
            finishing: PullQueue::stream(line, "subscribe_storage_finishing"),
            phase: Mutex::new(SetupPhase::Checking),
        })
    }
}

#[derive(Clone, Copy)]
enum SetupPhase {
    Checking,
    Undoing,
    Finishing,
    Finished,
}

impl FakeStorageSetupRun {
    pub fn finish_setup(&self) {
        let mut phase = self.phase.lock().unwrap();
        if matches!(*phase, SetupPhase::Checking) {
            *phase = SetupPhase::Finishing;
            self.finishing.owe(Ok(true));
        }
    }

    pub(super) fn cancel(&self) -> bae_gpui_bae_kit::BridgeSetupCancellation {
        use bae_gpui_bae_kit::BridgeSetupCancellation as Outcome;
        let mut phase = self.phase.lock().unwrap();
        match *phase {
            SetupPhase::Checking | SetupPhase::Undoing => {
                *phase = SetupPhase::Undoing;
                Outcome::Undoing
            }
            SetupPhase::Finishing => Outcome::Finishing,
            SetupPhase::Finished => Outcome::NoSetup,
        }
    }

    pub(super) fn complete(&self) -> Result<(), bae_gpui_bae_kit::BridgeError> {
        let previous = std::mem::replace(&mut *self.phase.lock().unwrap(), SetupPhase::Finished);
        match previous {
            SetupPhase::Undoing => Err(bae_gpui_bae_kit::BridgeError::Cancelled),
            SetupPhase::Finished => {
                Err(bae_gpui_bae_kit::BridgeError::internal("The fixture used a setup run twice"))
            }
            SetupPhase::Checking | SetupPhase::Finishing => Ok(()),
        }
    }
}

impl bae_gpui_bae_kit_services::StorageSetupRun for FakeStorageSetupRun {
    type Steps = crate::FakeStream<bae_gpui_bae_kit::BridgeStorageSetupChange>;

    fn feed_steps(&self) -> Arc<Self::Steps> {
        self.steps.clone()
    }

    fn subscribe_finishing(&self) -> Arc<PulledValues<bool>> {
        PulledValues::map(self.finishing.clone(), std::convert::identity)
    }
}
