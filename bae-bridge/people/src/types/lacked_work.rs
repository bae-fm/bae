//! The page of a work the library lacks (§2.3, "A lacked work's page"): its title, and once
//! bae has read the work from MusicBrainz, its type, its writers and its parts.

use bae_bridge_shared::{BridgeCreditRole, BridgeImageRef, BridgePersonLink};

/// The page of a work the library lacks.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeLackedWork {
    pub title: String,
    /// The work's page on MusicBrainz.
    pub musicbrainz_url: url::Url,
    pub content: BridgeLackedWorkContent,
}

/// What the page shows under its head.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeLackedWorkContent {
    /// bae is reading the work.
    Fetching,
    /// The read of the work failed, or the device has no usable network.
    Unreachable,
    /// bae keeps what it read of the work.
    Kept { work: BridgeKeptLackedWork },
}

/// What bae keeps of a work the library lacks.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeKeptLackedWork {
    /// MusicBrainz's type of the work, as "Suite" or "Song"; `None` where it states none.
    pub work_type: Option<String>,
    /// The people who wrote it, each with the role, in the catalog's order.
    pub writers: Vec<BridgeLackedWorkWriter>,
    /// The works that are its parts, in the catalog's order.
    pub parts: Vec<BridgeLackedWorkPart>,
}

/// One person who wrote a work, and in which role.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeLackedWorkWriter {
    /// The name the work's credit prints.
    pub name: String,
    /// The person's page.
    pub link: BridgePersonLink,
    /// The person's main picture.
    pub picture: Option<BridgeImageRef>,
    pub role: BridgeCreditRole,
}

/// One part of a work the library lacks.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeLackedWorkPart {
    /// The work's MusicBrainz id, which opens the page of a part the library lacks.
    pub work_id: String,
    /// The work the library holds of the part, whose page the part opens.
    pub held_work_id: Option<String>,
    pub title: String,
    /// The line of its writers, where the catalogs' lists print one.
    pub writers: Option<String>,
}
