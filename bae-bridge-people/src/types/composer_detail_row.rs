#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeReleaseRoleSummary {
    pub release_id: String,
    pub album_id: String,
    pub album_title: String,
    pub role: bae_bridge_shared::BridgeCreditRole,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeTrackRoleSummary {
    pub track: crate::types::BridgeListedTrack,
    pub person_id: String,
    pub person_name: String,
    pub role: bae_bridge_shared::BridgeCreditRole,
}

/// One row of a composer's page, in the page's order: its works, then its
/// unlinked release credits, then its unlinked track credits.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeComposerDetailRow {
    /// What a screen tells the row apart by.
    pub id: i64,
    /// The heading to draw above the row: set on the first row of each part
    /// of the page.
    pub heading: Option<BridgeComposerHeading>,
    pub item: BridgeComposerDetailItem,
}

/// The heading over a part of a composer's page.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum BridgeComposerHeading {
    Works,
    Credits,
    Recordings,
}

/// What a row of a composer's page shows.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeComposerDetailItem {
    /// A work; `part` when it is listed under the work heading its group,
    /// which the page indents it below.
    Work {
        work: crate::types::BridgeWorkSummary,
        part: bool,
    },
    ReleaseCredit {
        credit: BridgeReleaseRoleSummary,
    },
    TrackCredit {
        credit: BridgeTrackRoleSummary,
    },
}

/// One child of a work as a media browser lists it: its parts, then the
/// releases that perform it.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeWorkChild {
    /// A work that is part of it.
    Part { work: crate::types::BridgeWorkSummary },
    /// A release that performs it.
    Release { release: crate::types::BridgeWorkReleaseSummary },
}
