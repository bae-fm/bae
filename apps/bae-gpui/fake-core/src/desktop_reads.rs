use std::sync::{Arc, Mutex, Weak};

use bae_gpui_bae_kit::{
    BridgeFolderScanAlert, BridgeFolderScans, BridgeImportCounts, BridgeImportFastValueChange,
    BridgeScanningFolder, BridgeSubsonicView, BridgeTransfersFastValueChange,
};
use bae_gpui_bae_kit_store::PulledValues;
use bae_gpui_services::desktop_subscriptions::{DesktopSources, ImportFolderScansQuery};

use crate::{FakeStream, OwedAnswers, PullQueue, RecordedCall};

type Transfers = FakeStream<BridgeTransfersFastValueChange>;
type Percents = FakeStream<BridgeImportFastValueChange>;
/// The newest source of one read, which the test owes.
type Newest<S> = Mutex<Weak<S>>;

/// The reads that [`DesktopSubscriptions`](bae_gpui_services::desktop_subscriptions) follows.
/// The watched folders' and imports' reads first answer as an empty library's do, and a test owes
/// what they answer after. A test owes each stream's values. The alerts the scans' read takes are
/// recorded on the line.
#[derive(Default)]
pub struct FakeDesktopReads {
    line: OwedAnswers,
    scans: Newest<PullQueue<BridgeFolderScans>>,
    scanning: Newest<PullQueue<Vec<BridgeScanningFolder>>>,
    counts: Newest<PullQueue<BridgeImportCounts>>,
    raised: Mutex<Vec<Vec<BridgeFolderScanAlert>>>,
    import_percents: Newest<Percents>,
    export_percents: Newest<Transfers>,
    upload_file_shares: Newest<Transfers>,
    pin_file_shares: Newest<Transfers>,
    move_releases: Newest<Transfers>,
    move_file_shares: Newest<Transfers>,
}

fn follow<V: Send + 'static>(
    newest: &Newest<PullQueue<V>>,
    line: &OwedAnswers,
    name: &str,
    first: V,
) -> Arc<PulledValues<V>> {
    let source = PullQueue::new(line, name);
    source.owe(Ok(first));
    *newest.lock().unwrap() = Arc::downgrade(&source);
    PulledValues::map(source, std::convert::identity)
}

fn stream<C>(newest: &Newest<FakeStream<C>>, line: &OwedAnswers, name: &str) -> Arc<FakeStream<C>> {
    let source = FakeStream::new(line, name);
    *newest.lock().unwrap() = Arc::downgrade(&source);
    source
}

fn followed<S>(newest: &Newest<S>) -> Arc<S> {
    newest.lock().unwrap().upgrade().expect("the subscriptions follow the read")
}

impl FakeDesktopReads {
    pub(super) fn new(line: OwedAnswers) -> Arc<Self> {
        Arc::new(Self { line, ..Self::default() })
    }

    pub(super) fn sources(
        self: &Arc<Self>,
        subsonic: Arc<PulledValues<BridgeSubsonicView>>,
    ) -> DesktopSources<Transfers, Percents> {
        let line = &self.line;
        let reads = self.clone();
        DesktopSources {
            folder_scans: ImportFolderScansQuery {
                set_raised: Box::new(move |raised| {
                    reads.line.record(&RecordedCall::new(
                        "folder_scans.set_raised",
                        &format!("{raised:?}"),
                    ))?;
                    reads.raised.lock().unwrap().push(raised);
                    Ok(())
                }),
                values: follow(
                    &self.scans,
                    line,
                    "subscribe_folder_scans",
                    BridgeFolderScans {
                        statuses: Vec::new(),
                        has_problem: false,
                        scanning: false,
                        alerts: Vec::new(),
                    },
                ),
            },
            scanning_folders: follow(
                &self.scanning,
                line,
                "subscribe_scanning_folders",
                Vec::new(),
            ),
            import_counts: follow(
                &self.counts,
                line,
                "subscribe_import_counts",
                BridgeImportCounts { identified: 0, admitted: 0, imports_in_flight: 0 },
            ),
            subsonic,
            import_percents: stream(&self.import_percents, line, "feed_import_percents"),
            export_percents: stream(&self.export_percents, line, "feed_export_percents"),
            upload_file_shares: stream(&self.upload_file_shares, line, "feed_upload_file_shares"),
            pin_file_shares: stream(&self.pin_file_shares, line, "feed_pin_file_shares"),
            move_releases: stream(&self.move_releases, line, "feed_move_to_this_device_transfers"),
            move_file_shares: stream(
                &self.move_file_shares,
                line,
                "feed_move_to_this_device_transfers.files",
            ),
        }
    }

    pub fn owe_scans(&self, scans: BridgeFolderScans) {
        followed(&self.scans).owe(Ok(scans));
    }

    pub fn owe_import_counts(&self, counts: BridgeImportCounts) {
        followed(&self.counts).owe(Ok(counts));
    }

    /// Every list of raised alerts the folder scans were handed, in order.
    pub fn raised(&self) -> Vec<Vec<BridgeFolderScanAlert>> {
        self.raised.lock().unwrap().clone()
    }

    pub fn import_percents(&self) -> Arc<Percents> {
        followed(&self.import_percents)
    }

    pub fn export_percents(&self) -> Arc<Transfers> {
        followed(&self.export_percents)
    }

    pub fn upload_file_shares(&self) -> Arc<Transfers> {
        followed(&self.upload_file_shares)
    }

    pub fn pin_file_shares(&self) -> Arc<Transfers> {
        followed(&self.pin_file_shares)
    }

    pub fn move_releases(&self) -> Arc<Transfers> {
        followed(&self.move_releases)
    }

    pub fn move_file_shares(&self) -> Arc<Transfers> {
        followed(&self.move_file_shares)
    }
}
