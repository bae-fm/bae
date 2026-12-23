use std::sync::Arc;

use bae_gpui_bae_kit::{AppHandle, BridgeHost, BridgeSettings, BridgeSync, BridgeTransfers};
use bae_gpui_bae_kit_services::{LibraryHost, LibrarySessionHandle, StorageReads, Sync};

use crate::{
    automation::Automation,
    cloud_sync_setup::CloudSyncSetup,
    importer::{AppHandleImporter, Importer},
    library_name_store::LibraryNameCalls,
    outputs::{AppHandleOutputs, OutputCalls},
    rating_systems_store::RatingSystemsCalls,
    subsonic_server::SubsonicServer,
    track_save::TrackSave,
};

/// The desktop-only services of one open library: the preview player and the reads that
/// [`LibrarySessionHandle`] gives, the Storage Manager's reads of a release's files, export and
/// the save formats, the Automation and Subsonic servers' calls, storage setup with a provider,
/// Save as, the import flow's calls, and the rating systems and the library name that Settings
/// shows.
pub trait DesktopServices: LibrarySessionHandle {
    /// The host, which makes a new save preset.
    type Host: LibraryHost<Handle = Self>;
    type Outputs: OutputCalls;
    type Automation: Automation;
    type SubsonicServer: SubsonicServer;
    type Export: TrackSave;
    type CloudSyncSetup: CloudSyncSetup<Run = <Self::Sync as Sync>::Run>;
    type RatingSystems: RatingSystemsCalls;
    type LibraryName: LibraryNameCalls;
    type Importer: Importer;

    /// The Storage Manager inspector's and the Storage sheet's reads of a release's files.
    fn storage_reads(&self) -> StorageReads;
    fn outputs(&self, host: Arc<Self::Host>) -> Arc<Self::Outputs>;
    fn automation(&self) -> Arc<Self::Automation>;
    fn subsonic(&self) -> Arc<Self::SubsonicServer>;
    fn export(&self) -> Arc<Self::Export>;
    fn cloud_sync_setup(&self) -> Arc<Self::CloudSyncSetup>;
    fn rating_systems_calls(&self) -> Arc<Self::RatingSystems>;
    fn library_name_calls(&self) -> Arc<Self::LibraryName>;
    fn importer(&self) -> Arc<Self::Importer>;
}

impl DesktopServices for AppHandle {
    type Host = BridgeHost;
    type Outputs = AppHandleOutputs;
    type Automation = BridgeSettings;
    type SubsonicServer = BridgeSettings;
    type Export = BridgeTransfers;
    type CloudSyncSetup = BridgeSync;
    type RatingSystems = BridgeSettings;
    type LibraryName = BridgeSettings;
    type Importer = AppHandleImporter;

    fn storage_reads(&self) -> StorageReads {
        StorageReads::bridge(self.transfers(), self.albums())
    }

    fn outputs(&self, host: Arc<BridgeHost>) -> Arc<AppHandleOutputs> {
        Arc::new(AppHandleOutputs::new(self.transfers(), AppHandle::settings(self), host))
    }

    fn automation(&self) -> Arc<BridgeSettings> {
        AppHandle::settings(self)
    }

    fn subsonic(&self) -> Arc<BridgeSettings> {
        AppHandle::settings(self)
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
}
