//! An album's Details and a track's Credits as the apps draw them: each
//! section that has rows, in the order its screen lists them, each fact that
//! has a value, each name with the page the library has for it, and each row
//! with the tracks it covers only when they are fewer than every track. The
//! apps iterate and draw what they get: they test no emptiness, join no lists
//! and pick no fallback.

use super::{BridgeCreditRole, BridgeImageRef, BridgeReleaseRecord};
use bae_bridge_shared::BridgePersonLink;

/// A person's credited name and the page it opens.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeNameLink {
    pub name: String,
    pub link: BridgePersonLink,
    /// The person's main picture, when the row shows one.
    pub picture: Option<BridgeImageRef>,
}

/// The names a line shows, at least one.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePeopleLine {
    pub people: Vec<BridgeNameLink>,
}

/// Consecutive tracks, each as its position text.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeTrackRun {
    pub first: String,
    pub last: String,
    /// How many tracks the run holds.
    pub count: u32,
}

/// The tracks a row covers: fewer than every track of the release. The apps
/// word them: one track is `Track 10`, a longer run `Tracks 1 to 6`, and
/// several runs are joined as a list (`Tracks 1, 3, and 7`).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCoveredTracks {
    /// One track, as its position text.
    One { position: String },
    /// Several tracks, in playing order.
    Runs { runs: Vec<BridgeTrackRun> },
}

/// One credit row: a role, the people who share it over the same tracks, and
/// those tracks.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeDetailsCredit {
    pub role: BridgeCreditRole,
    pub people: Vec<BridgeNameLink>,
    /// The picture a row that shows one draws.
    pub picture: Option<BridgeImageRef>,
    /// The tracks the row covers; `None` for a row covering every track.
    pub tracks: Option<BridgeCoveredTracks>,
}

/// One work, with its composers.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeDetailsWork {
    pub work_id: String,
    pub title: String,
    /// How many listed works it is a part of: the apps indent a part by it.
    pub depth: u32,
    /// The page the row opens: the work's own, and for a part that of the work it is
    /// listed under.
    pub page: bae_bridge_shared::BridgeWorkPage,
    /// The work's composers; `None` for a work with none.
    pub composers: Option<BridgePeopleLine>,
    /// The tracks that perform it; `None` when they are every track.
    pub tracks: Option<BridgeCoveredTracks>,
}

/// How a works section is headed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeWorksHeading {
    /// One work.
    Work,
    /// Several works, or a release's works.
    Works,
}

/// A section of credits and works, with the rows it has.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeCreditsSection {
    Musicians { credits: Vec<BridgeDetailsCredit> },
    Works { heading: BridgeWorksHeading, works: Vec<BridgeDetailsWork> },
    Production { credits: Vec<BridgeDetailsCredit> },
    Other { credits: Vec<BridgeDetailsCredit> },
}

/// Parts a surface joins with `separator`, in order, to draw one line.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeFactLine {
    pub separator: bae_bridge_shared::BridgeTermLabel,
    pub terms: Vec<bae_bridge_shared::BridgeFactTerm>,
}

/// The Mac sheet's copy line: the release's medium, then its length, each
/// only when the release states it.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeCopyLine {
    pub medium: Option<BridgeFactLine>,
    pub length: Option<bae_bridge_shared::BridgeDurationUnits>,
}

/// What the Mac sheet's head and left column say of the release: the year,
/// the edition, copy and audio lines, each `None` when the release states
/// none of its values, and the catalogs' links, `None` when no catalog
/// describes the release.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeReleaseHead {
    pub year: Option<i32>,
    pub edition: Option<BridgeFactLine>,
    /// The edition line for a phone, with the release year when it differs
    /// from the album's.
    pub phone_edition: Option<BridgeFactLine>,
    pub copy: Option<BridgeCopyLine>,
    pub audio: Option<bae_bridge_shared::BridgeSourceAudioSummary>,
    pub catalogs: Option<Vec<BridgeReleaseRecord>>,
    /// The page on Discogs with the data the release shows, which its Discogs
    /// data notice opens; `None` shows no notice.
    pub discogs_page: Option<url::Url>,
}
