use std::{rc::Rc, sync::Arc};

use bae_bridge::BridgePagedList;
use bae_gpui_bae_kit::{
    diagnostics::BugReports, AppHandle, BridgeCoverSelection, BridgeEditing,
    BridgeImportFastValueChange, BridgeMoveToThisDeviceFeeds, BridgeSettings, BridgeSync,
    BridgeTransfers, ImportFastValueStream, ShareChange, ShareStream, TransfersFastValueStream,
};
use bae_gpui_bae_kit_services::{
    AlbumSearchOpener, CandidateIdentifyReads, ImageCore, ImportAnswer, ImportCandidateQueries,
    ImportListCalls, ImportPictureReads, InvalidCandidateQueries, LibrarySessionHandle,
    ReleaseEditing, ReleaseEditor, StorageManagerReads, StorageReads, Sync,
};
use bae_gpui_bae_kit_store::{pulled, FastStream};

use crate::{
    automation::Automation,
    cloud_sync_setup::CloudSyncSetup,
    desktop_subscriptions::DesktopSources,
    importer::{AppHandleImporter, Importer},
    library_keeping::LibraryKeeping,
    library_name_store::LibraryNameCalls,
    outputs::{AppHandleOutputs, OutputCalls},
    rating_systems_store::RatingSystemsCalls,
    subsonic_server::SubsonicServer,
    track_save::TrackSave,
};

/// The desktop-only services of one open library: the preview player and the reads that
/// [`LibrarySessionHandle`] gives, the reads that last as long as the library, the import list's
/// and the selected import row's reads, the Storage Manager's reads of a release's files, export and
/// the save formats, the Automation and Subsonic servers' calls, storage setup with a provider,
/// Save as, the import flow's calls, and the rating systems and the library name that Settings
/// shows.
pub trait DesktopServices: LibrarySessionHandle + ImageCore {
    type Outputs: OutputCalls;
    type Automation: Automation;
    type SubsonicServer: SubsonicServer;
    type LibraryKeeping: LibraryKeeping;
    type Export: TrackSave;
    type CloudSyncSetup: CloudSyncSetup<Run = <Self::Sync as Sync>::Run>;
    type RatingSystems: RatingSystemsCalls;
    type LibraryName: LibraryNameCalls;
    type Importer: Importer;
    type ReleaseEditor: ReleaseEditor;
    type ReleaseEditing: ReleaseEditing + 'static;
    type ImportPercents: FastStream<Change = BridgeImportFastValueChange>;
    type TrackSaveShares: FastStream<Change = ShareChange>;

    /// What [`DesktopSubscriptions`](crate::desktop_subscriptions::DesktopSubscriptions) reads.
    fn desktop_sources(
        &self,
    ) -> DesktopSources<Self::Transfers, Self::ImportPercents, Self::TrackSaveShares>;
    fn import_list(&self) -> Rc<dyn ImportListCalls>;
    fn candidate_queries(&self) -> Arc<dyn ImportCandidateQueries>;
    fn invalid_candidate_queries(&self) -> Arc<dyn InvalidCandidateQueries>;
    /// The Storage Manager inspector's and the Storage sheet's reads of a release's files.
    fn storage_reads(&self) -> StorageReads;
    /// The Storage Manager's list, selection and queues. `reporter` hears a list row core
    /// could not give.
    fn storage_manager_reads(&self, reporter: BugReports) -> StorageManagerReads;
    /// The release editor's commands that move releases between this device and the cloud.
    fn release_editor(&self) -> Arc<Self::ReleaseEditor>;
    fn outputs(&self) -> Arc<Self::Outputs>;
    fn automation(&self) -> Arc<Self::Automation>;
    fn subsonic(&self) -> Arc<Self::SubsonicServer>;
    fn library_keeping(&self) -> Arc<Self::LibraryKeeping>;
    fn export(&self) -> Arc<Self::Export>;
    fn cloud_sync_setup(&self) -> Arc<Self::CloudSyncSetup>;
    fn rating_systems_calls(&self) -> Arc<Self::RatingSystems>;
    fn library_name_calls(&self) -> Arc<Self::LibraryName>;
    fn importer(&self) -> Arc<Self::Importer>;
    /// A library release editor's commands and live reads, for one editor.
    fn release_editing(&self) -> Rc<Self::ReleaseEditing>;
    /// The reads of a release's catalog search.
    fn identify_reads(&self) -> Rc<dyn CandidateIdentifyReads>;
    /// The reads of a candidate folder's images and cover picker.
    fn import_pictures(&self) -> Rc<dyn ImportPictureReads>;
    /// The albums that library search lists for a text, read again after each write that
    /// changes them, as many as core's result limit allows.
    fn album_search(self: &Arc<Self>, reporter: BugReports) -> AlbumSearchOpener;
    fn change_cover(&self, release: String, selection: BridgeCoverSelection) -> ImportAnswer<()>;
    /// The text of a release's document, decoded from the encoding it was written in.
    fn read_release_document(&self, release: String, file: String) -> ImportAnswer<String>;
}

