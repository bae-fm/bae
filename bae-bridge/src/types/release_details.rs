//! An album's Details and a track's Credits as the apps draw them: each
//! section that has rows, in the order its screen lists them, each fact that
//! has a value, each name with the page the library has for it, and each row
//! with the tracks it covers only when they are fewer than every track. The
//! apps iterate and draw what they get: they test no emptiness, join no lists
//! and pick no fallback.

use super::{BridgeCreditRole, BridgeImageRef, BridgeReleaseRecord};
use bae_bridge_shared::BridgePersonLink;
use bae_records::records::release_detail::ReleasePressing;
use bae_store::DbError;
use bae_views::credits_section::{
    CoveredTracks, CreditsSection, DetailsCredit, DetailsWork, NameLink, PeopleLine, TrackRun,
    WorksHeading,
};
use bae_views::release_head::{CopyLine, FactLine, ReleaseHead};

/// A person's credited name and the page it opens, when the library has one.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeNameLink {
    pub name: String,
    pub link: Option<BridgePersonLink>,
    /// The person's main picture, when the row shows one.
    pub picture: Option<BridgeImageRef>,
}

impl From<NameLink> for BridgeNameLink {
    fn from(value: NameLink) -> Self {
        Self { name: value.name, link: value.link, picture: value.picture }
    }
}

/// The names a line shows, at least one.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePeopleLine {
    pub people: Vec<BridgeNameLink>,
}

impl From<PeopleLine> for BridgePeopleLine {
    fn from(value: PeopleLine) -> Self {
        Self { people: value.people.into_iter().map(BridgeNameLink::from).collect() }
    }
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

impl From<TrackRun> for BridgeTrackRun {
    fn from(value: TrackRun) -> Self {
        Self { first: value.first, last: value.last, count: value.count }
    }
}

impl From<CoveredTracks> for BridgeCoveredTracks {
    fn from(value: CoveredTracks) -> Self {
        match value {
            CoveredTracks::One { position } => Self::One { position },
            CoveredTracks::Runs { runs } => {
                Self::Runs { runs: runs.into_iter().map(BridgeTrackRun::from).collect() }
            }
        }
    }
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

impl From<DetailsCredit> for BridgeDetailsCredit {
    fn from(value: DetailsCredit) -> Self {
        Self {
            role: BridgeCreditRole::from_core(value.role),
            people: value.people.into_iter().map(BridgeNameLink::from).collect(),
            picture: value.picture,
            tracks: value.tracks.map(BridgeCoveredTracks::from),
        }
    }
}

/// One work, with its composers.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeDetailsWork {
    pub work_id: String,
    pub title: String,
    /// How many listed works it is a part of: the apps indent a part by it.
    pub depth: u32,
    /// The work whose page the row opens: the work itself, and for a part the
    /// work it is listed under.
    pub page_work_id: String,
    /// The work's composers; `None` for a work with none.
    pub composers: Option<BridgePeopleLine>,
    /// The tracks that perform it; `None` when they are every track.
    pub tracks: Option<BridgeCoveredTracks>,
}

impl From<DetailsWork> for BridgeDetailsWork {
    fn from(value: DetailsWork) -> Self {
        Self {
            work_id: value.work_id,
            title: value.title,
            depth: value.depth,
            page_work_id: value.page_work_id,
            composers: value.composers.map(BridgePeopleLine::from),
            tracks: value.tracks.map(BridgeCoveredTracks::from),
        }
    }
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

impl From<WorksHeading> for BridgeWorksHeading {
    fn from(value: WorksHeading) -> Self {
        match value {
            WorksHeading::Work => Self::Work,
            WorksHeading::Works => Self::Works,
        }
    }
}

impl From<CreditsSection> for BridgeCreditsSection {
    fn from(value: CreditsSection) -> Self {
        match value {
            CreditsSection::Musicians { credits } => Self::Musicians {
                credits: credits.into_iter().map(BridgeDetailsCredit::from).collect(),
            },
            CreditsSection::Works { heading, works } => Self::Works {
                heading: heading.into(),
                works: works.into_iter().map(BridgeDetailsWork::from).collect(),
            },
            CreditsSection::Production { credits } => Self::Production {
                credits: credits.into_iter().map(BridgeDetailsCredit::from).collect(),
            },
            CreditsSection::Other { credits } => Self::Other {
                credits: credits.into_iter().map(BridgeDetailsCredit::from).collect(),
            },
        }
    }
}

pub(crate) fn release_credit_sections(
    credit_rows: String,
    work_rows: String,
) -> Result<Vec<BridgeCreditsSection>, DbError> {
    Ok(CreditsSection::of_release(&credit_rows, &work_rows)?
        .into_iter()
        .map(BridgeCreditsSection::from)
        .collect())
}

pub(crate) fn track_credit_sections(
    credit_rows: String,
    work_rows: String,
) -> Result<Vec<BridgeCreditsSection>, DbError> {
    Ok(CreditsSection::of_track(&credit_rows, &work_rows)?
        .into_iter()
        .map(BridgeCreditsSection::from)
        .collect())
}

/// Parts a surface joins with `separator`, in order, to draw one line.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeFactLine {
    pub separator: bae_bridge_shared::BridgeTermLabel,
    pub terms: Vec<bae_bridge_shared::BridgeFactTerm>,
}

impl From<FactLine> for BridgeFactLine {
    fn from(line: FactLine) -> Self {
        Self { separator: line.separator, terms: line.terms }
    }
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
/// none of its values, and the catalogs' links.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeReleaseHead {
    pub year: Option<i32>,
    pub edition: Option<BridgeFactLine>,
    /// The edition line for a phone, with the release year when it differs
    /// from the album's.
    pub phone_edition: Option<BridgeFactLine>,
    pub copy: Option<BridgeCopyLine>,
    pub audio: Option<bae_bridge_shared::BridgeSourceAudioSummary>,
    pub catalogs: Vec<BridgeReleaseRecord>,
}

impl From<CopyLine> for BridgeCopyLine {
    fn from(line: CopyLine) -> Self {
        Self {
            medium: line.medium.map(BridgeFactLine::from),
            length: line.length.map(super::BridgeDurationUnits::from_core),
        }
    }
}

impl From<ReleaseHead> for BridgeReleaseHead {
    fn from(head: ReleaseHead) -> Self {
        Self {
            year: head.year,
            edition: head.edition.map(BridgeFactLine::from),
            phone_edition: head.phone_edition.map(BridgeFactLine::from),
            copy: head.copy.map(BridgeCopyLine::from),
            audio: head.audio.map(super::BridgeSourceAudioSummary::from_core),
            catalogs: head.catalogs.into_iter().map(BridgeReleaseRecord::from_core).collect(),
        }
    }
}

pub(crate) fn release_head(
    pressing: ReleasePressing,
    album_year: Option<i32>,
) -> Result<BridgeReleaseHead, DbError> {
    Ok(ReleaseHead::of(pressing.decoded()?, album_year).into())
}
