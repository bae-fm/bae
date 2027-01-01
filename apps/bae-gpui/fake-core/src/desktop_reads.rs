use std::sync::{Arc, Mutex, Weak};

use bae_gpui_bae_kit::{
    BridgeFolderScans, BridgeImportCounts, BridgeImportFastValueChange, BridgeKeptLibrary,
    BridgeScanningFolder, BridgeSubsonicView, BridgeTransfersFastValueChange, ShareChange,
};
use bae_gpui_bae_kit_store::PulledValues;
use bae_gpui_services::desktop_subscriptions::DesktopSources;

use crate::session_read::SessionRead;
use crate::{FakeStream, OwedAnswers};

type Transfers = FakeStream<BridgeTransfersFastValueChange>;
type Percents = FakeStream<BridgeImportFastValueChange>;
type Shares = FakeStream<ShareChange>;
/// The newest source of one stream, which the test owes.
type Newest<S> = Mutex<Weak<S>>;

/// The reads that [`DesktopSubscriptions`](bae_gpui_services::desktop_subscriptions) follows.
/// The watched folders' and imports' reads first answer as an empty library's do, and a test owes
/// what they answer after. A test owes each stream's values.
pub struct FakeDesktopReads {
    line: OwedAnswers,
    scans: Mutex<SessionRead<BridgeFolderScans>>,
    scanning: Mutex<SessionRead<Vec<BridgeScanningFolder>>>,
    counts: Mutex<SessionRead<BridgeImportCounts>>,
    import_percents: Newest<Percents>,
    scan_shares: Newest<Percents>,
    scan_counts: Newest<Percents>,
    export_percents: Newest<Transfers>,
    track_save_shares: Newest<Shares>,
    upload_file_shares: Newest<Transfers>,
    pin_file_shares: Newest<Transfers>,
    move_releases: Newest<Transfers>,
    move_file_shares: Newest<Transfers>,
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
        Arc::new(Self {
            line,
            scans: Mutex::new(SessionRead::new(Ok(BridgeFolderScans {
                statuses: Vec::new(),
                has_problem: false,
                scanning: false,
            }))),
            scanning: Mutex::new(SessionRead::new(Ok(Vec::new()))),
            counts: Mutex::new(SessionRead::new(Ok(BridgeImportCounts {
                identified: 0,
                admitted: 0,
                identified_fraction: 0.0,
                imports_in_flight: 0,
            }))),
            import_percents: Newest::default(),
            scan_shares: Newest::default(),
            scan_counts: Newest::default(),
            export_percents: Newest::default(),
            track_save_shares: Newest::default(),
            upload_file_shares: Newest::default(),
            pin_file_shares: Newest::default(),
            move_releases: Newest::default(),
            move_file_shares: Newest::default(),
        })
    }

    pub(super) fn sources(
        self: &Arc<Self>,
        subsonic: Arc<PulledValues<BridgeSubsonicView>>,
        kept_library: Arc<PulledValues<BridgeKeptLibrary>>,
    ) -> DesktopSources<Transfers, Percents, Shares> {
        let line = &self.line;
        DesktopSources {
            folder_scans: self.scans.lock().unwrap().subscribe(line, "subscribe_folder_scans"),
            scanning_folders: self
                .scanning
                .lock()
                .unwrap()
                .subscribe(line, "subscribe_scanning_folders"),
            import_counts: self.counts.lock().unwrap().subscribe(line, "subscribe_import_counts"),
            subsonic,
            kept_library,
            import_percents: stream(&self.import_percents, line, "feed_import_percents"),
            scan_shares: stream(&self.scan_shares, line, "feed_folder_scan_counts.shares"),
            scan_counts: stream(&self.scan_counts, line, "feed_folder_scan_counts.counts"),
            export_percents: stream(&self.export_percents, line, "feed_export_percents"),
            track_save_shares: stream(&self.track_save_shares, line, "feed_track_save_shares"),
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
        self.scans.lock().unwrap().publish(scans);
    }

    pub fn owe_import_counts(&self, counts: BridgeImportCounts) {
        self.counts.lock().unwrap().publish(counts);
    }

    pub fn import_percents(&self) -> Arc<Percents> {
        followed(&self.import_percents)
    }

    /// The stream of the folder scans' shares, which the rings follow.
    pub fn scan_shares(&self) -> Arc<Percents> {
        followed(&self.scan_shares)
    }

    /// The stream of the folder scans' counts, which the scan popover follows.
    pub fn scan_counts(&self) -> Arc<Percents> {
        followed(&self.scan_counts)
    }

    pub fn export_percents(&self) -> Arc<Transfers> {
        followed(&self.export_percents)
    }

    /// The stream of the running track saves' shares, which the rows follow.
    pub fn track_save_shares(&self) -> Arc<Shares> {
        followed(&self.track_save_shares)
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
