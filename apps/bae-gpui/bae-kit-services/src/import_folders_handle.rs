use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeError, BridgeFolderReleaseDecisionKey, BridgeFolderScanAlert, BridgeFolderScans,
    BridgeImport, BridgeImportCounts, BridgeScanningFolder,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::ImportAnswer;

type Open<V> = Box<dyn Fn() -> Arc<PulledValues<V>>>;
type Command = Box<dyn Fn(Vec<u8>) -> ImportAnswer<()>>;

/// The read of the watched folders' scans, which takes the alerts the app raised.
pub struct ImportFolderScansQuery {
    pub set_raised: Box<dyn Fn(Vec<BridgeFolderScanAlert>) -> Result<(), BridgeError>>,
    pub values: Arc<PulledValues<BridgeFolderScans>>,
}

/// The reads of the watched folders and imports, and the commands that change them.
pub struct ImportFoldersHandle {
    pub folder_scans: Box<dyn Fn() -> ImportFolderScansQuery>,
    pub scanning_folders: Open<Vec<BridgeScanningFolder>>,
    pub import_counts: Open<BridgeImportCounts>,
    pub add_watched_folder: Command,
    pub remove_watched_folder: Command,
    pub refresh_watched_folder: Command,
    pub combine_folder: Box<dyn Fn(BridgeFolderReleaseDecisionKey) -> ImportAnswer<Vec<u8>>>,
    pub separate_candidate: Command,
    pub cancel_all_identification: Box<dyn Fn() -> ImportAnswer<()>>,
    pub cancel_all_imports: Box<dyn Fn()>,
}

macro_rules! command {
    ($import:ident, $call:ident($($arg:ident),*)) => {{
        let import = $import.clone();
        Box::new(move |$($arg),*| Box::pin(import.clone().$call($($arg),*)))
    }};
}

impl ImportFoldersHandle {
    pub(crate) fn bridge(import: Arc<BridgeImport>) -> Self {
        let scans = import.clone();
        let scanning = import.clone();
        let counts = import.clone();
        let cancel = import.clone();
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
            add_watched_folder: command!(import, add_watched_folder(path)),
            remove_watched_folder: command!(import, remove_watched_folder(path)),
            refresh_watched_folder: command!(import, refresh_watched_folder(path)),
            combine_folder: command!(import, combine_folder(key)),
            separate_candidate: command!(import, separate_candidate(key)),
            cancel_all_identification: command!(import, cancel_all_identification()),
            cancel_all_imports: Box::new(move || cancel.cancel_all_imports()),
        }
    }
}
