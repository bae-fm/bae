//! Bridge types, the theme, display text, logging, crash reports and image loading.

pub mod diagnostics;
pub mod strings;

pub use bae_bridge::{
    AppHandle, BridgeAppDir, BridgeBugReporter, BridgeClosingProgress, BridgeClosingStep,
    BridgeDiagnostics, BridgeFastValue, BridgeFastValueChange, BridgeHost, BridgeLibrary,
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

/// The shared GPUI theme and bundled font.
pub mod theme {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/generated/theme.rs"));

    pub fn install_inter(cx: &gpui::App) -> gpui::Result<()> {
        let inter = include_bytes!(concat!(env!("OUT_DIR"), "/InterVariable.ttf"));
        cx.text_system().add_fonts(vec![std::borrow::Cow::Borrowed(inter)])
    }
}
