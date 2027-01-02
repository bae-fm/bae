//! The answers about people, as MusicBrainz writes them in JSON, with the
//! fields bae reads. An artist has no annotation.

use super::super::answers::{direction, json, written, Answers, Typed, Url};
use super::super::database::Release;
use super::super::rows::Text;
use super::tables::{PartialDate, People, Relationship, Target};
use crate::BuildError;
use serde::Serialize;

#[derive(Serialize)]
struct LifeSpan {
    begin: Option<String>,
    end: Option<String>,
    ended: bool,
}

/// What MusicBrainz says of an artist in its short fields.
#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
struct Says<'a> {
    id: &'a str,
    name: &'a str,
    disambiguation: &'a str,
    r#type: Option<&'a str>,
    country: Option<&'a str>,
    life_span: LifeSpan,
}

#[derive(Serialize)]
struct Alias<'a> {
    name: &'a str,
    r#type: Option<&'a str>,
}

#[derive(Serialize)]
struct Named<'a> {
    id: &'a str,
    name: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum LinkedTo<'a> {
    Url(Url<'a>),
    Artist(Named<'a>),
}

/// A relationship of an artist's own document: a link or a band membership.
#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
struct Link<'a> {
    #[serde(flatten)]
    typed: Typed<'a>,
    target_type: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    direction: Option<&'static str>,
    #[serde(flatten)]
    target: LinkedTo<'a>,
}

#[derive(Serialize)]
struct ArtistAnswer<'a> {
    #[serde(flatten)]
    says: Says<'a>,
    aliases: Vec<Alias<'a>>,
    relations: Vec<Link<'a>>,
}

/// A name a credit prints and what follows it.
#[derive(Serialize)]
struct Printed<'a> {
    name: &'a str,
    joinphrase: &'a str,
}

/// A release group as a list shows it.
#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
struct ListedGroup<'a> {
    id: &'a str,
    title: &'a str,
    first_release_date: String,
    secondary_types: Vec<&'a str>,
    artist_credit: Vec<Printed<'a>>,
}

/// A release group as a recording's releases name it.
#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
struct ReleasedIn<'a> {
    id: &'a str,
    title: &'a str,
    secondary_types: Vec<&'a str>,
}

/// A release as a list of a group's releases or of a recording's shows it.
#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
struct ListedRelease<'a> {
    id: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    artist_credit: Option<Vec<Printed<'a>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    release_group: Option<ReleasedIn<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
struct RecordingAnswer<'a> {
    id: &'a str,
    artist_credit: Vec<Printed<'a>>,
    releases: Vec<ListedRelease<'a>>,
}

#[derive(Serialize)]
struct Targeted<'a> {
    id: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum RelatedTo<'a> {
    ReleaseGroup(Box<ListedGroup<'a>>),
    Release(Targeted<'a>),
    Recording(Targeted<'a>),
}

/// A relationship of an artist to a release group, a release or a recording.
#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
struct Role<'a> {
    #[serde(flatten)]
    typed: Typed<'a>,
    target_type: &'static str,
    #[serde(flatten)]
    target: RelatedTo<'a>,
}

/// A date as MusicBrainz writes a partial one.
fn partial(date: PartialDate) -> Option<String> {
    let PartialDate { year, month, day } = date;
    if year.is_none() && month.is_none() && day.is_none() {
        return None;
    }
    let year = year.map_or_else(|| "????".to_string(), |year| format!("{year:04}"));
    Some(match (month, day) {
        (None, None) => year,
        (Some(month), None) => format!("{year}-{month:02}"),
        (month, Some(day)) => {
            let month = month.map_or_else(|| "??".to_string(), |month| format!("{month:02}"));
            format!("{year}-{month}-{day:02}")
        }
    })
}

pub(super) struct PeopleAnswers<'a> {
    pub(super) releases: &'a Answers<'a>,
    pub(super) people: &'a People,
}

