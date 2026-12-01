//! An album's Details and a track's Credits as the apps show them: the lists
//! of a release (its credits by section and its works) and of one track, each
//! name with the page the library has for it, and each row with the tracks it
//! covers. The apps do no grouping or ordering of their own.

use super::FileDetail;
use bae_records::records::details_rows::{
    DbDetailsCredit, DbDetailsWork, DbPerson, DbPersonPage, DbTrackRun, DbTrackWork,
};
use bae_types::credit_role::{CreditSection, CreditedAs};

/// The page a name opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersonLink {
    /// The page of the artist with this id.
    Artist(String),
    /// The page of the composer with this id.
    Composer(String),
}

/// A name a list shows, linked to a page only when the library has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameLink {
    pub name: String,
    pub link: Option<PersonLink>,
}

impl NameLink {
    fn from_raw(raw: DbPerson) -> Self {
        let link = raw.page.map(|page| match page {
            DbPersonPage::Artist => PersonLink::Artist(raw.artist_id.clone()),
            DbPersonPage::Composer => PersonLink::Composer(raw.artist_id.clone()),
        });
        NameLink { name: raw.name, link }
    }
}

/// Consecutive tracks of a release, each as its position text ("3", "A2").
/// One track has the same `first` and `last`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackRun {
    pub first: String,
    pub last: String,
    /// How many tracks the run holds.
    pub count: u32,
}

impl TrackRun {
    fn from_raw(raw: DbTrackRun) -> Self {
        TrackRun { first: raw.first.text(), last: raw.last.text(), count: raw.count }
    }
}

/// One credit row: a role, the people who share it over the same tracks, and
/// those tracks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailsCredit {
    pub role: CreditedAs,
    pub people: Vec<NameLink>,
    /// The tracks the row covers, in playing order; empty for a row covering
    /// every track.
    pub tracks: Vec<TrackRun>,
}

impl DetailsCredit {
    fn from_raw(raw: DbDetailsCredit) -> Self {
        let tracks = raw.runs().into_iter().map(TrackRun::from_raw).collect();
        DetailsCredit {
            role: raw.role,
            people: raw.people.into_iter().map(NameLink::from_raw).collect(),
            tracks,
        }
    }
}

/// One work of a release's Details, with its composers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailsWork {
    pub work_id: String,
    pub title: String,
    /// How many listed works it is a part of: the apps indent a part by it.
    pub depth: u32,
    pub composers: Vec<NameLink>,
    /// The tracks that perform it, in playing order; empty when they are
    /// every track.
    pub tracks: Vec<TrackRun>,
}

impl DetailsWork {
    fn from_raw(raw: DbDetailsWork) -> Self {
        DetailsWork {
            work_id: raw.work_id,
            title: raw.title,
            depth: raw.depth,
            composers: raw.composers.into_iter().map(NameLink::from_raw).collect(),
            tracks: raw.tracks.into_iter().map(TrackRun::from_raw).collect(),
        }
    }
}

/// The credit rows of each section, in the order Details lists them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CreditSections {
    pub musicians: Vec<DetailsCredit>,
    pub production: Vec<DetailsCredit>,
    pub other: Vec<DetailsCredit>,
}

impl CreditSections {
    /// The rows `rows` hold, each in its role's section, in `rows`' order.
    fn of(rows: Vec<DbDetailsCredit>) -> Self {
        let mut sections = CreditSections::default();
        for row in rows {
            let section = row.section;
            let credit = DetailsCredit::from_raw(row);
            match section {
                CreditSection::Musicians => sections.musicians.push(credit),
                CreditSection::Production => sections.production.push(credit),
                CreditSection::Other => sections.other.push(credit),
            }
        }
        sections
    }
}

/// What an album's Details shows of the release itself: its pressing, length,
/// audio, catalogs and the files no track plays from.
#[derive(Debug, Clone)]
pub struct ReleaseFacts {
    pub id: String,
    pub album_id: String,
    /// The release's year when it differs from its album's, else `None`.
    pub distinct_year: Option<i32>,
    /// Every label the release is on, each with its catalog number.
    pub labels: Vec<bae_types::pressing::ReleaseLabel>,
    /// What the pressing is: its area, media, status, packaging and details.
    pub facts: bae_types::pressing::PressingFacts,
    /// Summed across all tracks, in milliseconds.
    pub total_duration_ms: u64,
    pub source_audio: Option<bae_records::source_audio::SourceAudioSummary>,
    /// Every catalog's description of this release, in the order surfaces list
    /// catalogs.
    pub records: Vec<bae_catalogs::records::ReleaseRecord>,
    /// The files no track plays from.
    pub other_files: Vec<FileDetail>,
}

impl ReleaseFacts {
    pub(crate) fn of(raw: bae_records::DbReleaseDetail, album_year: Option<i32>) -> Self {
        let release = raw.release;
        ReleaseFacts {
            distinct_year: release.pressing.typed.year.filter(|year| Some(*year) != album_year),
            labels: release.pressing.typed.labels,
            facts: release.pressing.facts,
            id: release.id,
            album_id: release.album_id,
            total_duration_ms: raw.total_duration_ms,
            source_audio: raw.files.source_audio,
            records: raw.records,
            other_files: raw.files.others.into_iter().map(FileDetail::from_raw).collect(),
        }
    }
}

/// An album's Details: the release's facts, files and catalogs beside its
/// credits by section and its works.
#[derive(Debug, Clone)]
pub struct ReleaseDetails {
    pub release: ReleaseFacts,
    pub credits: CreditSections,
    pub works: Vec<DetailsWork>,
}

impl ReleaseDetails {
    pub(crate) fn of(
        release: ReleaseFacts,
        credits: Vec<DbDetailsCredit>,
        works: Vec<DbDetailsWork>,
    ) -> Self {
        ReleaseDetails {
            release,
            credits: CreditSections::of(credits),
            works: works.into_iter().map(DetailsWork::from_raw).collect(),
        }
    }
}

/// A work a track performs, with its composers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackCreditsWork {
    pub work_id: String,
    pub title: String,
    pub composers: Vec<NameLink>,
}

/// A track's Credits: the works it performs, then the Musicians and
/// Production credits that cover it. Each row covers this track, so none names
/// tracks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackCredits {
    pub track_id: String,
    pub title: String,
    pub works: Vec<TrackCreditsWork>,
    pub musicians: Vec<DetailsCredit>,
    pub production: Vec<DetailsCredit>,
}

impl TrackCredits {
    pub(crate) fn of(
        track_id: String,
        title: String,
        works: Vec<DbTrackWork>,
        credits: Vec<DbDetailsCredit>,
    ) -> Self {
        let CreditSections { musicians, production, other: _ } = CreditSections::of(credits);
        TrackCredits {
            track_id,
            title,
            works: works
                .into_iter()
                .map(|work| TrackCreditsWork {
                    work_id: work.work_id,
                    title: work.title,
                    composers: work.composers.into_iter().map(NameLink::from_raw).collect(),
                })
                .collect(),
            musicians,
            production,
        }
    }
}
