use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, ScanAlertWords},
    strings::Strings,
    BridgeError, BridgeFolderScanAlert, BridgeFolderScans, BridgeImportCounts,
    BridgeImportFastValueChange, BridgeScanningFolder,
};
use bae_gpui_bae_kit_services::{ImportErrorReporter, ImportFoldersHandle};
use bae_gpui_bae_kit_store::{
    follow_import_progress, Delivery, FastStream, LatestFeed, LatestStream, ScreenSubscription,
    UnansweredCount, ValueFollowing,
};
use gpui::{App, Context, Entity};

type SetRaised = dyn Fn(Vec<BridgeFolderScanAlert>) -> Result<(), BridgeError>;
type Alert = dyn Fn(DisplayError, &mut App);

/// What the open library follows about its watched folders and imports until it closes: each
/// folder's scan, the counts of the identifications and imports in flight, and how far each
/// running import has got.
pub struct ImportStore {
    strings: Entity<Strings>,
    report: ImportErrorReporter,
    alert: Rc<Alert>,
    folder_scans: Option<BridgeFolderScans>,
    scanning_folders: Vec<BridgeScanningFolder>,
    counts: Option<BridgeImportCounts>,
    raised: Vec<BridgeFolderScanAlert>,
    set_raised: Box<SetRaised>,
    percents: LatestStream<u32>,
    _percent_feed: LatestFeed<u32>,
    _scans_read: ScreenSubscription,
    _scanning_read: ScreenSubscription,
    _counts_read: ScreenSubscription,
}

impl ImportStore {
    /// `alert` shows a watched folder's problem on the app's alert.
    pub fn new(
        handle: &ImportFoldersHandle,
        percents: std::sync::Arc<impl FastStream<Change = BridgeImportFastValueChange>>,
        strings: Entity<Strings>,
        unanswered: &UnansweredCount,
        report: ImportErrorReporter,
        alert: impl Fn(DisplayError, &mut App) + 'static,
        on_cancel_error: impl Fn(BridgeError) + 'static,
        cx: &Context<Self>,
    ) -> Self {
        let report_feed = report.clone();
        let (percents, percent_feed) =
            follow_import_progress(percents, move |error, cx| report_feed(error, cx), cx);
        let scans = (handle.folder_scans)();
        let on_cancel_error: Rc<dyn Fn(BridgeError)> = Rc::new(on_cancel_error);
        let mut scans_read = ScreenSubscription::default();
        let cancel = on_cancel_error.clone();
        scans_read.start_with_context(
            scans.values,
            unanswered,
            cx,
            |store: &mut Self, answer, cx| match answer {
                Ok(scans) => store.apply_folder_scans(scans, cx),
                Err(error) => store.failed(error, cx),
            },
            |_| {},
            move |error| cancel(error),
        );
        let mut scanning_read = ScreenSubscription::default();
        let cancel = on_cancel_error.clone();
        scanning_read.start_with_context(
            (handle.scanning_folders)(),
            unanswered,
            cx,
            |store: &mut Self, answer, cx| match answer {
                Ok(folders) if store.scanning_folders != folders => {
                    store.scanning_folders = folders;
                    Delivery::Changed
                }
                Ok(_) => Delivery::Unchanged,
                Err(error) => store.failed(error, cx),
            },
            |_| {},
            move |error| cancel(error),
        );
        let mut counts_read = ScreenSubscription::default();
        counts_read.start_with_context(
            (handle.import_counts)(),
            unanswered,
            cx,
            |store: &mut Self, answer, cx| match answer {
                Ok(counts) if store.counts.as_ref() != Some(&counts) => {
                    store.counts = Some(counts);
                    Delivery::Changed
                }
                Ok(_) => Delivery::Unchanged,
                Err(error) => store.failed(error, cx),
            },
            |_| {},
            move |error| on_cancel_error(error),
        );
        Self {
            strings,
            report,
            alert: Rc::new(alert),
            folder_scans: None,
            scanning_folders: Vec::new(),
            counts: None,
            raised: Vec::new(),
            set_raised: scans.set_raised,
            percents,
            _percent_feed: percent_feed,
            _scans_read: scans_read,
            _scanning_read: scanning_read,
            _counts_read: counts_read,
        }
    }

    pub fn folder_scans(&self) -> Option<&BridgeFolderScans> {
        self.folder_scans.as_ref()
    }

    pub fn scanning_folders(&self) -> &[BridgeScanningFolder] {
        &self.scanning_folders
    }

    pub fn counts(&self) -> Option<&BridgeImportCounts> {
        self.counts.as_ref()
    }

    /// Follow how far the running import of the candidate at `key` has got.
    pub fn follow_percent(
        &self,
        key: &[u8],
        receive: impl Fn(Option<&u32>, &mut App) + 'static,
    ) -> (Option<u32>, ValueFollowing<u32>) {
        self.percents.follow(key.to_vec(), receive)
    }

    /// Raise each alert the scans list, then tell the read every alert raised, so it stops
    /// listing them.
    fn apply_folder_scans(&mut self, scans: BridgeFolderScans, cx: &mut Context<Self>) -> Delivery {
        for raised in &scans.alerts {
            let alert = raised.alert(self.strings.read(cx));
            (self.alert)(alert, cx);
            if !self.raised.contains(raised) {
                self.raised.push(raised.clone());
            }
        }
        self.folder_scans = Some(scans);
        if let Err(error) = (self.set_raised)(self.raised.clone()) {
            self.failed(error, cx);
        }
        Delivery::Changed
    }

    fn failed(&mut self, error: BridgeError, cx: &mut Context<Self>) -> Delivery {
        if !matches!(error, BridgeError::Cancelled | BridgeError::ShuttingDown) {
            (self.report)(error, cx);
        }
        Delivery::Unchanged
    }
}
