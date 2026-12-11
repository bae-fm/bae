//! An album's Details and a track's Credits as the apps draw them: each
//! section that has rows, in the order its screen lists them, each fact that
//! has a value, each name with the page the library has for it, and each row
//! with the tracks it covers only when they are fewer than every track. The
//! apps iterate and draw what they get: they test no emptiness, join no lists
//! and pick no fallback.

use super::{BridgeCreditRole, BridgeImageRef, BridgeReleaseRecord};
use crate::reads::release_details::StatedRelease;
use bae_records::records::details_rows::{
    DbDetailsCredit, DbDetailsWork, DbNamedPerson, DbPersonPage, DbTrackRun, DbTrackWork,
};
use bae_store::DbError;
use bae_types::credit_role::CreditSection;
use bae_types::pressing::{localized, verbatim, PressingFacts, ReleaseArea, ReleaseLabel};

/// The page a name opens. Declares `bae_types::credits::PersonPageLink`.
pub type BridgePersonLink = bae_types::credits::PersonPageLink;

#[uniffi::remote(Enum)]
pub enum BridgePersonLink {
    /// The page of the artist with this id.
    Artist { id: String },
    /// The page of the composer with this id.
    Composer { id: String },
}

/// A name a list shows. It opens the page of the person it names: every
/// credited person has one, the artist's unless only the composer list shows
/// them.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeNameLink {
    pub name: String,
    pub link: BridgePersonLink,
    /// The person's main picture; `None` when they have none or no list shows
    /// them.
    pub picture: Option<BridgeImageRef>,
}

impl BridgeNameLink {
    fn of(named: DbNamedPerson) -> Self {
        let link = match named.page {
            Some(DbPersonPage::Composer) => {
                BridgePersonLink::Composer { id: named.person_id.clone() }
            }
            Some(DbPersonPage::Artist) | None => {
                BridgePersonLink::Artist { id: named.person_id.clone() }
            }
        };
        let picture = bae_records::person_image_ref(&named.person_id, named.picture_version);
        Self { name: named.name, link, picture }
    }
}

/// The names a line shows, at least one.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePeopleLine {
    pub people: Vec<BridgeNameLink>,
}

