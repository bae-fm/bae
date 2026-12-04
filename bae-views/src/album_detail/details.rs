//! An album's Details and a track's Credits as the apps draw them: the
//! sections that have rows, in the order the screen lists them, each fact that
//! has a value, each name with the page the library has for it, and each row
//! with the tracks it covers only when they are fewer than every track. The
//! apps iterate and draw: they test no emptiness, join no lists and pick no
//! fallback.

use bae_records::records::details_rows::{
    DbDetailsCredit, DbDetailsWork, DbNamedPerson, DbPersonPage, DbTrackRun, DbTrackWork,
};
use bae_records::ImageRef;
use bae_types::credit_role::{CreditSection, CreditedAs};
use bae_types::credits::CreditLine;
use bae_types::pressing::{PressingFacts, ReleaseArea};

/// The page a name opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersonLink {
    /// The page of the artist with this id.
    Artist(String),
    /// The page of the composer with this id.
    Composer(String),
}

/// A name a list shows. It opens the page of the person it names: every
/// credited person has one, the artist's unless only the composer list shows
/// them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameLink {
    pub name: String,
    pub link: PersonLink,
    /// The person's main picture, when a list shows them and they have one.
    pub picture: Option<ImageRef>,
}

impl NameLink {
    fn from_raw(raw: DbNamedPerson) -> Self {
        let link = match raw.page {
            Some(DbPersonPage::Composer) => PersonLink::Composer(raw.person_id.clone()),
            Some(DbPersonPage::Artist) | None => PersonLink::Artist(raw.person_id.clone()),
        };
        let picture = bae_records::person_image_ref(&raw.person_id, raw.picture_version);
        NameLink { name: raw.name, link, picture }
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

/// The tracks a row covers: fewer than every track of the release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoveredTracks {
    /// One track, as its position text.
    One(String),
    /// Several tracks, in playing order: one run of more than one track, or
    /// several runs.
    Runs(Vec<TrackRun>),
}

impl CoveredTracks {
    /// The tracks `runs` hold, or `None` for none: a row covering every track.
    fn of(runs: Vec<DbTrackRun>) -> Option<Self> {
        let mut runs: Vec<TrackRun> = runs.into_iter().map(TrackRun::from_raw).collect();
        match runs.as_slice() {
            [] => None,
            [run] if run.count == 1 => Some(CoveredTracks::One(runs.remove(0).first)),
            _ => Some(CoveredTracks::Runs(runs)),
        }
    }
}

/// The names a line shows, at least one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeopleLine {
    pub people: Vec<NameLink>,
}

impl PeopleLine {
    /// The names `people` hold, or `None` for none.
    fn of(people: Vec<DbNamedPerson>) -> Option<Self> {
        (!people.is_empty())
            .then(|| PeopleLine { people: people.into_iter().map(NameLink::from_raw).collect() })
    }
}

/// One credit row: a role, the people who share it over the same tracks, and
/// those tracks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailsCredit {
    pub role: CreditedAs,
    pub people: Vec<NameLink>,
    /// The picture a row that shows one draws: the first of `people` who has
    /// one.
    pub picture: Option<ImageRef>,
    /// The tracks the row covers; `None` for a row covering every track.
    pub tracks: Option<CoveredTracks>,
}

impl DetailsCredit {
    fn from_raw(raw: DbDetailsCredit) -> Self {
        let tracks = CoveredTracks::of(raw.runs());
        let people: Vec<NameLink> = raw.people.into_iter().map(NameLink::from_raw).collect();
        DetailsCredit {
            role: raw.role,
            picture: people.iter().find_map(|person| person.picture.clone()),
            people,
            tracks,
        }
    }
}

/// One work, with its composers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailsWork {
    pub work_id: String,
    pub title: String,
    /// How many listed works it is a part of: the apps indent a part by it.
    pub depth: u32,
    /// The work whose page the row opens: the work itself, and for a part the
    /// work it is listed under.
    pub page_work_id: String,
    /// The work's composers; `None` for a work with none.
    pub composers: Option<PeopleLine>,
    /// The tracks that perform it; `None` when they are every track.
    pub tracks: Option<CoveredTracks>,
}

impl DetailsWork {
    fn from_raw(raw: DbDetailsWork) -> Self {
        DetailsWork {
            page_work_id: raw.work_id.clone(),
            work_id: raw.work_id,
            title: raw.title,
            depth: raw.depth,
            composers: PeopleLine::of(raw.composers),
            tracks: CoveredTracks::of(raw.tracks),
        }
    }

    /// The works of a release in the order they are listed: each part opens
    /// the page of the work above it that it is listed under.
    fn listed(raw: Vec<DbDetailsWork>) -> Vec<Self> {
        let mut open: Vec<String> = Vec::new();
        raw.into_iter()
            .map(|work| {
                open.truncate(work.depth as usize);
                let page_work_id = open.last().cloned();
                open.push(work.work_id.clone());
                let mut listed = Self::from_raw(work);
                if let Some(page_work_id) = page_work_id {
                    listed.page_work_id = page_work_id;
                }
                listed
            })
            .collect()
    }

