use std::sync::{Arc, Mutex};

use bae_gpui_bae_kit::{
    BridgeError, BridgeFile, BridgeReleaseFilesRequest, BridgeReleaseQueueRun,
    BridgeReleaseStorageBand, BridgeStorageInspector, BridgeStorageRow, BridgeStorageSelection,
    BridgeTransfersListCountExtra, BridgeUploadQueueRun,
};
use bae_gpui_bae_kit_services::{
    KeyedDetailDelivery, KeyedDetailQuery, LibraryListCount, StorageListRequest,
    StorageManagerReads, StorageReads, StorageSelectionQuery,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{
    list_reads::{fixed, live_list_reads, Changes},
    pull_queue::detail_values,
    OwedAnswers, PullQueue, RecordedCall,
};

type DetailSource<I, V> = Arc<PullQueue<KeyedDetailDelivery<I, V>>>;

#[derive(Default)]
struct Reads {
    selection: Option<Arc<PullQueue<BridgeStorageSelection>>>,
    inspector: Option<DetailSource<String, BridgeStorageInspector>>,
    file: Option<DetailSource<String, BridgeFile>>,
    release_band: Option<DetailSource<String, BridgeReleaseStorageBand>>,
    release_files: Option<DetailSource<BridgeReleaseFilesRequest, Vec<BridgeFile>>>,
    download_queue: Option<Arc<PullQueue<Option<BridgeReleaseQueueRun>>>>,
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
    /// The rows the list answers a request with, in place of `rows`.
    pub answers: Option<Answers>,
    /// The error the list's next count read answers with.
    pub count_failure: Arc<Mutex<Option<BridgeError>>>,
}

/// The rows a test has the list answer each request with.
pub type Answers = Arc<dyn Fn(&StorageListRequest) -> Vec<BridgeStorageRow> + Send + Sync>;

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
            answers: None,
            count_failure: Arc::default(),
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

    /// The download queue's read, which pushes each later value of the queue.
    pub fn download_queue_read(&self) -> Arc<PullQueue<Option<BridgeReleaseQueueRun>>> {
        let reads = self.reads.lock().unwrap();
        reads.download_queue.clone().expect("The test opened the download queue")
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
                let rows = match &list.answers {
                    Some(answers) => answers(&request),
                    None => list.rows.clone(),
                };
                let count = LibraryListCount {
                    rows: rows.len(),
                    items: rows.len(),
                    extra: BridgeTransfersListCountExtra::Storage {
                        total_size: list.total_size,
                        searching: !request.search.is_empty(),
                    },
                };
                let key = format!("{request:?}");
                let rows = Arc::<[BridgeStorageRow]>::from(rows);
                let failure = list.count_failure.clone();
                live_list_reads(
                    &list.line,
                    &Changes::default(),
                    "storage_list",
                    key,
                    move || Ok(rows.clone()),
                    |_, _, _: &[()]| Vec::new(),
                    move || failure.lock().unwrap().take().map_or_else(|| Ok(count.clone()), Err),
                    None,
                )
            }),
            selection: Box::new(move |filter, search| {
                let source = PullQueue::with_arguments(
                    &selection.line,
                    "subscribe_storage_selection",
                    &format!("{filter:?}, {search:?}"),
                );
                selection.reads.lock().unwrap().selection = Some(source.clone());
                let line = selection.line.clone();
                let read = source.clone();
                let values = PulledValues::map(source, std::convert::identity);
                StorageSelectionQuery {
                    set_selected: Box::new(move |ids| {
                        line.record(&RecordedCall::new(
                            "storage_selection.set_selected",
                            &format!("{ids:?}"),
                        ))?;
                        // Core answers each selection it is told of.
                        read.expect_answer();
                        Ok(())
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
                let queue = Ok(uploads.upload_queue.clone());
                fixed(&uploads.line, "subscribe_storage_upload_queue", "", queue)
            }),
            download_queue: Box::new(move || {
                let name = "subscribe_storage_download_queue";
                let source = PullQueue::with_arguments(&downloads.line, name, "");
                source.owe(Ok(downloads.download_queue.clone()));
                downloads.reads.lock().unwrap().download_queue = Some(source.clone());
                PulledValues::map(source, std::convert::identity)
            }),
            output_queue: Box::new(move || {
                let queue = Ok(outputs.output_queue.clone());
                fixed(&outputs.line, "subscribe_storage_output_queue", "", queue)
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

fn detail<I: Clone + PartialEq + Send + std::fmt::Debug + 'static, V: Send + 'static>(
    line: &OwedAnswers,
    name: &str,
    opened: &mut Option<DetailSource<I, V>>,
) -> KeyedDetailQuery<I, V> {
    let source = PullQueue::new(line, name);
    *opened = Some(source.clone());
    let name = format!("{name}.set_request");
    let line = line.clone();
    let awaiting = Arc::new(Mutex::new(None));
    let (read, requested) = (source.clone(), awaiting.clone());
    KeyedDetailQuery {
        set_id: Box::new(move |id: I| {
            line.record(&RecordedCall::new(&name, &format!("{id:?}")))?;
            // The read owes an answer to this request, whatever it answered before.
            *requested.lock().unwrap() = Some(id);
            read.expect_answer();
            Ok(())
        }),
        values: detail_values(source, awaiting),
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
            finishing: PullQueue::new(line, "subscribe_storage_finishing"),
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
