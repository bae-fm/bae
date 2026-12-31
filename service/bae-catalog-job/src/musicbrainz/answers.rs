//! The answers, as MusicBrainz writes them in JSON, with the fields bae reads.
//! A release has no annotation and nothing about its covers.

use super::database::{Database, Date, Group, Recording, Release, UNKNOWN};
use super::rows::Text;
use crate::BuildError;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use std::borrow::Cow;

#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
struct Artist<'a> {
    id: &'a str,
    name: &'a str,
    sort_name: &'a str,
}

#[derive(Serialize)]
struct Credit<'a> {
    name: &'a str,
    joinphrase: &'a str,
    artist: Artist<'a>,
}

#[derive(Serialize)]
struct Label<'a> {
    id: &'a str,
    name: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
struct LabelInfo<'a> {
    catalog_number: Option<&'a str>,
    label: Option<Label<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
struct GroupRef<'a> {
    id: &'a str,
    title: &'a str,
    first_release_date: String,
    secondary_types: Vec<&'a str>,
}

/// What a search result and a release's own answer both state.
#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
struct Head<'a> {
    id: &'a str,
    title: &'a str,
    disambiguation: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    date: Option<String>,
    country: Option<&'a str>,
    status: Option<&'a str>,
    packaging: Option<&'a str>,
    barcode: Option<&'a str>,
    artist_credit: Vec<Credit<'a>>,
    release_group: GroupRef<'a>,
    label_info: Vec<LabelInfo<'a>>,
}

#[derive(Serialize)]
struct EntryMedium<'a> {
    format: Option<&'a str>,
}

#[derive(Serialize)]
struct Entry<'a> {
    #[serde(flatten)]
    head: Head<'a>,
    media: Vec<EntryMedium<'a>>,
}

#[derive(Serialize)]
struct Disc<'a> {
    id: &'a str,
}

#[derive(Serialize)]
struct TrackRecording<'a> {
    relations: Vec<Relation<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
struct Track<'a> {
    position: u32,
    number: Cow<'a, str>,
    title: &'a str,
    length: Option<u32>,
    artist_credit: Vec<Credit<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    recording: Option<TrackRecording<'a>>,
}

#[derive(Serialize)]
struct Medium<'a> {
    format: Option<&'a str>,
    discs: Vec<Disc<'a>>,
    tracks: Vec<Track<'a>>,
}

#[derive(Serialize)]
struct ReleaseAnswer<'a> {
    #[serde(flatten)]
    head: Head<'a>,
    media: Vec<Medium<'a>>,
    relations: Vec<Relation<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
struct GroupAnswer<'a> {
    id: &'a str,
    title: &'a str,
    first_release_date: String,
    artist_credit: Vec<Credit<'a>>,
    relations: Vec<Relation<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
struct RecordingAnswer<'a> {
    id: &'a str,
    title: &'a str,
    artist_credit: Vec<Credit<'a>>,
    isrcs: Vec<&'a str>,
}

#[derive(Serialize)]
struct Work<'a> {
    id: &'a str,
    title: &'a str,
    disambiguation: &'a str,
    r#type: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    relations: Option<Vec<Relation<'a>>>,
}

#[derive(Serialize)]
pub(super) struct Url<'a> {
    pub(super) resource: &'a str,
}

/// What a relationship is to, under the name of its kind.
#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Target<'a> {
    Artist(Artist<'a>),
    Work(Box<Work<'a>>),
    Url(Url<'a>),
}

/// An object whose members are in one order on every build.
#[derive(Default)]
pub(super) struct Members<'a>(Vec<(&'a str, &'a str)>);

impl Members<'_> {
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Serialize for Members<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for (name, value) in &self.0 {
            map.serialize_entry(name, value)?;
        }
        map.end()
    }
}

/// A relationship's type and what qualifies it.
#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) struct Typed<'a> {
    pub(super) r#type: &'a str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(super) attributes: Vec<&'a str>,
    #[serde(skip_serializing_if = "Members::is_empty")]
    pub(super) attribute_ids: Members<'a>,
    #[serde(skip_serializing_if = "Members::is_empty")]
    pub(super) attribute_credits: Members<'a>,
    #[serde(skip_serializing_if = "Members::is_empty")]
    pub(super) attribute_values: Members<'a>,
}

#[derive(Serialize)]
#[serde(rename_all = "kebab-case")]
struct Relation<'a> {
    #[serde(flatten)]
    typed: Typed<'a>,
    target_type: &'static str,
    direction: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    target_credit: Option<&'a str>,
    #[serde(flatten)]
    target: Target<'a>,
}

pub(super) fn direction(forward: bool) -> &'static str {
    match forward {
        true => "forward",
        false => "backward",
    }
}

/// A date as MusicBrainz writes it: the year, and the month and day it knows.
pub(super) fn written(date: Date) -> String {
    let Date { year, month, day } = date;
    match (month, day) {
        (UNKNOWN, _) => format!("{year:04}"),
        (month, UNKNOWN) => format!("{year:04}-{month:02}"),
        (month, day) => format!("{year:04}-{month:02}-{day:02}"),
    }
}