    /// A work a track performs: no part of another, and no tracks to name.
    fn of_track(raw: DbTrackWork) -> Self {
        DetailsWork {
            page_work_id: raw.work_id.clone(),
            work_id: raw.work_id,
            title: raw.title,
            depth: 0,
            composers: PeopleLine::of(raw.composers),
            tracks: None,
        }
    }
}

/// How the works section is headed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorksHeading {
    /// One work.
    Work,
    /// Several works, or a release's works.
    Works,
}

/// A section of credits and works, with the rows it has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreditsSection {
    Musicians { credits: Vec<DetailsCredit> },
    Works { heading: WorksHeading, works: Vec<DetailsWork> },
    Production { credits: Vec<DetailsCredit> },
    Other { credits: Vec<DetailsCredit> },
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
fn credit_sections(
    credits: Vec<DbDetailsCredit>,
    works: Vec<DetailsWork>,
    place: WorksPlace,
    heading: WorksHeading,
) -> Vec<CreditsSection> {
    let mut musicians = Vec::new();
    let mut production = Vec::new();
    let mut other = Vec::new();
    for row in credits {
        let section = row.section;
        let credit = DetailsCredit::from_raw(row);
        match section {
            CreditSection::Musicians => musicians.push(credit),
            CreditSection::Production => production.push(credit),
            CreditSection::Other => other.push(credit),
        }
    }
    let musicians =
        (!musicians.is_empty()).then_some(CreditsSection::Musicians { credits: musicians });
    let works = (!works.is_empty()).then_some(CreditsSection::Works { heading, works });
    let ordered = match place {
        WorksPlace::AfterMusicians => [musicians, works],
        WorksPlace::First => [works, musicians],
    };
    ordered
        .into_iter()
        .chain([
            (!production.is_empty()).then_some(CreditsSection::Production { credits: production }),
            (!other.is_empty()).then_some(CreditsSection::Other { credits: other }),
        ])
        .flatten()
        .collect()
}

/// A fact of the release itself, which the release states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReleaseFact {
    /// The names of the labels it is on, each once.
    Label {
        names: Vec<String>,
    },
    /// The catalog numbers it has, each once.
    CatalogNumber {
        numbers: Vec<String>,
    },
    Country {
        area: ReleaseArea,
    },
    /// The year Details shows: the release's own, else the album's.
    Released {
        year: i32,
    },
    /// Its media with their counts and its details, at least one of them.
    Medium {
        facts: PressingFacts,
    },
    Length {
        duration: bae_util::duration::DurationUnits,
    },
    Audio {
        summary: bae_records::source_audio::SourceAudioSummary,
    },
}

/// The edition line of a Mac's Details: the release's label and catalog number,
/// then its country, each only when the release states it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditionLine {
    pub label: Option<Vec<String>>,
    pub catalog_number: Option<Vec<String>>,
    pub country: Option<ReleaseArea>,
}

/// The copy line of a Mac's Details: the release's medium, then its length,
/// each only when the release states it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyLine {
    pub medium: Option<PressingFacts>,
    pub length: Option<bae_util::duration::DurationUnits>,
}

/// What a Mac's Details says in its head and left column: the year, the
/// edition, copy and audio lines (each `None` when the release states none of
/// its values) and the catalogs' links.
#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseHead {
    pub year: Option<i32>,
    /// The year a phone's edition line starts with: the release's own, left
    /// out where it is the album's year.
    pub edition_year: Option<i32>,
    pub edition: Option<EditionLine>,
    pub copy: Option<CopyLine>,
    pub audio: Option<bae_records::source_audio::SourceAudioSummary>,
    pub catalogs: Vec<bae_catalogs::records::ReleaseRecord>,
}

impl ReleaseHead {
    fn of(
        facts: &[ReleaseFact],
        edition_year: Option<i32>,
        catalogs: Vec<bae_catalogs::records::ReleaseRecord>,
    ) -> Self {
        let label = facts.iter().find_map(|fact| match fact {
            ReleaseFact::Label { names } => Some(names.clone()),
            _ => None,
        });
        let catalog_number = facts.iter().find_map(|fact| match fact {
            ReleaseFact::CatalogNumber { numbers } => Some(numbers.clone()),
            _ => None,
        });
        let country = facts.iter().find_map(|fact| match fact {
            ReleaseFact::Country { area } => Some(*area),
            _ => None,
        });
        let medium = facts.iter().find_map(|fact| match fact {
            ReleaseFact::Medium { facts } => Some(facts.clone()),
            _ => None,
        });
        let length = facts.iter().find_map(|fact| match fact {
            ReleaseFact::Length { duration } => Some(*duration),
            _ => None,
        });
        ReleaseHead {
            year: facts.iter().find_map(|fact| match fact {
                ReleaseFact::Released { year } => Some(*year),
                _ => None,
            }),
            edition_year,
            edition: (label.is_some() || catalog_number.is_some() || country.is_some())
                .then_some(EditionLine { label, catalog_number, country }),
            copy: (medium.is_some() || length.is_some()).then_some(CopyLine { medium, length }),
            audio: facts.iter().find_map(|fact| match fact {
                ReleaseFact::Audio { summary } => Some(summary.clone()),
                _ => None,
            }),
            catalogs,
        }
    }
}

