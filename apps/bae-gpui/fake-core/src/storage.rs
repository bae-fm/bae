use std::sync::{Arc, Mutex};

use bae_gpui_bae_kit::{
    BridgeError, BridgeFile, BridgeImportFastValueChange, BridgeReleaseFilesRequest,
    BridgeReleaseQueueRun, BridgeReleaseStorageBand, BridgeSortDirection, BridgeStorageInspector,
    BridgeStorageInspectorRequest, BridgeStorageListExtension, BridgeStorageListRelease,
    BridgeStorageRow, BridgeStorageSelection, BridgeStorageSort, BridgeStorageSortField,
    BridgeTransfersFastValueChange, BridgeTransfersListCountExtra, BridgeUploadQueueRun,
    ShareChange,
};
use bae_gpui_bae_kit_services::{
    BesideRows, KeyedDetailDelivery, KeyedDetailQuery, LibraryListCount, StorageListRequest,
    StorageManagerReads, StorageReads, StorageSelectionQuery,
};
use bae_gpui_bae_kit_store::{FastStream, PulledValues};
use bae_gpui_services::desktop_subscriptions::DesktopSources;

use crate::{
    beside::{extend_beside, release_beside},
    list_reads::{fixed, live_list_reads, Changes},
    pull_queue::detail_values,
    OwedAnswers, PullQueue, RecordedCall,
};

type DetailSource<I, V> = Arc<PullQueue<KeyedDetailDelivery<I, V>>>;

#[derive(Default)]
struct Reads {
    selection: Option<Arc<PullQueue<BridgeStorageSelection>>>,
    inspector: Option<DetailSource<BridgeStorageInspectorRequest, BridgeStorageInspector>>,
    /// The request the inspector's read was set to last.
    inspector_request: Option<BridgeStorageInspectorRequest>,
    file: Option<DetailSource<String, BridgeFile>>,
    release_band: Option<DetailSource<String, BridgeReleaseStorageBand>>,
    release_files: Option<DetailSource<BridgeReleaseFilesRequest, Vec<BridgeFile>>>,
    upload_queue: Option<Arc<PullQueue<Option<BridgeUploadQueueRun>>>>,
    download_queue: Option<Arc<PullQueue<Option<BridgeReleaseQueueRun>>>>,
}

/// Script the bridge's storage answers while its subscriptions use the fake's delivery order.
#[derive(Clone)]
pub struct FakeStorage {
    line: OwedAnswers,
    reads: Arc<Mutex<Reads>>,
    /// The list's open reads, which answer again after each change.
    list_changes: Changes,
    pub rows: Vec<BridgeStorageRow>,
    pub total_size: u64,
    pub upload_queue: Option<BridgeUploadQueueRun>,
    pub download_queue: Option<BridgeReleaseQueueRun>,
    pub output_queue: Option<BridgeReleaseQueueRun>,
    /// The rows the list answers a request with, in place of `rows`.
    pub answers: Option<Answers>,
    /// The error the list's next count read answers with.
    pub count_failure: Arc<Mutex<Option<BridgeError>>>,
    /// How many releases the list counts, where it counts more than its reads answer.
    pub count: Option<usize>,
    /// Core's answer to each selection, in place of one the test owes.
    pub selections: Option<Selections>,
    /// What core answers a range from one release to another with; without it a range asked of
    /// core fails the test.
    pub ranges: Option<Ranges>,
    /// What the inspector reads of whichever release is selected alone, in place of an answer
    /// the test owes. The fake's list has each selected release, so with none or several
    /// selected the inspector reads none without it.
    pub inspected: Option<Result<BridgeStorageInspector, BridgeError>>,
    /// What the read of any file's details answers, in place of one the test owes.
    pub file_details: Option<Result<BridgeFile, BridgeError>>,
    /// Where the bytes of any release are, as its Storage sheet reads them, in place of an
    /// answer the test owes.
    pub release_band: Option<BridgeReleaseStorageBand>,
    /// The files of any release, in place of an answer the test owes.
    pub release_files: Option<Vec<BridgeFile>>,
    pub transfers: FakeTransferValues,
}

/// The values each of the library's transfer streams starts with.
#[derive(Clone, Default)]
pub struct FakeTransferValues {
    pub upload_releases: Vec<BridgeTransfersFastValueChange>,
    pub upload_total: Vec<BridgeTransfersFastValueChange>,
    pub upload_files: Vec<BridgeTransfersFastValueChange>,
    pub pin_releases: Vec<BridgeTransfersFastValueChange>,
    pub pin_files: Vec<BridgeTransfersFastValueChange>,
    pub move_releases: Vec<BridgeTransfersFastValueChange>,
    pub move_files: Vec<BridgeTransfersFastValueChange>,
}

