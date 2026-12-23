use std::{
    cell::RefCell,
    rc::Rc,
    sync::{Arc, Weak},
};

use bae_gpui_bae_kit::{
    BridgeFolderScanAlert, BridgeFolderScans, BridgeImportCounts, BridgeScanningFolder,
};
use bae_gpui_bae_kit_services::{ImportFolderScansQuery, ImportFoldersHandle};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{OwedAnswers, PullQueue, RecordedCall};

type Queue<V> = RefCell<Weak<PullQueue<V>>>;

/// The watched folders' reads. A test owes each read's values, and the alerts the scans' read
/// takes are recorded on the line.
#[derive(Default)]
pub struct FakeImportFolders {
    line: OwedAnswers,
    scans: Queue<BridgeFolderScans>,
    scanning: Queue<Vec<BridgeScanningFolder>>,
    counts: Queue<BridgeImportCounts>,
    raised: RefCell<Vec<Vec<BridgeFolderScanAlert>>>,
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
        }
    }
}
