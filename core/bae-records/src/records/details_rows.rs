//! The lists an album's Details and a track's Credits show, as
//! [`ReleaseSections`](super::work_fragments::ReleaseSections) and
//! [`TrackSections`](super::work_fragments::TrackSections) write them in JSON:
//! credit rows by section, works with their composers, and the tracks each
//! covers.

use super::*;
use bae_types::credit_role::{CreditSection, CreditedAs};
use bae_types::mediums::TrackPosition;

/// The page bae has for a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DbPersonPage {
    /// The artist's page.
    Artist,
    /// The composer's page, for a name with no artist page.
    Composer,
}

/// A name a list shows, with the id of the artist it names and the page the
/// library has for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbNamedPerson {
    pub person_id: String,
    pub name: String,
    /// `None` when the library has no page for the artist.
    pub page: Option<DbPersonPage>,
    /// The version of the artist's main picture; `None` when the library has
    /// no picture for the artist or the row shows text only.
    pub picture_version: Option<String>,
}

/// Consecutive tracks of a release, in playing order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbTrackRun<P = TrackPosition> {
    pub first: P,
    pub last: P,
    /// How many tracks the run holds.
    pub count: u32,
}

/// A track of a release by where it plays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbPlacedTrack {
    pub position: TrackPosition,
    /// Its number among all the release's tracks in playing order.
    pub rank: u32,
}

/// One row of a release's credits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbDetailsCredit {
    pub role: CreditedAs,
    pub section: CreditSection,
    pub people: Vec<DbNamedPerson>,
    /// The tracks the row covers, in playing order; empty for a row covering
    /// every track.
    pub tracks: Vec<DbPlacedTrack>,
}

impl DbDetailsCredit {
    /// The tracks the row covers as runs of consecutive tracks.
    pub fn runs(&self) -> Vec<DbTrackRun> {
        runs_of(placed(&self.tracks))
    }
}

/// One row of a release's Details works.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbDetailsWork {
    pub work_id: String,
    pub title: String,
    /// How many works it is a part of, among those listed.
    pub depth: u32,
    /// The work this entry is listed under, when it is a part.
    pub parent_work_id: Option<String>,
    pub composers: Vec<DbNamedPerson>,
    /// The tracks that perform it, in playing order; empty when they are
    /// every track.
    pub tracks: Vec<DbTrackRun>,
}

/// One work a track performs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbTrackWork {
    pub work_id: String,
    pub title: String,
    pub composers: Vec<DbNamedPerson>,
}

#[derive(serde::Deserialize)]
struct NamedPersonJson {
    id: String,
    name: String,
    page: Option<String>,
    picture: Option<String>,
}

#[derive(serde::Deserialize)]
struct PlaceJson {
    kind: String,
    ordinal: u32,
    number: u32,
    rank: u32,
}

#[derive(serde::Deserialize)]
struct CreditJson {
    role: String,
    role_words: Option<String>,
    qualifiers: String,
    section: String,
    people: Vec<NamedPersonJson>,
    tracks: Option<Vec<PlaceJson>>,
}

#[derive(serde::Deserialize)]
struct WorkJson {
    work_id: String,
    title: String,
    depth: u32,
    parent_work_id: Option<String>,
    composers: Vec<NamedPersonJson>,
    tracks: Vec<PlaceJson>,
}

#[derive(serde::Deserialize)]
struct TrackWorkJson {
    work_id: String,
    title: String,
    composers: Vec<NamedPersonJson>,
}

fn persons_of(document: &str, people: Vec<NamedPersonJson>) -> Result<Vec<DbNamedPerson>, DbError> {
    people
        .into_iter()
        .map(|person| {
            Ok(DbNamedPerson {
                person_id: person.id,
                name: person.name,
                picture_version: person.picture,
                page: match person.page.as_deref() {
                    None => None,
                    Some("artist") => Some(DbPersonPage::Artist),
                    Some("composer") => Some(DbPersonPage::Composer),
                    Some(other) => {
                        return Err(DbError::unreadable(
                            document,
                            format!("unknown page kind {other:?}"),
                        ))
                    }
                },
            })
        })
        .collect()
}