type FastTransfers = crate::FakeStream<BridgeTransfersFastValueChange>;

impl FakeTransferValues {
    /// Owes the library's upload and pin streams their values.
    pub(crate) fn start_library(&self, outbox: &crate::FakeOutbox, pins: &FastTransfers) {
        start(&outbox.releases, &self.upload_releases);
        start(&outbox.total, &self.upload_total);
        start(pins, &self.pin_releases);
    }

    /// Owes the desktop's file and move streams their values.
    pub(crate) fn start_desktop<I, S>(&self, sources: &DesktopSources<FastTransfers, I, S>)
    where
        I: FastStream<Change = BridgeImportFastValueChange>,
        S: FastStream<Change = ShareChange>,
    {
        start(&sources.upload_file_shares, &self.upload_files);
        start(&sources.pin_file_shares, &self.pin_files);
        start(&sources.move_releases, &self.move_releases);
        start(&sources.move_file_shares, &self.move_files);
    }
}

/// Owe `stream` the values it starts with, where it has any.
fn start(stream: &FastTransfers, values: &[BridgeTransfersFastValueChange]) {
    if !values.is_empty() {
        stream.owe(Ok(values.to_vec()));
    }
}

/// Gives the fake storage of an opening library what it shows.
pub type StockStorage = Arc<dyn Fn(&mut FakeStorage) + Send + Sync>;

/// Core's answer to a selection of these releases.
pub type Selections = Arc<dyn Fn(&[String]) -> BridgeStorageSelection + Send + Sync>;

/// Core's answer to the range from the first release to the second.
pub type Ranges = Arc<dyn Fn(&str, &str) -> Vec<String> + Send + Sync>;

/// The rows a test has the list answer each request with.
pub type Answers = Arc<dyn Fn(&StorageListRequest) -> Vec<BridgeStorageRow> + Send + Sync>;

impl FakeStorage {
    pub fn new(line: OwedAnswers) -> Self {
        Self {
            line,
            reads: Arc::default(),
            list_changes: Changes::default(),
            rows: Vec::new(),
            total_size: 0,
            upload_queue: None,
            download_queue: None,
            output_queue: None,
            answers: None,
            count_failure: Arc::default(),
            count: None,
            selections: None,
            ranges: None,
            inspected: None,
            file_details: None,
            release_band: None,
            release_files: None,
            transfers: FakeTransferValues::default(),
        }
    }

    /// The storage of an opening library, which `stock` fills where there is one.
    pub(crate) fn stocked(line: OwedAnswers, stock: Option<&StockStorage>) -> Self {
        let mut storage = Self::new(line);
        if let Some(stock) = stock {
            stock(&mut storage);
        }
        storage
    }

    /// The library changed: the list's open reads answer again.
    pub fn list_changed(&self) {
        self.list_changes.changed();
    }

    pub fn selection_read(&self) -> Arc<PullQueue<BridgeStorageSelection>> {
        self.reads.lock().unwrap().selection.clone().expect("The test opened a selection")
    }

    pub fn inspector_read(
        &self,
    ) -> DetailSource<BridgeStorageInspectorRequest, BridgeStorageInspector> {
        self.reads.lock().unwrap().inspector.clone().expect("The test opened an inspector")
    }

    /// The request the inspector's read was set to last.
    pub fn inspector_request(&self) -> BridgeStorageInspectorRequest {
        self.reads.lock().unwrap().inspector_request.clone().expect("The inspector asked core")
    }