pub(super) fn json(answer: &impl Serialize) -> Result<Vec<u8>, BuildError> {
    serde_json::to_vec(answer).map_err(BuildError::Json)
}

pub(super) struct Answers<'a>(pub(super) &'a Database);

impl<'a> Answers<'a> {
    fn text(&self, text: Text) -> &'a str {
        self.0.strings.get(text)
    }

    fn stated(&self, text: Text) -> Option<&'a str> {
        (!text.is_empty()).then(|| self.text(text))
    }

    fn artist(&self, id: u32) -> Result<Artist<'a>, BuildError> {
        let artist = self.0.artists.named(id, "artist")?;
        Ok(Artist {
            id: self.text(artist.gid),
            name: self.text(artist.name),
            sort_name: self.text(artist.sort_name),
        })
    }

    fn credit(&self, id: u32) -> Result<Vec<Credit<'a>>, BuildError> {
        self.0
            .credits
            .get(id)
            .iter()
            .map(|name| {
                Ok(Credit {
                    name: self.text(name.name),
                    joinphrase: self.text(name.join),
                    artist: self.artist(name.artist)?,
                })
            })
            .collect()
    }

    /// The artists of a credit as one line, as a search matches it.
    pub(super) fn credit_line(&self, id: u32) -> String {
        self.0
            .credits
            .get(id)
            .iter()
            .flat_map(|name| [self.text(name.name), self.text(name.join)])
            .collect()
    }

    pub(super) fn first_date(group: &Group) -> String {
        group.first_date.map(written).unwrap_or_default()
    }

    fn head(&self, id: u32, release: &Release) -> Result<Head<'a>, BuildError> {
        let db = self.0;
        let group = db.groups.named(release.group, "release group")?;
        let event = db.events.get(id);
        let label_info = db
            .labels_of_release
            .get(id)
            .iter()
            .map(|held| {
                let label = match held.label {
                    Some(id) => {
                        let label = db.labels.named(id, "label")?;
                        Some(Label { id: self.text(label.gid), name: self.text(label.name) })
                    }
                    None => None,
                };
                Ok(LabelInfo { catalog_number: self.stated(held.catalog_number), label })
            })
            .collect::<Result<_, BuildError>>()?;
        Ok(Head {
            id: self.text(release.gid),
            title: self.text(release.name),
            disambiguation: self.text(release.comment),
            date: event.and_then(|event| event.date).map(written),
            country: event
                .and_then(|event| event.area)
                .and_then(|area| db.countries.get(area))
                .map(String::as_str),
            status: release
                .status
                .map(|id| db.statuses.named(id, "status"))
                .transpose()?
                .map(String::as_str),
            packaging: release
                .packaging
                .map(|id| db.packagings.named(id, "packaging"))
                .transpose()?
                .map(String::as_str),
            barcode: self.stated(release.barcode),
            artist_credit: self.credit(release.credit)?,
            release_group: GroupRef {
                id: self.text(group.gid),
                title: self.text(group.name),
                first_release_date: Self::first_date(group),
                secondary_types: self.secondary_types(release.group)?,
            },
            label_info,
        })
    }

    /// The names of the group's secondary types.
    pub(super) fn secondary_types(&self, group: u32) -> Result<Vec<&'a str>, BuildError> {
        let db = self.0;
        db.secondary_types_of_group
            .get(group)
            .iter()
            .map(|&id| Ok(db.secondary_types.named(id, "secondary type")?.name.as_str()))
            .collect()
    }

    fn format(&self, format: Option<u32>) -> Result<Option<&'a str>, BuildError> {
        let db = self.0;
        Ok(format.map(|id| db.formats.named(id, "format")).transpose()?.map(String::as_str))
    }

    /// What a search result shows of the release.
    pub(super) fn entry(&self, id: u32, release: &Release) -> Result<Vec<u8>, BuildError> {
        let media = self
            .0
            .media
            .get(id)
            .iter()
            .map(|medium| Ok(EntryMedium { format: self.format(medium.format)? }))
            .collect::<Result<_, BuildError>>()?;
        json(&Entry { head: self.head(id, release)?, media })
    }

    /// The type of the link and its attributes.
    pub(super) fn typed(&self, link: u32) -> Result<Typed<'a>, BuildError> {
        let db = self.0;
        let kind = db.link_type_names.named(*db.link_types.named(link, "link")?, "link type")?;
        let mut attributes = Vec::new();
        let mut ids = Members::default();
        let mut credits = Members::default();
        let mut values = Members::default();
        for &id in db.link_attributes.get(link) {
            let attribute = db.attribute_types.named(id, "attribute")?;
            let name = attribute.name.as_str();
            attributes.push(name);
            ids.0.push((name, &attribute.gid));
            if let Some(credit) = db.attribute_credits.get(&(link, id)) {
                credits.0.push((name, credit));
            }
            if let Some(value) = db.attribute_values.get(&(link, id)) {
                values.0.push((name, value));
            }
        }
        Ok(Typed {
            r#type: kind,
            attributes,
            attribute_ids: ids,
            attribute_credits: credits,
            attribute_values: values,
        })
    }

    /// A relationship of `link`'s type to `target`.
    fn relation(
        &self,
        link: u32,
        forward: bool,
        credit: Option<&'a str>,
        target: Target<'a>,
    ) -> Result<Relation<'a>, BuildError> {
        Ok(Relation {
            typed: self.typed(link)?,
            target_type: match target {
                Target::Artist(_) => "artist",
                Target::Work(_) => "work",
                Target::Url(_) => "url",
            },
            direction: direction(forward),
            target_credit: credit,
            target,
        })
    }

    fn artist_relations(
        &self,
        relations: &[super::database::Relation],
    ) -> Result<Vec<Relation<'a>>, BuildError> {
        relations
            .iter()
            .map(|held| {
                let target = Target::Artist(self.artist(held.other)?);
                self.relation(held.link, held.forward, self.stated(held.credit), target)
            })
            .collect()
    }

    /// A work, and with `relations` its artists and the works it has a
    /// relationship to, which state none of their own.
    fn work(&self, id: u32, relations: bool) -> Result<Work<'a>, BuildError> {
        let db = self.0;
        let work = db.works.named(id, "work")?;
        let relations = match relations {
            true => {
                let mut relations = self.artist_relations(db.work_artists.get(id))?;
                for held in db.work_works.get(id) {
                    let target = Target::Work(Box::new(self.work(held.other, false)?));
                    relations.push(self.relation(held.link, held.forward, None, target)?);
                }
                Some(relations)
            }
            false => None,
        };
        Ok(Work {
            id: self.text(work.gid),
            title: self.text(work.name),
            disambiguation: self.text(work.comment),
            r#type: work
                .kind
                .map(|id| db.work_types.named(id, "work type"))
                .transpose()?
                .map(String::as_str),
            relations,
        })
    }

    fn url_relations(
        &self,
        relations: &[super::database::UrlRelation],
    ) -> Result<Vec<Relation<'a>>, BuildError> {
        relations
            .iter()
            .map(|held| {
                let target = Target::Url(Url { resource: self.text(held.address) });
                self.relation(held.link, true, None, target)
            })
            .collect()
    }

    fn track(&self, track: &super::database::Track) -> Result<Track<'a>, BuildError> {
        let db = self.0;
        let mut relations = self.artist_relations(db.recording_artists.get(track.recording))?;
        for held in db.recording_works.get(track.recording) {
            let target = Target::Work(Box::new(self.work(held.other, true)?));
            relations.push(self.relation(held.link, held.forward, None, target)?);
        }
        let number = match track.number.is_empty() {
            true => Cow::Owned(track.position.to_string()),
            false => Cow::Borrowed(db.track_names.get(track.number)),
        };
        Ok(Track {
            position: track.position,
            number,
            title: db.track_names.get(track.name),
            length: track.length,
            artist_credit: self.credit(track.credit)?,
            recording: (!relations.is_empty()).then_some(TrackRecording { relations }),
        })
    }

    /// The work's own answer, with its artists and the works it has a
    /// relationship to.
    pub(super) fn whole_work(&self, id: u32) -> Result<Vec<u8>, BuildError> {
        json(&self.work(id, true)?)
    }

    /// The release's own answer.
    pub(super) fn release(&self, id: u32, release: &Release) -> Result<Vec<u8>, BuildError> {
        let db = self.0;
        let media = db
            .media
            .get(id)
            .iter()
            .map(|medium| {
                Ok(Medium {
                    format: self.format(medium.format)?,
                    discs: db
                        .discs
                        .get(medium.id)
                        .iter()
                        .map(|&disc| Disc { id: self.text(disc) })
                        .collect(),
                    tracks: db
                        .tracks
                        .get(medium.id)
                        .iter()
                        .filter(|track| !track.hidden)
                        .map(|track| self.track(track))
                        .collect::<Result<_, _>>()?,
                })
            })
            .collect::<Result<_, BuildError>>()?;
        let mut relations = self.artist_relations(db.release_artists.get(id))?;
        relations.extend(self.url_relations(db.release_urls.get(id))?);
        json(&ReleaseAnswer { head: self.head(id, release)?, media, relations })
    }

    /// The release group's answer.
    pub(super) fn group(&self, id: u32, group: &Group) -> Result<Vec<u8>, BuildError> {
        json(&GroupAnswer {
            id: self.text(group.gid),
            title: self.text(group.name),
            first_release_date: Self::first_date(group),
            artist_credit: self.credit(group.credit)?,
            relations: self.url_relations(self.0.group_urls.get(id))?,
        })
    }

    /// What an ISRC search shows of the recording, without its releases.
    pub(super) fn recording(&self, id: u32, recording: &Recording) -> Result<Vec<u8>, BuildError> {
        json(&RecordingAnswer {
            id: self.text(recording.gid),
            title: self.text(recording.name),
            artist_credit: self.credit(recording.credit)?,
            isrcs: self.0.isrcs.get(id).iter().map(|&code| self.text(code)).collect(),
        })
    }
}