impl DesktopServices for AppHandle {
    type Outputs = AppHandleOutputs;
    type Automation = BridgeSettings;
    type SubsonicServer = BridgeSettings;
    type LibraryKeeping = BridgeSync;
    type Export = BridgeTransfers;
    type CloudSyncSetup = BridgeSync;
    type RatingSystems = BridgeSettings;
    type LibraryName = BridgeSettings;
    type ReleaseEditor = BridgeTransfers;
    type ReleaseEditing = Arc<BridgeEditing>;
    type Importer = AppHandleImporter;
    type ImportPercents = ImportFastValueStream;
    type TrackSaveShares = ShareStream;

    fn desktop_sources(
        &self,
    ) -> DesktopSources<TransfersFastValueStream, ImportFastValueStream, ShareStream> {
        let import = self.import();
        let transfers = self.transfers();
        let BridgeMoveToThisDeviceFeeds::Streams { releases, files } =
            transfers.feed_move_to_this_device_transfers();
        DesktopSources {
            folder_scans: pulled!(import.subscribe_folder_scans()),
            scanning_folders: pulled!(import.subscribe_scanning_folders()),
            import_counts: pulled!(import.subscribe_import_counts()),
            subsonic: pulled!(AppHandle::settings(self).subscribe_subsonic()),
            kept_library: pulled!(AppHandle::sync(self).subscribe_kept_library()),
            import_percents: import.feed_import_percents(),
            scan_shares: import.feed_folder_scan_counts(),
            scan_counts: import.feed_folder_scan_counts(),
            export_percents: transfers.feed_export_percents(),
            track_save_shares: transfers.feed_track_save_shares(),
            upload_file_shares: transfers.feed_upload_file_shares(),
            pin_file_shares: transfers.feed_pin_file_shares(),
            move_releases: releases,
            move_file_shares: files,
        }
    }

    fn import_list(&self) -> Rc<dyn ImportListCalls> {
        Rc::new(self.import().import_list())
    }

    fn candidate_queries(&self) -> Arc<dyn ImportCandidateQueries> {
        self.import()
    }

    fn invalid_candidate_queries(&self) -> Arc<dyn InvalidCandidateQueries> {
        self.import()
    }

    fn storage_reads(&self) -> StorageReads {
        StorageReads::bridge(self.transfers(), self.albums())
    }

    fn storage_manager_reads(&self, reporter: BugReports) -> StorageManagerReads {
        StorageManagerReads::bridge(self.transfers(), reporter)
    }

    fn release_editor(&self) -> Arc<Self::ReleaseEditor> {
        self.transfers()
    }

    fn outputs(&self) -> Arc<AppHandleOutputs> {
        Arc::new(AppHandleOutputs::new(self.transfers(), AppHandle::settings(self)))
    }

    fn automation(&self) -> Arc<BridgeSettings> {
        AppHandle::settings(self)
    }

    fn subsonic(&self) -> Arc<BridgeSettings> {
        AppHandle::settings(self)
    }

    fn library_keeping(&self) -> Arc<BridgeSync> {
        AppHandle::sync(self)
    }

    fn export(&self) -> Arc<BridgeTransfers> {
        self.transfers()
    }

    fn cloud_sync_setup(&self) -> Arc<BridgeSync> {
        AppHandle::sync(self)
    }

    fn rating_systems_calls(&self) -> Arc<BridgeSettings> {
        AppHandle::settings(self)
    }

    fn library_name_calls(&self) -> Arc<BridgeSettings> {
        AppHandle::settings(self)
    }

    fn importer(&self) -> Arc<AppHandleImporter> {
        Arc::new(AppHandleImporter::new(self.import(), AppHandle::settings(self)))
    }

    fn release_editing(&self) -> Rc<Arc<BridgeEditing>> {
        Rc::new(self.editing())
    }

    fn identify_reads(&self) -> Rc<dyn CandidateIdentifyReads> {
        Rc::new(self.import())
    }

    fn import_pictures(&self) -> Rc<dyn ImportPictureReads> {
        Rc::new(self.import())
    }

    fn album_search(self: &Arc<Self>, reporter: BugReports) -> AlbumSearchOpener {
        let handle = self.clone();
        Rc::new(move |query| {
            let list = BridgePagedList::SearchAlbums { query };
            let page = pulled!(handle.subscribe_list_page(list, 0, u64::MAX));
            bae_gpui_bae_kit_services::album_search_rows(page, reporter.clone())
        })
    }

    fn change_cover(&self, release: String, selection: BridgeCoverSelection) -> ImportAnswer<()> {
        Box::pin(self.albums().change_cover(release, selection))
    }

    fn read_release_document(&self, release: String, file: String) -> ImportAnswer<String> {
        Box::pin(self.albums().read_release_document(release, file))
    }
}