    /// Owe the inspector's read the answer `release` to the request it was set to last.
    pub fn answer_inspector(&self, release: Option<BridgeStorageInspector>) {
        let id = Some(self.inspector_request());
        self.inspector_read().owe(Ok(KeyedDetailDelivery { id, value: release }));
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

    /// The upload queue's read, which pushes each later value of the queue.
    pub fn upload_queue_read(&self) -> Arc<PullQueue<Option<BridgeUploadQueueRun>>> {
        let reads = self.reads.lock().unwrap();
        reads.upload_queue.clone().expect("The test opened the upload queue")
    }

    /// The download queue's read, which pushes each later value of the queue.
    pub fn download_queue_read(&self) -> Arc<PullQueue<Option<BridgeReleaseQueueRun>>> {
        let reads = self.reads.lock().unwrap();
        reads.download_queue.clone().expect("The test opened the download queue")
    }

    /// The releases the list under `request` shows, as they are when asked.
    fn listed(&self, request: &StorageListRequest) -> Vec<BridgeStorageRow> {
        match &self.answers {
            Some(answers) => answers(request),
            None => self.rows.clone(),
        }
    }

    /// Each release the list under `request` shows, and where.
    fn listed_releases(&self, request: &StorageListRequest) -> Vec<BridgeStorageListRelease> {
        self.listed(request)
            .into_iter()
            .zip(0..)
            .map(|(row, position)| BridgeStorageListRelease {
                release_id: row.release.id,
                position,
            })
            .collect()
    }

    pub fn manager_reads(&self) -> StorageManagerReads {
        let list = self.clone();
        let selection = self.clone();
        let ranged = self.clone();
        let beside = self.clone();
        let extensions = self.clone();
        let position = self.clone();
        let ids = self.clone();
        let uploads = self.clone();
        let downloads = self.clone();
        let outputs = self.clone();
        StorageManagerReads {
            list: Box::new(move |request| {
                // Each answer takes the rows as they are then.
                let (fake, asked) = (list.clone(), request.clone());
                let rows = Arc::new(move || Arc::<[BridgeStorageRow]>::from(fake.listed(&asked)));
                let counted = rows.clone();
                let (count, total_size) = (list.count, list.total_size);
                let searching = !request.search.is_empty();
                let key = format!("{request:?}");
                let failure = list.count_failure.clone();
                live_list_reads(
                    &list.line,
                    &list.list_changes,
                    "storage_list",
                    key,
                    move || Ok(rows()),
                    |_, _, _: &[()]| BesideRows::Nothing,
                    move || {
                        if let Some(error) = failure.lock().unwrap().take() {
                            return Err(error);
                        }
                        let count = count.unwrap_or_else(|| counted().len());
                        Ok(LibraryListCount {
                            rows: count,
                            items: count,
                            extra: BridgeTransfersListCountExtra::Storage { total_size, searching },
                        })
                    },
                    None,
                    None,
                    Some(PartialEq::eq),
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
                let selections = selection.selections.clone();
                let values = PulledValues::map(source, std::convert::identity);
                StorageSelectionQuery {
                    set_selected: Box::new(move |ids| {
                        line.record(&RecordedCall::new(
                            "storage_selection.set_selected",
                            &format!("{ids:?}"),
                        ))?;
                        // Core answers each selection it is told of.
                        read.expect_answer();
                        if let Some(answer) = &selections {
                            read.owe(Ok(answer(&ids)));
                        }
                        Ok(())
                    }),
                    values,
                }
            }),
            ids_between: Box::new(move |request, from, to| {
                let fixture = ranged.clone();
                Box::pin(async move {
                    let arguments = format!("{request:?}, {from:?}, {to:?}");
                    let answer = fixture.ranges.as_ref().map(|range| Ok(range(&from, &to)));
                    fixture.line.answer("storage_ids_between", &arguments, &answer).await
                })
            }),
            release_beside: Box::new(move |request, releases, top, upward| {
                let fixture = beside.clone();
                Box::pin(async move {
                    let arguments = format!("{:?}", (&request, &releases, top, upward));
                    let listed = fixture.listed_releases(&request);
                    let found = release_beside(
                        &listed,
                        |release| releases.contains(&release.release_id),
                        |release| release.position,
                        top,
                        upward,
                    );
                    fixture.line.call("storage_release_beside", &arguments, || Ok(found)).await
                })
            }),
            extend_beside: Box::new(move |request, releases, anchor, top, upward| {
                let fixture = extensions.clone();
                Box::pin(async move {
                    let arguments = format!("{:?}", (&request, &releases, &anchor, top, upward));
                    let found = extend_beside(
                        &fixture.listed_releases(&request),
                        |release| releases.contains(&release.release_id),
                        |release| anchor.as_ref() == Some(&release.release_id),
                        |release| release.position,
                        top,
                        upward,
                    )
                    .map(|(release, range)| BridgeStorageListExtension {
                        release,
                        range: range.into_iter().map(|release| release.release_id).collect(),
                        // The GPUI app takes no release out: its range replaces the selection.
                        left: None,
                    });
                    fixture.line.call("storage_extend_beside", &arguments, || Ok(found)).await
                })
            }),
            release_position: Box::new(move |request, release| {
                let fixture = position.clone();
                Box::pin(async move {
                    let arguments = format!("{:?}", (&request, &release));
                    let found = fixture
                        .listed(&request)
                        .into_iter()
                        .zip(0..)
                        .find(|(row, _)| row.release.id == release)
                        .map(|(_, position)| position);
                    fixture.line.call("storage_release_position", &arguments, || Ok(found)).await
                })
            }),
            ids: Box::new(move |filter, search| {
                let fixture = ids.clone();
                Box::pin(async move {
                    let arguments = format!("{filter:?}, {search:?}");
                    // The releases the list shows, in any sort: the store keeps them as a set.
                    let sort = BridgeStorageSort {
                        field: BridgeStorageSortField::AlbumTitle,
                        direction: BridgeSortDirection::Ascending,
                    };
                    let listed = fixture.listed(&StorageListRequest { filter, sort, search });
                    let ids = listed.into_iter().map(|row| row.release.id).collect();
                    fixture.line.call("storage_ids", &arguments, || Ok(ids)).await
                })
            }),
            upload_queue: Box::new(move || {
                let name = "subscribe_storage_upload_queue";
                let source = PullQueue::with_arguments(&uploads.line, name, "");
                source.owe(Ok(uploads.upload_queue.clone()));
                uploads.reads.lock().unwrap().upload_queue = Some(source.clone());
                PulledValues::map(source, std::convert::identity)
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
                let (inspected, reads) = (inspector.inspected.clone(), inspector.reads.clone());
                keyed(
                    &inspector.line,
                    "subscribe_storage_inspector",
                    &mut inspector.reads.lock().unwrap().inspector,
                    |request: &BridgeStorageInspectorRequest| format!("{:?}", request.selected),
                    move |request: &BridgeStorageInspectorRequest| {
                        reads.lock().unwrap().inspector_request = Some(request.clone());
                        match request.selected.as_slice() {
                            [release] => inspected.clone().map(|answered| {
                                answered.map(|inspector| {
                                    let release_id = release.clone();
                                    Some(BridgeStorageInspector { release_id, ..inspector })
                                })
                            }),
                            _ => Some(Ok(None)),
                        }
                    },
                )
            }),
            file: Box::new(move || {
                let opened = &mut file.reads.lock().unwrap().file;
                detail(&file.line, "subscribe_storage_file", opened, file.file_details.clone())
            }),
            release_band: Box::new(move || {
                detail(
                    &band.line,
                    "subscribe_release_storage_band",
                    &mut band.reads.lock().unwrap().release_band,
                    band.release_band.clone().map(Ok),
                )
            }),
            release_files: Box::new(move || {
                detail(
                    &files.line,
                    "subscribe_release_files",
                    &mut files.reads.lock().unwrap().release_files,
                    files.release_files.clone().map(Ok),
                )
            }),
        }
    }
}

/// A keyed read, which answers each request with `answered` where the fake has it.
fn detail<I, V>(
    line: &OwedAnswers,
    name: &str,
    opened: &mut Option<DetailSource<I, V>>,
    answered: Option<Result<V, BridgeError>>,
) -> KeyedDetailQuery<I, V>
where
    I: Clone + PartialEq + Send + std::fmt::Debug + 'static,
    V: Clone + Send + Sync + 'static,
{
    keyed(
        line,
        name,
        opened,
        |id: &I| format!("{id:?}"),
        move |_| answered.clone().map(|answered| answered.map(Some)),
    )
}

/// A keyed read, which records each request as `described` words it and answers it with what
/// `answered` gives for it, where it gives anything.
fn keyed<I, V>(
    line: &OwedAnswers,
    name: &str,
    opened: &mut Option<DetailSource<I, V>>,
    described: impl Fn(&I) -> String + 'static,
    answered: impl Fn(&I) -> Option<Result<Option<V>, BridgeError>> + 'static,
) -> KeyedDetailQuery<I, V>
where
    I: Clone + PartialEq + Send + std::fmt::Debug + 'static,
    V: Clone + Send + Sync + 'static,
{
    let source = PullQueue::new(line, name);
    *opened = Some(source.clone());
    let name = format!("{name}.set_request");
    let line = line.clone();
    let awaiting = Arc::new(Mutex::new(None));
    let (read, requested) = (source.clone(), awaiting.clone());
    KeyedDetailQuery {
        set_id: Box::new(move |id: I| {
            line.record(&RecordedCall::new(&name, &described(&id)))?;
            // The read owes an answer to this request, whatever it answered before.
            *requested.lock().unwrap() = Some(id.clone());
            read.expect_answer();
            if let Some(answered) = answered(&id) {
                let delivered = |value| KeyedDetailDelivery { id: Some(id), value };
                read.owe(answered.map(delivered));
            }
            Ok(())
        }),
        values: detail_values(source, awaiting),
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
    /// Reports `step`. As core does, the run answers whether it is past its last point to stop
    /// once it has reported a step.
    pub fn report(&self, step: bae_gpui_bae_kit::BridgeStorageSetupProgress) {
        let change = bae_gpui_bae_kit::BridgeStorageSetupChange { key: vec![], value: Some(step) };
        self.steps.owe(Ok(vec![change]));
        self.finishing.owe(Ok(false));
    }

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
