use std::{
    cell::RefCell,
    rc::Rc,
    sync::{Arc, Weak},
};

use bae_gpui_bae_kit::{
    BridgeError, BridgeFolderReleaseDecisionKey, BridgeFolderScanAlert, BridgeFolderScans,
    BridgeImportCounts, BridgeScanningFolder,
};
use bae_gpui_bae_kit_services::{ImportAnswer, ImportFolderScansQuery, ImportFoldersHandle};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{FakeAnswers, OwedAnswers, PullQueue, RecordedCall};

type Queue<V> = RefCell<Weak<PullQueue<V>>>;

/// The watched folders' reads and commands. A test owes each read's values, and each command
/// is recorded on the line.
#[derive(Default)]
pub struct FakeImportFolders {
    line: OwedAnswers,
    scans: Queue<BridgeFolderScans>,
    scanning: Queue<Vec<BridgeScanningFolder>>,
    counts: Queue<BridgeImportCounts>,
    raised: RefCell<Vec<Vec<BridgeFolderScanAlert>>>,
    /// The failure the next adds answer with.
    pub add_failure: RefCell<Option<BridgeError>>,
    /// The key each folder's combination answers with.
    pub combined: RefCell<FakeAnswers<BridgeFolderReleaseDecisionKey, Vec<u8>>>,
}

fn owe<V>(queue: &Queue<V>, value: V) {
    queue.borrow().upgrade().expect("the store follows the read").owe(Ok(value));
}

fn follow<V: Send + 'static>(
    queue: &Queue<V>,
    line: &OwedAnswers,
    name: &str,
) -> (Arc<PullQueue<V>>, Arc<PulledValues<V>>) {
    let source = PullQueue::new(line, name);
    queue.replace(Arc::downgrade(&source));
    (source.clone(), PulledValues::map(source, std::convert::identity))
}

impl FakeImportFolders {
    pub fn new(line: OwedAnswers) -> Rc<Self> {
        Rc::new(Self { line, ..Self::default() })
    }

    pub fn owe_scans(&self, scans: BridgeFolderScans) {
        owe(&self.scans, scans);
    }

    pub fn owe_scanning_folders(&self, folders: Vec<BridgeScanningFolder>) {
        owe(&self.scanning, folders);
    }

    pub fn owe_import_counts(&self, counts: BridgeImportCounts) {
        owe(&self.counts, counts);
    }

    /// Every list of raised alerts the folder scans were handed, in order.
    pub fn raised(&self) -> Vec<Vec<BridgeFolderScanAlert>> {
        self.raised.borrow().clone()
    }

    pub fn handle(self: &Rc<Self>) -> ImportFoldersHandle {
        let scans = self.clone();
        let scanning = self.clone();
        let counts = self.clone();
        let add = self.clone();
        let remove = self.clone();
        let refresh = self.clone();
        let combine = self.clone();
        let separate = self.clone();
        let identification = self.clone();
        let imports = self.clone();
        ImportFoldersHandle {
            folder_scans: Box::new(move || {
                let (_, values) = follow(&scans.scans, &scans.line, "subscribe_folder_scans");
                let fake = scans.clone();
                ImportFolderScansQuery {
                    set_raised: Box::new(move |raised| {
                        fake.line.record(&RecordedCall::new(
                            "folder_scans.set_raised",
                            &format!("{raised:?}"),
                        ))?;
                        fake.raised.borrow_mut().push(raised);
                        Ok(())
                    }),
                    values,
                }
            }),
            scanning_folders: Box::new(move || {
                follow(&scanning.scanning, &scanning.line, "subscribe_scanning_folders").1
            }),
            import_counts: Box::new(move || {
                follow(&counts.counts, &counts.line, "subscribe_import_counts").1
            }),
            add_watched_folder: Box::new(move |path| {
                let failure = add.add_failure.borrow().clone();
                add.call("add_watched_folder", format!("{path:?}"), failure.map_or(Ok(()), Err))
            }),
            remove_watched_folder: Box::new(move |path| {
                remove.call("remove_watched_folder", format!("{path:?}"), Ok(()))
            }),
            refresh_watched_folder: Box::new(move |path| {
                refresh.call("refresh_watched_folder", format!("{path:?}"), Ok(()))
            }),
            combine_folder: Box::new(move |key| {
                let answer =
                    combine.combined.borrow().get("combine_folder", &key).and_then(|answers| {
                        crate::import_list::first_of(answers, "combine_folder")
                    });
                combine.call("combine_folder", format!("{key:?}"), answer)
            }),
            separate_candidate: Box::new(move |key| {
                separate.call("separate_candidate", format!("{key:?}"), Ok(()))
            }),
            cancel_all_identification: Box::new(move || {
                identification.call("cancel_all_identification", String::new(), Ok(()))
            }),
            cancel_all_imports: Box::new(move || {
                imports.line.record_infallible("cancel_all_imports");
            }),
        }
    }

    fn call<V: 'static>(
        &self,
        name: &'static str,
        arguments: String,
        answer: Result<V, BridgeError>,
    ) -> ImportAnswer<V> {
        let line = self.line.clone();
        Box::pin(async move { line.call(name, &arguments, || answer).await })
    }
}
