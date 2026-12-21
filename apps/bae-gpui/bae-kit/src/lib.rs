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
    BridgeConfig, BridgeHistorySharing, BridgeLibraryMember, BridgeMember, BridgeMemberRole,
    BridgeMembersView, BridgeProfile, BridgeRecordedStorage, BridgeSaving, BridgeSettings,
    MembersViewSubscription,
};
pub use bae_bridge_shared::{
    BridgeError, BridgeErrorCategory, BridgeOpenError, BridgeOpenProgress, BridgeOpenStep,
};

/// The shared GPUI theme and bundled font.
pub mod theme {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/generated/theme.rs"));

    pub fn install_inter(cx: &gpui::App) -> gpui::Result<()> {
        let inter = include_bytes!(concat!(env!("OUT_DIR"), "/InterVariable.ttf"));
        cx.text_system().add_fonts(vec![std::borrow::Cow::Borrowed(inter)])
    }
}
