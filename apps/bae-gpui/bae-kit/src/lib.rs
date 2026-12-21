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
