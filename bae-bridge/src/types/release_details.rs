//! An album's Details and a track's Credits as the apps draw them: each
//! section that has rows, in the order its screen lists them, each fact that
//! has a value, each name with the page the library has for it, and each row
//! with the tracks it covers only when they are fewer than every track. An app
//! iterates and draws what it gets.

use super::pressing::{localized, verbatim};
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

/// The names a line shows, at least one.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePeopleLine {
    pub people: Vec<BridgeNameLink>,
}

impl BridgePeopleLine {
    fn from_core(line: core::PeopleLine) -> Self {
        Self { people: line.people.into_iter().map(BridgeNameLink::from_core).collect() }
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
    fn from_core(tracks: core::CoveredTracks) -> Self {
        match tracks {
            core::CoveredTracks::One(position) => Self::One { position },
            core::CoveredTracks::Runs(runs) => Self::Runs {
                runs: runs
                    .into_iter()
                    .map(|run| BridgeTrackRun {
                        first: run.first,
                        last: run.last,
                        count: run.count,
                    })
                    .collect(),
            },
        }
    }
}

/// One credit row: a role, the people who share it over the same tracks, and
/// those tracks.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeDetailsCredit {
    pub role: BridgeCreditRole,
    pub people: Vec<BridgeNameLink>,
    /// The tracks the row covers; `None` for a row covering every track.
    pub tracks: Option<BridgeCoveredTracks>,
}

impl BridgeDetailsCredit {
    fn from_core(credit: core::DetailsCredit) -> Self {
        Self {
            role: BridgeCreditRole::from_core(credit.role),
            people: credit.people.into_iter().map(BridgeNameLink::from_core).collect(),
            tracks: credit.tracks.map(BridgeCoveredTracks::from_core),
        }
    }
}

fn credits_from_core(credits: Vec<core::DetailsCredit>) -> Vec<BridgeDetailsCredit> {
    credits.into_iter().map(BridgeDetailsCredit::from_core).collect()
}

/// One work, with its composers.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeDetailsWork {
    pub work_id: String,
    pub title: String,
    /// How many listed works it is a part of: the apps indent a part by it.
    pub depth: u32,
    /// The work's composers; `None` for a work with none.
    pub composers: Option<BridgePeopleLine>,
    /// The tracks that perform it; `None` when they are every track.
    pub tracks: Option<BridgeCoveredTracks>,
}

impl BridgeDetailsWork {
    fn from_core(work: core::DetailsWork) -> Self {
        Self {
            work_id: work.work_id,
            title: work.title,
            depth: work.depth,
            composers: work.composers.map(BridgePeopleLine::from_core),
            tracks: work.tracks.map(BridgeCoveredTracks::from_core),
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

impl BridgeCreditsSection {
    fn from_core(section: core::CreditsSection) -> Self {
        match section {
            core::CreditsSection::Musicians { credits } => {
                Self::Musicians { credits: credits_from_core(credits) }
            }
            core::CreditsSection::Works { heading, works } => Self::Works {
                heading: match heading {
                    core::WorksHeading::Work => BridgeWorksHeading::Work,
                    core::WorksHeading::Works => BridgeWorksHeading::Works,
                },
                works: works.into_iter().map(BridgeDetailsWork::from_core).collect(),
            },
            core::CreditsSection::Production { credits } => {
                Self::Production { credits: credits_from_core(credits) }
            }
            core::CreditsSection::Other { credits } => {
                Self::Other { credits: credits_from_core(credits) }
            }
        }
    }
}

/// Parts a surface joins with `separator`, in order, to draw one line.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeFactLine {
    pub separator: super::BridgeTermLabel,
    pub terms: Vec<super::BridgeFactTerm>,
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
}

/// A fact of the release itself, which the release states.
#[derive(Debug, Clone, uniffi::Enum)]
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
        duration: super::BridgeDurationUnits,
    },
    Audio {
        audio: super::BridgeSourceAudioSummary,
    },
}

impl BridgeReleaseFact {
    fn from_core(fact: core::ReleaseFact) -> Self {
        match fact {
            core::ReleaseFact::Label { names } => {
                Self::Label { line: BridgeFactLine::names(names) }
            }
            core::ReleaseFact::CatalogNumber { numbers } => {
                Self::CatalogNumber { line: BridgeFactLine::names(numbers) }
            }
            core::ReleaseFact::Country { area } => Self::Country {
                line: BridgeFactLine::facts(vec![super::bridge_area_term(
                    super::BridgeReleaseArea::from_core(area),
                )]),
            },
            core::ReleaseFact::Released { year } => Self::Released { year },
            core::ReleaseFact::Medium { facts } => {
                let facts = super::BridgePressingFacts::from_core(facts);
                let mut terms = super::bridge_media_terms(facts.media.clone());
                terms.extend(super::bridge_pressing_details(facts));
                Self::Medium { line: BridgeFactLine::facts(terms) }
            }
            core::ReleaseFact::Length { duration } => {
                Self::Length { duration: super::BridgeDurationUnits::from_core(duration) }
            }
            core::ReleaseFact::Audio { summary } => {
                Self::Audio { audio: super::BridgeSourceAudioSummary::from_core(summary) }
            }
        }
    }
}

/// A section of what Details says of the release itself, with the rows it
/// has.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeReleaseSection {
    Release {
        facts: Vec<BridgeReleaseFact>,
    },
    /// One link for each catalog that describes the release.
    Catalogs {
        records: Vec<BridgeReleaseRecord>,
    },
    /// The files no track plays from.
    Files {
        files: Vec<BridgeFile>,
    },
}