fn places_of(document: &str, places: Vec<PlaceJson>) -> Result<Vec<DbPlacedTrack>, DbError> {
    places
        .into_iter()
        .map(|place| {
            Ok(DbPlacedTrack {
                position: super::release_tracks::track_position_of(
                    &place.kind,
                    place.ordinal,
                    place.number,
                )
                .map_err(|reason| DbError::unreadable(document, reason))?,
                rank: place.rank,
            })
        })
        .collect()
}

/// The runs of consecutive ranks among `places`, which are in playing order.
/// The runs of consecutive tracks among `places`, each a track's number in playing order
/// with its position, in that order.
pub fn runs_of<P: Clone>(places: impl IntoIterator<Item = (u32, P)>) -> Vec<DbTrackRun<P>> {
    let mut runs: Vec<(DbTrackRun<P>, u32)> = Vec::new();
    for (place, position) in places {
        match runs.last_mut() {
            Some((run, rank)) if *rank + 1 == place => {
                run.last = position;
                run.count += 1;
                *rank = place;
            }
            _ => {
                runs.push((DbTrackRun { first: position.clone(), last: position, count: 1 }, place))
            }
        }
    }
    runs.into_iter().map(|(run, _)| run).collect()
}

fn placed(places: &[DbPlacedTrack]) -> impl Iterator<Item = (u32, TrackPosition)> + '_ {
    places.iter().map(|place| (place.rank, place.position.clone()))
}

/// The credit rows of a release's or a track's document `json`, in its order.
pub fn details_credits_of_json(json: &str) -> Result<Vec<DbDetailsCredit>, DbError> {
    const DOCUMENT: &str = "the credits of a release's details";
    let rows: Vec<CreditJson> = serde_json::from_str(json)
        .map_err(|error| DbError::unreadable_json(DOCUMENT, json, error))?;
    rows.into_iter()
        .map(|credit| {
            Ok(DbDetailsCredit {
                role: CreditedAs::from_columns(&credit.role, credit.role_words, &credit.qualifiers)
                    .map_err(|error| DbError::unreadable(DOCUMENT, error.to_string()))?,
                section: CreditSection::from_key(&credit.section).ok_or_else(|| {
                    DbError::unreadable(DOCUMENT, format!("unknown section {:?}", credit.section))
                })?,
                people: persons_of(DOCUMENT, credit.people)?,
                tracks: places_of(DOCUMENT, credit.tracks.unwrap_or_default())?,
            })
        })
        .collect()
}

/// The work rows of a release's document `json`, in its order.
pub fn details_works_of_json(json: &str) -> Result<Vec<DbDetailsWork>, DbError> {
    const DOCUMENT: &str = "the works of a release's details";
    let rows: Vec<WorkJson> = serde_json::from_str(json)
        .map_err(|error| DbError::unreadable_json(DOCUMENT, json, error))?;
    rows.into_iter()
        .map(|work| {
            Ok(DbDetailsWork {
                work_id: work.work_id,
                title: work.title,
                depth: work.depth,
                parent_work_id: work.parent_work_id,
                composers: persons_of(DOCUMENT, work.composers)?,
                tracks: runs_of(placed(&places_of(DOCUMENT, work.tracks)?)),
            })
        })
        .collect()
}

/// The works of a track's document `json`, in the order the track performs them.
pub fn track_works_of_json(json: &str) -> Result<Vec<DbTrackWork>, DbError> {
    const DOCUMENT: &str = "the works of a track's credits";
    let rows: Vec<TrackWorkJson> = serde_json::from_str(json)
        .map_err(|error| DbError::unreadable_json(DOCUMENT, json, error))?;
    rows.into_iter()
        .map(|work| {
            Ok(DbTrackWork {
                work_id: work.work_id,
                title: work.title,
                composers: persons_of(DOCUMENT, work.composers)?,
            })
        })
        .collect()
}
