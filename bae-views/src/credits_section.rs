//! Credit sections of release Details and track Credits, shaped from the
//! credit and work documents of one read.

use bae_records::records::details_rows::{
    details_credits_of_json, details_works_of_json, track_works_of_json, DbDetailsCredit,
    DbNamedPerson, DbPersonPage, DbTrackRun,
};
use bae_records::ImageRef;
use bae_store::DbError;
use bae_types::credit_role::{CreditSection, CreditedAs};
use bae_types::credits::PersonPageLink;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameLink {
    pub name: String,
    pub link: Option<PersonPageLink>,
    pub picture: Option<ImageRef>,
}

impl From<DbNamedPerson> for NameLink {
    fn from(person: DbNamedPerson) -> Self {
        let picture = bae_records::person_image_ref(&person.person_id, person.picture_version);
        let link = person.page.map(|page| match page {
            DbPersonPage::Artist => PersonPageLink::Artist { id: person.person_id },
            DbPersonPage::Composer => PersonPageLink::Composer { id: person.person_id },
        });
        Self { name: person.name, link, picture }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeopleLine {
    pub people: Vec<NameLink>,
}

impl PeopleLine {
    fn of(people: Vec<DbNamedPerson>) -> Option<Self> {
        (!people.is_empty())
            .then(|| Self { people: people.into_iter().map(NameLink::from).collect() })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackRun {
    pub first: String,
    pub last: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoveredTracks {
    One { position: String },
    Runs { runs: Vec<TrackRun> },
}

impl CoveredTracks {
    fn of(runs: Vec<DbTrackRun>) -> Option<Self> {
        match runs.as_slice() {
            [] => None,
            [run] if run.count == 1 => Some(Self::One { position: run.first.text() }),
            _ => Some(Self::Runs {
                runs: runs
                    .into_iter()
                    .map(|run| TrackRun {
                        first: run.first.text(),
                        last: run.last.text(),
                        count: run.count,
                    })
                    .collect(),
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailsCredit {
    pub role: CreditedAs,
    pub people: Vec<NameLink>,
    pub picture: Option<ImageRef>,
    pub tracks: Option<CoveredTracks>,
}

impl From<DbDetailsCredit> for DetailsCredit {
    fn from(credit: DbDetailsCredit) -> Self {
        let tracks = CoveredTracks::of(credit.runs());
        let people: Vec<NameLink> = credit.people.into_iter().map(NameLink::from).collect();
        let picture = people.iter().find_map(|person| person.picture.clone());
        Self { role: credit.role, people, picture, tracks }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailsWork {
    pub work_id: String,
    pub title: String,
    pub depth: u32,
    pub page_work_id: String,
    pub composers: Option<PeopleLine>,
    pub tracks: Option<CoveredTracks>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorksHeading {
    Work,
    Works,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreditsSection {
    Musicians { credits: Vec<DetailsCredit> },
    Works { heading: WorksHeading, works: Vec<DetailsWork> },
    Production { credits: Vec<DetailsCredit> },
    Other { credits: Vec<DetailsCredit> },
}

impl CreditsSection {
    /// A release's works follow Musicians and always use the plural heading.
    pub fn of_release(credit_rows: &str, work_rows: &str) -> Result<Vec<Self>, DbError> {
        let works = details_works_of_json(work_rows)?
            .into_iter()
            .map(|work| DetailsWork {
                work_id: work.work_id,
                title: work.title,
                depth: work.depth,
                page_work_id: work.page_work_id,
                composers: PeopleLine::of(work.composers),
                tracks: CoveredTracks::of(work.tracks),
            })
            .collect();
        Self::from_rows(credit_rows, works, WorksHeading::Works, false)
    }

    /// A track lists its works first and heads the section by their count.
    pub fn of_track(credit_rows: &str, work_rows: &str) -> Result<Vec<Self>, DbError> {
        let works = track_works_of_json(work_rows)?;
        let heading = if works.len() == 1 { WorksHeading::Work } else { WorksHeading::Works };
        let works = works
            .into_iter()
            .map(|work| DetailsWork {
                page_work_id: work.work_id.clone(),
                work_id: work.work_id,
                title: work.title,
                depth: 0,
                composers: PeopleLine::of(work.composers),
                tracks: None,
            })
            .collect();
        Self::from_rows(credit_rows, works, heading, true)
    }

    fn from_rows(
        credit_rows: &str,
        works: Vec<DetailsWork>,
        heading: WorksHeading,
        works_first: bool,
    ) -> Result<Vec<Self>, DbError> {
        let mut musicians = Vec::new();
        let mut production = Vec::new();
        let mut other = Vec::new();
        for row in details_credits_of_json(credit_rows)? {
            let section = match row.section {
                CreditSection::Musicians => &mut musicians,
                CreditSection::Production => &mut production,
                CreditSection::Other => &mut other,
            };
            section.push(DetailsCredit::from(row));
        }
        let musicians = (!musicians.is_empty()).then_some(Self::Musicians { credits: musicians });
        let works = (!works.is_empty()).then_some(Self::Works { heading, works });
        let first = if works_first { [works, musicians] } else { [musicians, works] };
        Ok(first
            .into_iter()
            .chain([
                (!production.is_empty()).then_some(Self::Production { credits: production }),
                (!other.is_empty()).then_some(Self::Other { credits: other }),
            ])
            .flatten()
            .collect())
    }
}