impl BridgeReleaseSection {
    fn from_core(section: core::ReleaseSection) -> Self {
        match section {
            core::ReleaseSection::Release { facts } => Self::Release {
                facts: facts.into_iter().map(BridgeReleaseFact::from_core).collect(),
            },
            core::ReleaseSection::Catalogs { records } => Self::Catalogs {
                records: records.into_iter().map(BridgeReleaseRecord::from_core).collect(),
            },
            core::ReleaseSection::Files { files } => {
                Self::Files { files: files.into_iter().map(BridgeFile::from_core).collect() }
            }
        }
    }
}

/// The Mac sheet's edition line: the release's label and catalog number, then
/// its country, each only when the release states it.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeEditionLine {
    pub label: Option<BridgeFactLine>,
    pub catalog_number: Option<BridgeFactLine>,
    pub country: Option<BridgeFactLine>,
}

/// The Mac sheet's copy line: the release's medium, then its length, each
/// only when the release states it.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeCopyLine {
    pub medium: Option<BridgeFactLine>,
    pub length: Option<super::BridgeDurationUnits>,
}

/// What the Mac sheet's head and left column say of the release: the year,
/// the edition, copy and audio lines, each `None` when the release states
/// none of its values, and the catalogs' links.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseHead {
    pub year: Option<i32>,
    pub edition: Option<BridgeEditionLine>,
    pub copy: Option<BridgeCopyLine>,
    pub audio: Option<super::BridgeSourceAudioSummary>,
    pub catalogs: Vec<BridgeReleaseRecord>,
}

impl BridgeReleaseHead {
    fn of(sections: &[BridgeReleaseSection]) -> Self {
        let facts: Vec<&BridgeReleaseFact> = sections
            .iter()
            .flat_map(|section| match section {
                BridgeReleaseSection::Release { facts } => facts.iter(),
                _ => [].iter(),
            })
            .collect();
        let line = |pick: fn(&BridgeReleaseFact) -> Option<&BridgeFactLine>| {
            facts.iter().find_map(|fact| pick(fact)).cloned()
        };
        let label = line(|fact| match fact {
            BridgeReleaseFact::Label { line } => Some(line),
            _ => None,
        });
        let catalog_number = line(|fact| match fact {
            BridgeReleaseFact::CatalogNumber { line } => Some(line),
            _ => None,
        });
        let country = line(|fact| match fact {
            BridgeReleaseFact::Country { line } => Some(line),
            _ => None,
        });
        let medium = line(|fact| match fact {
            BridgeReleaseFact::Medium { line } => Some(line),
            _ => None,
        });
        let length = facts.iter().find_map(|fact| match fact {
            BridgeReleaseFact::Length { duration } => Some(*duration),
            _ => None,
        });
        let audio = facts.iter().find_map(|fact| match fact {
            BridgeReleaseFact::Audio { audio } => Some(audio.clone()),
            _ => None,
        });
        let year = facts.iter().find_map(|fact| match fact {
            BridgeReleaseFact::Released { year } => Some(*year),
            _ => None,
        });
        let catalogs = sections
            .iter()
            .flat_map(|section| match section {
                BridgeReleaseSection::Catalogs { records } => records.clone(),
                _ => Vec::new(),
            })
            .collect();
        Self {
            year,
            edition: (label.is_some() || catalog_number.is_some() || country.is_some())
                .then_some(BridgeEditionLine { label, catalog_number, country }),
            copy: (medium.is_some() || length.is_some())
                .then_some(BridgeCopyLine { medium, length }),
            audio,
            catalogs,
        }
    }
}

/// An album's Details: its title and artist, then the release's facts, catalogs and
/// files, then its credits and works, each section only when it has rows.
/// A Mac draws the release's sections in one column and the credits in the
/// other; a phone draws the one list after the other.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeReleaseDetails {
    pub release_id: String,
    pub album_id: String,
    pub title: String,
    pub artist_line: super::BridgeCreditLine,
    /// The release's own cover; `None` when it has none.
    pub cover: Option<super::BridgeImageRef>,
    /// What a Mac's head and left column draw of the release.
    pub head: BridgeReleaseHead,
    pub release_sections: Vec<BridgeReleaseSection>,
    pub credit_sections: Vec<BridgeCreditsSection>,
}

impl BridgeReleaseDetails {
    pub(crate) fn from_core(details: core::ReleaseDetails) -> Self {
        let core::ReleaseDetails {
            release_id,
            album_id,
            title,
            artist_line,
            cover,
            release_sections,
            credit_sections,
        } = details;
        let release_sections: Vec<BridgeReleaseSection> =
            release_sections.into_iter().map(BridgeReleaseSection::from_core).collect();
        Self {
            release_id,
            album_id,
            title,
            artist_line: super::BridgeCreditLine::from_core(artist_line),
            cover: cover.map(super::BridgeImageRef::from_core),
            head: BridgeReleaseHead::of(&release_sections),
            release_sections,
            credit_sections: credit_sections
                .into_iter()
                .map(BridgeCreditsSection::from_core)
                .collect(),
        }
    }
}

/// A track's Credits: the works it performs, then the Musicians and
/// Production credits that cover it, each section only when it has rows. No
/// row names tracks.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeTrackCredits {
    pub track_id: String,
    pub title: String,
    /// The track's position label on its release: "A1", or its number.
    pub position_text: String,
    pub sections: Vec<BridgeCreditsSection>,
}

impl BridgeTrackCredits {
    pub(crate) fn from_core(credits: core::TrackCredits) -> Self {
        Self {
            track_id: credits.track_id,
            title: credits.title,
            position_text: credits.position_text,
            sections: credits.sections.into_iter().map(BridgeCreditsSection::from_core).collect(),
        }
    }
}

#[cfg(test)]
#[path = "release_details_tests.rs"]
mod tests;
