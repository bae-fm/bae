//! An album's Details and a track's Credits as the apps draw them: lists
//! that core grouped and ordered, each name with the page the library has for
//! it, each row with the tracks it covers.

use super::{BridgeCreditRole, BridgeFile, BridgeReleaseRecord};
use bae_views::album_detail as core;

/// The page a name opens.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePersonLink {
    /// The page of the artist with this id.
    Artist { id: String },
    /// The page of the composer with this id.
    Composer { id: String },
}

/// A name a list shows, a link only when the library has a page for it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeNameLink {
    pub name: String,
    pub link: Option<BridgePersonLink>,
}

impl BridgeNameLink {
    fn from_core(person: core::NameLink) -> Self {
        Self {
            name: person.name,
            link: person.link.map(|link| match link {
                core::PersonLink::Artist(id) => BridgePersonLink::Artist { id },
                core::PersonLink::Composer(id) => BridgePersonLink::Composer { id },
            }),
        }
    }
}

/// Consecutive tracks, each as its position text. The apps word them: a run
/// of one track is `Track 10`, a longer run `Tracks 1 to 6`, and several runs
/// are joined as a list (`Tracks 1, 3 and 7`).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeTrackRun {
    pub first: String,
    pub last: String,
    /// How many tracks the run holds.
    pub count: u32,
}

impl BridgeTrackRun {
    fn from_core(run: core::TrackRun) -> Self {
        Self { first: run.first, last: run.last, count: run.count }
    }
}

/// One credit row: a role, the people who share it over the same tracks, and
/// those tracks.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeDetailsCredit {
    pub role: BridgeCreditRole,
    pub people: Vec<BridgeNameLink>,
    /// The tracks the row covers, in playing order; empty for a row covering
    /// every track.
    pub tracks: Vec<BridgeTrackRun>,
}

impl BridgeDetailsCredit {
    fn from_core(credit: core::DetailsCredit) -> Self {
        Self {
            role: BridgeCreditRole::from_core(credit.role),
            people: credit.people.into_iter().map(BridgeNameLink::from_core).collect(),
            tracks: credit.tracks.into_iter().map(BridgeTrackRun::from_core).collect(),
        }
    }
}

fn credits_from_core(credits: Vec<core::DetailsCredit>) -> Vec<BridgeDetailsCredit> {
    credits.into_iter().map(BridgeDetailsCredit::from_core).collect()
}

/// One work of an album's Details, with its composers.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeDetailsWork {
    pub work_id: String,
    pub title: String,
    /// How many listed works it is a part of: the apps indent a part by it.
    pub depth: u32,
    pub composers: Vec<BridgeNameLink>,
    /// The tracks that perform it, in playing order; empty when they are
    /// every track.
    pub tracks: Vec<BridgeTrackRun>,
}

/// An album's Details: the release's facts, files and catalogs, then its
/// credits by section and its works, in the order Details lists them. A
/// section with nothing in it is empty.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseDetails {
    pub id: String,
    pub album_id: String,
    /// The release's year when it differs from its album's, else `None`.
    pub distinct_year: Option<i32>,
    /// The labels the release is on, each name once, each catalog number once.
    pub labels: Vec<super::BridgeLabelLine>,
    /// What the pressing is: where it was released, its media, status,
    /// packaging and details.
    pub facts: super::BridgePressingFacts,
    /// The facts' area alone, worded.
    pub area_terms: Vec<super::BridgeFactTerm>,
    /// The release's media, worded.
    pub media_terms: Vec<super::BridgeFactTerm>,
    /// The facts' details line, worded.
    pub pressing_details: Vec<super::BridgeFactTerm>,
    /// Total playing time, or `None` when no track reports a length.
    pub total_duration: Option<super::BridgeDurationUnits>,
    pub source_audio: Option<super::BridgeSourceAudioSummary>,
    /// Every catalog's description of this release, in the order surfaces list
    /// catalogs.
    pub records: Vec<BridgeReleaseRecord>,
    /// The files no track plays from.
    pub other_files: Vec<BridgeFile>,
    pub musicians: Vec<BridgeDetailsCredit>,
    pub works: Vec<BridgeDetailsWork>,
    pub production: Vec<BridgeDetailsCredit>,
    pub other: Vec<BridgeDetailsCredit>,
}

impl BridgeReleaseDetails {
    pub(crate) fn from_core(details: core::ReleaseDetails) -> Self {
        let core::ReleaseDetails { release, credits, works } = details;
        let core::CreditSections { musicians, production, other } = credits;
        let media: Vec<super::BridgeMediaCount> =
            release.summary.media.into_iter().map(super::BridgeMediaCount::from_core).collect();
        let facts = super::BridgePressingFacts::from_core(release.facts);
        Self {
            id: release.summary.id,
            album_id: release.summary.album_id,
            distinct_year: release.distinct_year,
            labels: bae_types::pressing::label_lines(&release.labels)
                .into_iter()
                .map(super::BridgeLabelLine::from_core)
                .collect(),
            area_terms: super::bridge_area_terms(facts.clone()),
            media_terms: super::bridge_media_terms(media),
            pressing_details: super::bridge_pressing_details(facts.clone()),
            facts,
            total_duration: bae_util::duration::DurationUnits::from_millis(
                release.total_duration_ms,
            )
            .map(super::BridgeDurationUnits::from_core),
            source_audio: release.source_audio.map(super::BridgeSourceAudioSummary::from_core),
            records: release.records.into_iter().map(BridgeReleaseRecord::from_core).collect(),
            other_files: release.other_files.into_iter().map(BridgeFile::from_core).collect(),
            musicians: credits_from_core(musicians),
            works: works
                .into_iter()
                .map(|work| BridgeDetailsWork {
                    work_id: work.work_id,
                    title: work.title,
                    depth: work.depth,
                    composers: work.composers.into_iter().map(BridgeNameLink::from_core).collect(),
                    tracks: work.tracks.into_iter().map(BridgeTrackRun::from_core).collect(),
                })
                .collect(),
            production: credits_from_core(production),
            other: credits_from_core(other),
        }
    }
}

/// A work a track performs, with its composers.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeTrackCreditsWork {
    pub work_id: String,
    pub title: String,
    pub composers: Vec<BridgeNameLink>,
}

/// A track's Credits: the works it performs, then the Musicians and
/// Production credits that cover it. No row names tracks.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeTrackCredits {
    pub track_id: String,
    pub title: String,
    pub works: Vec<BridgeTrackCreditsWork>,
    pub musicians: Vec<BridgeDetailsCredit>,
    pub production: Vec<BridgeDetailsCredit>,
}

impl BridgeTrackCredits {
    pub(crate) fn from_core(credits: core::TrackCredits) -> Self {
        Self {
            track_id: credits.track_id,
            title: credits.title,
            works: credits
                .works
                .into_iter()
                .map(|work| BridgeTrackCreditsWork {
                    work_id: work.work_id,
                    title: work.title,
                    composers: work.composers.into_iter().map(BridgeNameLink::from_core).collect(),
                })
                .collect(),
            musicians: credits_from_core(credits.musicians),
            production: credits_from_core(credits.production),
        }
    }
}
