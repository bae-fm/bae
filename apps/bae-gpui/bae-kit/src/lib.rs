//! Bridge types, the theme, display text, logging, crash reports and image loading.

pub mod appearance_preferences;
pub mod diagnostics;
pub mod fonts;
pub mod strings;
pub mod theme;

pub use bae_bridge::{
    configure_diagnostics, AppHandle, BridgeAppDiagnosticMetadata, BridgeAppDir, BridgeBugReporter,
    BridgeClosingProgress, BridgeClosingStep, BridgeDatadogDiagnosticsConfig, BridgeDiagnostics,
    BridgeDiagnosticsConfig, BridgeFastValue, BridgeFastValueChange, BridgeHost, BridgeLibrary,
    BridgeLibraryClosing, BridgeLibraryListing, BridgeLibraryNeighbors, BridgeLibraryOpening,
    BridgeLibraryState, BridgeUnfinishedRemoval, FastValueStream, OpenedLibrary,
};

pub use bae_bridge_settings::{
    BridgeAlbumHeadDetail, BridgeConfig, BridgeDiscogsTokenStatus, BridgeHistorySharing,
    BridgeLibraryMember, BridgeLookupCatalogSetting, BridgeLoudness, BridgeMcpConfig, BridgeMember,
    BridgeMemberAccess, BridgeMemberRole, BridgeMembersView, BridgeNamePatternError, BridgeProfile,
    BridgeRecordedStorage, BridgeSaveBitDepth, BridgeSaveCodec, BridgeSaveExtras,
    BridgeSaveFilenamePattern, BridgeSaveFilenameValue, BridgeSaveFolderPattern,
    BridgeSaveFolderValue, BridgeSaveNameNote, BridgeSavePreset, BridgeSaving, BridgeSettings,
    BridgeSourceAvailability, BridgeSubsonicConfig, BridgeSubsonicNetwork, MembersViewSubscription,
};
pub use bae_bridge_shared::{
    BridgeCastTranscodeFormat, BridgeError, BridgeErrorCategory, BridgeImportDestination,
    BridgeLookupCatalog, BridgeMemberRef, BridgeOpenError, BridgeOpenProgress, BridgeOpenStep,
    BridgeSidePauseCountdown, BridgeStorageLocation,
};