/// A section of what Details says of the release itself, with the rows it
/// has.
#[derive(Debug, Clone, PartialEq)]
pub enum ReleaseSection {
    Release {
        facts: Vec<ReleaseFact>,
    },
    /// One link for each catalog that describes the release.
    Catalogs {
        records: Vec<bae_catalogs::records::ReleaseRecord>,
    },
}

/// An album's Details: its title and artist, then the release's facts and catalogs,
/// then its credits and works, each section only when it has rows.
#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseDetails {
    pub release_id: String,
    pub album_id: String,
    pub title: String,
    pub artist_line: CreditLine,
    /// The release's own cover, or `None` when it has none.
    pub cover: Option<ImageRef>,
    /// What a Mac draws of the release in its head and left column.
    pub head: ReleaseHead,
    pub release_sections: Vec<ReleaseSection>,
    pub credit_sections: Vec<CreditsSection>,
}

impl ReleaseDetails {
    pub(crate) fn of(
        detail: bae_records::DbReleaseDetail,
        album: bae_records::DbAlbum,
        artists: &[bae_records::credits::LibraryCredit],
        credits: Vec<DbDetailsCredit>,
        works: Vec<DbDetailsWork>,
    ) -> Self {
        let release = detail.release;
        let cover = bae_records::cover_ref(
            &release.id,
            detail.cover.as_ref().map(|cover| cover.version.clone()),
        );
        let labels = bae_types::pressing::label_lines(&release.pressing.typed.labels);
        let names: Vec<String> = labels.iter().flat_map(|line| line.names.clone()).collect();
        let numbers: Vec<String> =
            labels.iter().flat_map(|line| line.catalog_numbers.clone()).collect();
        let facts: Vec<ReleaseFact> = [
            (!names.is_empty()).then_some(ReleaseFact::Label { names }),
            (!numbers.is_empty()).then_some(ReleaseFact::CatalogNumber { numbers }),
            release.pressing.facts.area.map(|area| ReleaseFact::Country { area }),
            release.pressing.typed.year.or(album.year).map(|year| ReleaseFact::Released { year }),
            (!release.pressing.facts.media.is_empty() || release.pressing.facts.has_details())
                .then(|| ReleaseFact::Medium { facts: release.pressing.facts.clone() }),
            bae_util::duration::DurationUnits::from_millis(detail.total_duration_ms)
                .map(|duration| ReleaseFact::Length { duration }),
            detail.files.source_audio.map(|summary| ReleaseFact::Audio { summary }),
        ]
        .into_iter()
        .flatten()
        .collect();
        // The edition line shows the release's own year, and leaves it out where it is the album's year.
        let edition_year = release.pressing.typed.year.filter(|year| Some(*year) != album.year);
        let head = ReleaseHead::of(&facts, edition_year, detail.records.clone());
        let release_sections = [
            (!facts.is_empty()).then_some(ReleaseSection::Release { facts }),
            (!detail.records.is_empty())
                .then_some(ReleaseSection::Catalogs { records: detail.records }),
        ]
        .into_iter()
        .flatten()
        .collect();
        ReleaseDetails {
            release_id: release.id,
            album_id: release.album_id,
            title: album.title,
            artist_line: bae_records::credits::linked_library_line(artists),
            cover,
            head,
            release_sections,
            credit_sections: credit_sections(
                credits,
                DetailsWork::listed(works),
                WorksPlace::AfterMusicians,
                WorksHeading::Works,
            ),
        }
    }
}

/// A track's Credits: the works it performs, then the Musicians and
/// Production credits that cover it, each section only when it has rows. No
/// row names tracks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackCredits {
    pub track_id: String,
    pub title: String,
    /// The track's position label on its release: "A1", or its number.
    pub position_text: String,
    pub sections: Vec<CreditsSection>,
}

impl TrackCredits {
    pub(crate) fn of(
        track_id: String,
        title: String,
        position_text: String,
        works: Vec<DbTrackWork>,
        credits: Vec<DbDetailsCredit>,
    ) -> Self {
        let heading = if works.len() == 1 { WorksHeading::Work } else { WorksHeading::Works };
        TrackCredits {
            track_id,
            title,
            position_text,
            sections: credit_sections(
                credits,
                works.into_iter().map(DetailsWork::of_track).collect(),
                WorksPlace::First,
                heading,
            ),
        }
    }
}
