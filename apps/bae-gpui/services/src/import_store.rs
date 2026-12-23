use bae_gpui_bae_kit::{
    BridgeError, BridgeFolderScanAlert, BridgeFolderScans, BridgeImportCounts,
    BridgeImportQueueSummary, BridgePendingFilterEntry, BridgeScanningFolder,
};
use bae_gpui_bae_kit_store::LatestStream;
use gpui::{App, Context};

type ScanFailure = dyn Fn(BridgeFolderScanAlert, &mut App);
type SetRaised = dyn Fn(Vec<BridgeFolderScanAlert>) -> Result<(), BridgeError>;

/// What the open library's reads say about its watched folders and imports: each folder's scan,
/// the counts of the identifications and imports in flight, the import list's summary and filter
/// entries, and how far each running import has got. The subscriptions write it.
#[derive(Default)]
pub struct ImportStore {
    summary: Option<BridgeImportQueueSummary>,
    folder_scans: Option<BridgeFolderScans>,
    scanning_folders: Vec<BridgeScanningFolder>,
    pending_filter_entries: Option<Vec<BridgePendingFilterEntry>>,
    counts: Option<BridgeImportCounts>,
    raised: Vec<BridgeFolderScanAlert>,
    /// Hears each watched folder whose scan failed or that is not watched, while the folder
    /// scans list an alert for it. Whoever shows errors sets it.
    pub on_scan_failure: Option<Box<ScanFailure>>,
    /// Hands the folder scans' read every alert the store raised, so it stops listing them.
    /// Whoever follows the folder scans sets it.
    pub set_raised_scan_alerts: Option<Box<SetRaised>>,
    percents: LatestStream<u32>,
}

impl ImportStore {
    /// None before the list's first delivery.
    pub fn summary(&self) -> Option<&BridgeImportQueueSummary> {
        self.summary.as_ref()
    }

    pub fn folder_scans(&self) -> Option<&BridgeFolderScans> {
        self.folder_scans.as_ref()
    }

    pub fn scanning_folders(&self) -> &[BridgeScanningFolder] {
        &self.scanning_folders
    }

    /// Every entry of Found's filter. None before the list's first delivery.
    pub fn pending_filter_entries(&self) -> Option<&[BridgePendingFilterEntry]> {
        self.pending_filter_entries.as_deref()
    }

    pub fn counts(&self) -> Option<&BridgeImportCounts> {
        self.counts.as_ref()
    }

    /// How far through its step each running import is, by candidate key, which a feed fills.
    pub fn import_percents(&self) -> &LatestStream<u32> {
        &self.percents
    }

    pub fn apply_summary(&mut self, summary: BridgeImportQueueSummary, cx: &mut Context<Self>) {
        if self.summary.as_ref() != Some(&summary) {
            self.summary = Some(summary);
            cx.notify();
        }
    }

    /// Take delivered folder scans, raise each alert they list, and hand their read every alert
    /// raised so far. Handing it the alerts it already has reads nothing again.
    pub fn apply_folder_scans(
        &mut self,
        scans: BridgeFolderScans,
        cx: &mut Context<Self>,
    ) -> Result<(), BridgeError> {
        for alert in &scans.alerts {
            if let Some(on_scan_failure) = &self.on_scan_failure {
                on_scan_failure(alert.clone(), cx);
            }
            if !self.raised.contains(alert) {
                self.raised.push(alert.clone());
            }
        }
        self.folder_scans = Some(scans);
        cx.notify();
        match &self.set_raised_scan_alerts {
            Some(set_raised) => set_raised(self.raised.clone()),
            None => Ok(()),
        }
    }

    pub fn apply_scanning_folders(
        &mut self,
        folders: Vec<BridgeScanningFolder>,
        cx: &mut Context<Self>,
    ) {
        if self.scanning_folders != folders {
            self.scanning_folders = folders;
            cx.notify();
        }
    }

    pub fn apply_pending_filter_entries(
        &mut self,
        entries: Vec<BridgePendingFilterEntry>,
        cx: &mut Context<Self>,
    ) {
        if self.pending_filter_entries.as_ref() != Some(&entries) {
            self.pending_filter_entries = Some(entries);
            cx.notify();
        }
    }

    pub fn apply_import_counts(&mut self, counts: BridgeImportCounts, cx: &mut Context<Self>) {
        if self.counts.as_ref() != Some(&counts) {
            self.counts = Some(counts);
            cx.notify();
        }
    }
}