impl BridgePeopleLine {
    /// The names `people` hold, or `None` for none.
    fn of(people: Vec<DbNamedPerson>) -> Option<Self> {
        (!people.is_empty())
            .then(|| Self { people: people.into_iter().map(BridgeNameLink::of).collect() })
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

impl BridgeCoveredTracks {
    /// The tracks `runs` hold, or `None` for none: a row covering every track.
    fn of(runs: Vec<DbTrackRun>) -> Option<Self> {
        let mut runs: Vec<BridgeTrackRun> = runs
            .into_iter()
            .map(|run| BridgeTrackRun {
                first: run.first.text(),
                last: run.last.text(),
                count: run.count,
            })
            .collect();
        match runs.as_slice() {
            [] => None,
            [run] if run.count == 1 => Some(Self::One { position: runs.remove(0).first }),
            _ => Some(Self::Runs { runs }),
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

impl BridgeDetailsCredit {
    fn of(credit: DbDetailsCredit) -> Self {
        let tracks = BridgeCoveredTracks::of(credit.runs());
        let people: Vec<BridgeNameLink> =
            credit.people.into_iter().map(BridgeNameLink::of).collect();
        Self {
            role: BridgeCreditRole::from_core(credit.role),
            // The picture of the first of the people who has one.
            picture: people.iter().find_map(|person| person.picture.clone()),
            people,
            tracks,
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

impl BridgeDetailsWork {
    fn of(work: DbDetailsWork) -> Self {
        Self {
            page_work_id: work.work_id.clone(),
            work_id: work.work_id,
            title: work.title,
            depth: work.depth,
            composers: BridgePeopleLine::of(work.composers),
            tracks: BridgeCoveredTracks::of(work.tracks),
        }
    }

    /// The works of a release in the order they are listed: each part opens
    /// the page of the work above it that it is listed under.
    fn listed(works: Vec<DbDetailsWork>) -> Vec<Self> {
        let mut open: Vec<String> = Vec::new();
        works
            .into_iter()
            .map(|work| {
                open.truncate(work.depth as usize);
                let page_work_id = open.last().cloned();
                open.push(work.work_id.clone());
                let mut listed = Self::of(work);
                if let Some(page_work_id) = page_work_id {
                    listed.page_work_id = page_work_id;
                }
                listed
            })
            .collect()
    }

    /// A work a track performs: no part of another, and no tracks to name.
    fn of_track(work: DbTrackWork) -> Self {
        Self {
            page_work_id: work.work_id.clone(),
            work_id: work.work_id,
            title: work.title,
            depth: 0,
            composers: BridgePeopleLine::of(work.composers),
            tracks: None,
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

/// Where a screen lists the works among its sections.
#[derive(Clone, Copy)]
enum WorksPlace {
    /// After the Musicians, as Details lists them.
    AfterMusicians,
    /// First, as a track's Credits list them.
    First,
}

/// The credit rows `credits` and the works `works` as sections, each only
/// when it has rows, in the order the screen lists them.
fn sections_of(
    credits: Vec<DbDetailsCredit>,
    works: Vec<BridgeDetailsWork>,
    place: WorksPlace,
    heading: BridgeWorksHeading,
) -> Vec<BridgeCreditsSection> {
    let mut musicians = Vec::new();
    let mut production = Vec::new();
    let mut other = Vec::new();
    for row in credits {
        let section = row.section;
        let credit = BridgeDetailsCredit::of(row);
        match section {
            CreditSection::Musicians => musicians.push(credit),
            CreditSection::Production => production.push(credit),
            CreditSection::Other => other.push(credit),
        }
    }
    let musicians =
        (!musicians.is_empty()).then_some(BridgeCreditsSection::Musicians { credits: musicians });
    let works = (!works.is_empty()).then_some(BridgeCreditsSection::Works { heading, works });
    let ordered = match place {
        WorksPlace::AfterMusicians => [musicians, works],
        WorksPlace::First => [works, musicians],
    };
    ordered
        .into_iter()
        .chain([
            (!production.is_empty())
                .then_some(BridgeCreditsSection::Production { credits: production }),
            (!other.is_empty()).then_some(BridgeCreditsSection::Other { credits: other }),
        ])
        .flatten()
        .collect()
}

/// A release's Details sections of credits and works, from the documents of
/// its credit rows and its work rows.
pub(crate) fn release_credit_sections(
    credit_rows: String,
    work_rows: String,
) -> Result<Vec<BridgeCreditsSection>, DbError> {
    use bae_records::records::details_rows::{details_credits_of_json, details_works_of_json};
    Ok(sections_of(
        details_credits_of_json(&credit_rows)?,
        BridgeDetailsWork::listed(details_works_of_json(&work_rows)?),
        WorksPlace::AfterMusicians,
        BridgeWorksHeading::Works,
    ))
}

/// A track's Credits: the works it performs, then the Musicians and
/// Production credits that cover it. No row names tracks.
pub(crate) fn track_credit_sections(
    credit_rows: String,
    work_rows: String,
) -> Result<Vec<BridgeCreditsSection>, DbError> {
    use bae_records::records::details_rows::{details_credits_of_json, track_works_of_json};
    let works = track_works_of_json(&work_rows)?;
    let heading =
        if works.len() == 1 { BridgeWorksHeading::Work } else { BridgeWorksHeading::Works };
    Ok(sections_of(
        details_credits_of_json(&credit_rows)?,
        works.into_iter().map(BridgeDetailsWork::of_track).collect(),
        WorksPlace::First,
        heading,
    ))
}

/// Parts a surface joins with `separator`, in order, to draw one line.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeFactLine {
    pub separator: crate::types::BridgeTermLabel,
    pub terms: Vec<crate::types::BridgeFactTerm>,
}

/// The catalog's separator for a list of names.
const NAMES_SEPARATOR: &str = "core.label.list_separator";
/// The catalog's separator for the parts of a pressing's line.
const FACTS_SEPARATOR: &str = "core.audio.list_separator";

impl BridgeFactLine {
    fn names(names: Vec<String>) -> Self {
        Self {
            separator: localized(NAMES_SEPARATOR),
            terms: names
                .iter()
                .map(|name| super::BridgeFactTerm::Worded { label: verbatim(name) })
                .collect(),
        }
    }

    fn facts(terms: Vec<super::BridgeFactTerm>) -> Self {
        Self { separator: localized(FACTS_SEPARATOR), terms }
    }

    fn area(area: ReleaseArea) -> Self {
        Self::facts(vec![super::bridge_area_term(super::BridgeReleaseArea::from_core(area))])
    }

    /// The pressing's media with their counts, then its details.
    fn medium(facts: PressingFacts) -> Self {
        let facts = super::BridgePressingFacts::from_core(facts);
        let mut terms = super::bridge_media_terms(facts.media.clone());
        terms.extend(super::bridge_pressing_details(facts));
        Self::facts(terms)
    }
}

/// A fact of the release itself, which the release states.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeReleaseFact {
    Label {
        line: BridgeFactLine,
    },
    CatalogNumber {
        line: BridgeFactLine,
    },
    Country {
        line: BridgeFactLine,
    },
    /// The year Details shows: the release's own, else the album's.
    Released {
        year: i32,
    },
    /// Its media with their counts, then its details.
    Medium {
        line: BridgeFactLine,
    },
    Length {
        duration: crate::types::BridgeDurationUnits,
    },
    Audio {
        audio: crate::types::BridgeSourceAudioSummary,
    },
}

/// A section of what Details says of the release itself, with the rows it
/// has.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeReleaseSection {
    Release {
        facts: Vec<BridgeReleaseFact>,
    },
    /// One link for each catalog that describes the release.
    Catalogs {
        records: Vec<BridgeReleaseRecord>,
    },
}

/// The Mac sheet's edition line: the release's label and catalog number, then
/// its country, each only when the release states it.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeEditionLine {
    pub label: Option<BridgeFactLine>,
    pub catalog_number: Option<BridgeFactLine>,
    pub country: Option<BridgeFactLine>,
}

/// The Mac sheet's copy line: the release's medium, then its length, each
/// only when the release states it.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeCopyLine {
    pub medium: Option<BridgeFactLine>,
    pub length: Option<crate::types::BridgeDurationUnits>,
}

/// What the Mac sheet's head and left column say of the release: the year,
/// the edition, copy and audio lines, each `None` when the release states
/// none of its values, and the catalogs' links.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeReleaseHead {
    pub year: Option<i32>,
    /// The year a phone's edition line starts with: the release's own, left
    /// out where it is the album's year.
    pub edition_year: Option<i32>,
    pub edition: Option<BridgeEditionLine>,
    pub copy: Option<BridgeCopyLine>,
    pub audio: Option<crate::types::BridgeSourceAudioSummary>,
    pub catalogs: Vec<BridgeReleaseRecord>,
}

/// What a release states of itself, each value only when it states it.
struct StatedValues {
    label_names: Vec<String>,
    catalog_numbers: Vec<String>,
    area: Option<ReleaseArea>,
    /// The year Details shows: the release's own, else the album's.
    year: Option<i32>,
    /// The release's own year, left out where it is the album's year.
    edition_year: Option<i32>,
    /// Its media with their counts and its details, at least one of them.
    medium: Option<PressingFacts>,
    length: Option<super::BridgeDurationUnits>,
    audio: Option<super::BridgeSourceAudioSummary>,
    catalogs: Vec<BridgeReleaseRecord>,
}

impl StatedValues {
    fn of(stated: StatedRelease, album_year: Option<i32>) -> Result<Self, DbError> {
        use bae_records::records::pressing_columns::{facts_of_columns, labels_of_json};
        let facts = facts_of_columns(
            stated.country,
            stated.region,
            stated.status.as_deref(),
            stated.packaging.as_deref(),
            &stated.discogs_details,
            &stated.media,
        )?;
        let labels: Vec<ReleaseLabel> = labels_of_json(&stated.labels)?;
        let lines = bae_types::pressing::label_lines(&labels);
        let total_duration_ms = u64::try_from(stated.total_duration).map_err(|_error| {
            DbError::unreadable("a release's total length", stated.total_duration)
        })?;
        let audio = stated
            .audio_summary
            .as_deref()
            .map(bae_records::source_audio::SourceAudioSummary::of_stored_json)
            .transpose()
            .map_err(|reason| DbError::unreadable("a release's audio", reason))?;
        Ok(Self {
            label_names: lines.iter().flat_map(|line| line.names.clone()).collect(),
            catalog_numbers: lines.iter().flat_map(|line| line.catalog_numbers.clone()).collect(),
            area: facts.area,
            year: stated.year.or(album_year),
            edition_year: stated.year.filter(|year| Some(*year) != album_year),
            medium: (!facts.media.is_empty() || facts.has_details()).then_some(facts),
            length: bae_util::duration::DurationUnits::from_millis(total_duration_ms)
                .map(super::BridgeDurationUnits::from_core),
            audio: audio.map(super::BridgeSourceAudioSummary::from_core),
            catalogs: bae_records::records::read::records_of_json(&stated.records)?
                .into_iter()
                .map(BridgeReleaseRecord::from_core)
                .collect(),
        })
    }

    /// What the Mac sheet's head and left column say of the release.
    fn head(self) -> BridgeReleaseHead {
        let label = (!self.label_names.is_empty()).then(|| BridgeFactLine::names(self.label_names));
        let catalog_number =
            (!self.catalog_numbers.is_empty()).then(|| BridgeFactLine::names(self.catalog_numbers));
        let country = self.area.map(BridgeFactLine::area);
        let medium = self.medium.map(BridgeFactLine::medium);
        let length = self.length;
        BridgeReleaseHead {
            year: self.year,
            edition_year: self.edition_year,
            edition: (label.is_some() || catalog_number.is_some() || country.is_some())
                .then_some(BridgeEditionLine { label, catalog_number, country }),
            copy: (medium.is_some() || length.is_some())
                .then_some(BridgeCopyLine { medium, length }),
            audio: self.audio,
            catalogs: self.catalogs,
        }
    }

    /// The sections of what Details says of the release itself, with the rows
    /// each has.
    fn sections(self) -> Vec<BridgeReleaseSection> {
        let facts: Vec<BridgeReleaseFact> = [
            (!self.label_names.is_empty()).then(|| BridgeReleaseFact::Label {
                line: BridgeFactLine::names(self.label_names),
            }),
            (!self.catalog_numbers.is_empty()).then(|| BridgeReleaseFact::CatalogNumber {
                line: BridgeFactLine::names(self.catalog_numbers),
            }),
            self.area.map(|area| BridgeReleaseFact::Country { line: BridgeFactLine::area(area) }),
            self.year.map(|year| BridgeReleaseFact::Released { year }),
            self.medium
                .map(|facts| BridgeReleaseFact::Medium { line: BridgeFactLine::medium(facts) }),
            self.length.map(|duration| BridgeReleaseFact::Length { duration }),
            self.audio.map(|audio| BridgeReleaseFact::Audio { audio }),
        ]
        .into_iter()
        .flatten()
        .collect();
        [
            (!facts.is_empty()).then_some(BridgeReleaseSection::Release { facts }),
            (!self.catalogs.is_empty())
                .then_some(BridgeReleaseSection::Catalogs { records: self.catalogs }),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

/// The head of the Details of the release `stated`, of an album of
/// `album_year`.
pub(crate) fn release_head(
    stated: StatedRelease,
    album_year: Option<i32>,
) -> Result<BridgeReleaseHead, DbError> {
    Ok(StatedValues::of(stated, album_year)?.head())
}

/// The Release and Catalogs sections of the release `stated`, of an album of
/// `album_year`.
pub(crate) fn release_fact_sections(
    stated: StatedRelease,
    album_year: Option<i32>,
) -> Result<Vec<BridgeReleaseSection>, DbError> {
    Ok(StatedValues::of(stated, album_year)?.sections())
}

#[cfg(test)]
#[path = "release_details_tests.rs"]
mod tests;
