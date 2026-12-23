use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeError, BridgeFolderScanAlert, BridgeFolderScans, BridgeImport, BridgeImportCounts,
    BridgeScanningFolder,
};
use bae_gpui_bae_kit_store::PulledValues;

type Open<V> = Box<dyn Fn() -> Arc<PulledValues<V>>>;

/// The read of the watched folders' scans, which takes the alerts the app raised.
pub struct ImportFolderScansQuery {
    pub set_raised: Box<dyn Fn(Vec<BridgeFolderScanAlert>) -> Result<(), BridgeError>>,
    pub values: Arc<PulledValues<BridgeFolderScans>>,
}

/// The reads of the watched folders and imports.
pub struct ImportFoldersHandle {
    pub folder_scans: Box<dyn Fn() -> ImportFolderScansQuery>,
    pub scanning_folders: Open<Vec<BridgeScanningFolder>>,
    pub import_counts: Open<BridgeImportCounts>,
}

impl ImportFoldersHandle {
    pub(crate) fn bridge(import: Arc<BridgeImport>) -> Self {
        let scans = import.clone();
        let scanning = import.clone();
        let counts = import.clone();
        Self {
            folder_scans: Box::new(move || {
                let source = scans.subscribe_folder_scans();
                let control = source.clone();
                ImportFolderScansQuery {
                    set_raised: Box::new(move |raised| control.set_raised(raised)),
                    values: crate::people_reads::pulled!(source),
                }
            }),
            scanning_folders: Box::new(move || {
                crate::people_reads::pulled!(scanning.subscribe_scanning_folders())
            }),
            import_counts: Box::new(move || {
                crate::people_reads::pulled!(counts.subscribe_import_counts())
            }),
        }
    }
}