impl<'a> PeopleAnswers<'a> {
    fn text(&self, text: Text) -> &'a str {
        self.releases.0.strings.get(text)
    }

    fn own(&self, text: Text) -> &'a str {
        self.people.strings.get(text)
    }

    fn says(&self, id: u32) -> Result<Says<'a>, BuildError> {
        let db = self.releases.0;
        let artist = db.artists.named(id, "artist")?;
        let facts = self.people.facts.named(id, "artist")?;
        Ok(Says {
            id: self.text(artist.gid),
            name: self.text(artist.name),
            disambiguation: self.own(facts.comment),
            r#type: facts
                .kind
                .map(|kind| self.people.artist_types.named(kind, "artist type"))
                .transpose()?
                .map(String::as_str),
            country: facts
                .area
                .and_then(|area| self.people.countries.get(area))
                .map(String::as_str),
            life_span: LifeSpan {
                begin: partial(facts.begin),
                end: partial(facts.end),
                ended: facts.ended,
            },
        })
    }

    /// What a search result shows of the artist.
    pub(super) fn found(&self, id: u32) -> Result<Vec<u8>, BuildError> {
        json(&self.says(id)?)
    }

    /// The artist's own answer: its band memberships and its links.
    pub(super) fn artist(&self, id: u32) -> Result<Vec<u8>, BuildError> {
        let db = self.releases.0;
        let aliases = self
            .people
            .aliases
            .get(id)
            .iter()
            .map(|alias| {
                let kind = alias
                    .kind
                    .map(|kind| self.people.alias_types.named(kind, "alias type"))
                    .transpose()?;
                Ok(Alias { name: self.own(alias.name), r#type: kind.map(String::as_str) })
            })
            .collect::<Result<_, BuildError>>()?;
        let mut relations = Vec::new();
        for held in self.people.memberships.get(id) {
            let other = db.artists.named(held.other, "artist")?;
            relations.push(Link {
                typed: self.releases.typed(held.link)?,
                target_type: "artist",
                direction: Some(direction(held.forward)),
                target: LinkedTo::Artist(Named {
                    id: self.text(other.gid),
                    name: self.text(other.name),
                }),
            });
        }
        for held in self.people.urls.get(id) {
            relations.push(Link {
                typed: self.releases.typed(held.link)?,
                target_type: "url",
                direction: None,
                target: LinkedTo::Url(Url { resource: self.own(held.address) }),
            });
        }
        json(&ArtistAnswer { says: self.says(id)?, aliases, relations })
    }

    fn printed(&self, credit: u32) -> Vec<Printed<'a>> {
        self.releases
            .0
            .credits
            .get(credit)
            .iter()
            .map(|name| Printed { name: self.text(name.name), joinphrase: self.text(name.join) })
            .collect()
    }

    /// The release group as a list of an artist shows it.
    fn group(&self, id: u32) -> Result<ListedGroup<'a>, BuildError> {
        let group = self.releases.0.groups.named(id, "release group")?;
        Ok(ListedGroup {
            id: self.text(group.gid),
            title: self.text(group.name),
            first_release_date: Answers::first_date(group),
            secondary_types: self.releases.secondary_types(id)?,
            artist_credit: self.printed(group.credit),
        })
    }

    pub(super) fn listed_group(&self, id: u32) -> Result<Vec<u8>, BuildError> {
        json(&self.group(id)?)
    }

    /// The release with its status and date.
    fn release(&self, id: u32, release: &Release) -> Result<ListedRelease<'a>, BuildError> {
        let db = self.releases.0;
        let status =
            release.status.map(|status| db.statuses.named(status, "status")).transpose()?;
        let date = db.events.get(id).and_then(|event| event.date);
        Ok(ListedRelease {
            id: self.text(release.gid),
            status: status.map(String::as_str),
            date: date.map(written),
            artist_credit: None,
            release_group: None,
        })
    }

    /// The release as a list of its group's releases shows it.
    pub(super) fn group_release(&self, id: u32) -> Result<Vec<u8>, BuildError> {
        let release = self.releases.0.releases.named(id, "release")?;
        json(&self.release(id, release)?)
    }

    /// A recording's answer: its credit, and each of `releases` it is on. A
    /// release states its credit where it isn't the recording's.
    pub(super) fn recording(&self, id: u32, releases: &[u32]) -> Result<Vec<u8>, BuildError> {
        let db = self.releases.0;
        let recording = self.people.recordings.get(&id).ok_or_else(|| {
            BuildError::Malformed(format!("the dump names recording {id} and lacks it"))
        })?;
        let listed = releases
            .iter()
            .map(|&id| {
                let release = db.releases.named(id, "release")?;
                let group = db.groups.named(release.group, "release group")?;
                let mut listed = self.release(id, release)?;
                listed.artist_credit =
                    (release.credit != recording.credit).then(|| self.printed(release.credit));
                listed.release_group = Some(ReleasedIn {
                    id: self.text(group.gid),
                    title: self.text(group.name),
                    secondary_types: self.releases.secondary_types(release.group)?,
                });
                Ok(listed)
            })
            .collect::<Result<_, BuildError>>()?;
        json(&RecordingAnswer {
            id: self.own(recording.gid),
            artist_credit: self.printed(recording.credit),
            releases: listed,
        })
    }

    pub(super) fn relationship(&self, held: &Relationship) -> Result<Vec<u8>, BuildError> {
        let db = self.releases.0;
        let (target_type, target) = match held.kind {
            Target::ReleaseGroup => {
                ("release_group", RelatedTo::ReleaseGroup(Box::new(self.group(held.target)?)))
            }
            Target::Release => {
                let release = db.releases.named(held.target, "release")?;
                ("release", RelatedTo::Release(Targeted { id: self.text(release.gid) }))
            }
            Target::Recording => {
                let recording = self.people.recordings.get(&held.target).ok_or_else(|| {
                    let id = held.target;
                    BuildError::Malformed(format!("the dump names recording {id} and lacks it"))
                })?;
                ("recording", RelatedTo::Recording(Targeted { id: self.own(recording.gid) }))
            }
        };
        json(&Role { typed: self.releases.typed(held.link)?, target_type, target })
    }
}
