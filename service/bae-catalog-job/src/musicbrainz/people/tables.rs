//! What MusicBrainz says of its artists and what each has a part in, loaded
//! from the extracted files beside the tables the releases need.

use super::super::database::{collation, name_key, places, Database, Relation, UrlRelation};
use super::super::rows::{rows, ById, Grouped, Row, Strings, Text};
use crate::BuildError;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// A date of which MusicBrainz may know any part.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct PartialDate {
    pub(super) year: Option<i32>,
    pub(super) month: Option<u32>,
    pub(super) day: Option<u32>,
}

/// What an artist's row states beside its names.
#[derive(Clone, Copy)]
pub(super) struct Facts {
    pub(super) comment: Text,
    pub(super) begin: PartialDate,
    pub(super) end: PartialDate,
    pub(super) ended: bool,
    pub(super) kind: Option<u32>,
    pub(super) area: Option<u32>,
}

#[derive(Clone, Copy)]
pub(super) struct Alias {
    pub(super) name: Text,
    pub(super) kind: Option<u32>,
}

/// What a relationship of an artist leads to, in the order a list states them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Target {
    ReleaseGroup,
    Release,
    Recording,
}

/// One relationship of an artist to a release group, a release or a recording.
#[derive(Clone, Copy)]
pub(super) struct Relationship {
    pub(super) kind: Target,
    pub(super) link: u32,
    pub(super) target: u32,
}

/// A recording that an artist has a relationship to.
#[derive(Clone, Copy)]
pub(super) struct Performed {
    pub(super) gid: Text,
    pub(super) credit: u32,
}

#[derive(Default)]
pub(super) struct People {
    pub(super) strings: Strings,
    pub(super) facts: ById<Facts>,
    pub(super) artist_types: ById<String>,
    pub(super) alias_types: ById<String>,
    /// Each artist's aliases, by name.
    pub(super) aliases: Grouped<Alias>,
    /// Each artist's band memberships, both those of its members and those in
    /// other bands, in MusicBrainz's order.
    pub(super) memberships: Grouped<Relation>,
    pub(super) urls: Grouped<UrlRelation>,
    pub(super) relationships: Grouped<Relationship>,
    pub(super) recordings: HashMap<u32, Performed>,
    /// The works each artist's relationships and recordings lead to, in the
    /// order of their names.
    pub(super) works: Grouped<u32>,
    pub(super) artist_redirects: Vec<(String, u32)>,
    pub(super) work_redirects: Vec<(String, u32)>,
    pub(super) recording_redirects: Vec<(String, u32)>,
}

fn redirects(tables: &Path, table: &str) -> Result<Vec<(String, u32)>, BuildError> {
    let mut redirects = Vec::new();
    rows(tables, table, |row| {
        redirects.push((row.text(0)?.into_owned(), row.number(1)?));
        Ok(())
    })?;
    Ok(redirects)
}

fn date(row: &Row<'_>, at: usize) -> Result<PartialDate, BuildError> {
    Ok(PartialDate {
        year: row.signed(at)?,
        month: row.optional(at + 1)?,
        day: row.optional(at + 2)?,
    })
}

impl People {
    pub(super) fn load(tables: &Path, database: &Database) -> Result<Self, BuildError> {
        let mut people = Self::default();
        people.load_artists(tables)?;
        people.load_relationships(tables, database)?;
        people.load_memberships(tables, database)?;
        people.load_urls(tables, database)?;
        people.load_recordings(tables, database)?;
        people.artist_redirects = redirects(tables, "artist_gid_redirect")?;
        people.work_redirects = redirects(tables, "work_gid_redirect")?;
        people.recording_redirects = redirects(tables, "recording_gid_redirect")?;
        Ok(people)
    }

    fn load_artists(&mut self, tables: &Path) -> Result<(), BuildError> {
        rows(tables, "artist", |row| {
            let facts = Facts {
                begin: date(row, 4)?,
                end: date(row, 7)?,
                kind: row.optional(10)?,
                area: row.optional(11)?,
                comment: self.strings.put(&row.text(12)?)?,
                ended: row.flag(13),
            };
            self.facts.put(row.number(0)?, facts);
            Ok(())
        })?;
        self.artist_types = Database::names(tables, "artist_type")?;
        self.alias_types = Database::names(tables, "artist_alias_type")?;
        let mut aliases = Vec::new();
        rows(tables, "artist_alias", |row| {
            let alias = Alias { name: self.strings.put(&row.text(1)?)?, kind: row.optional(2)? };
            aliases.push((row.number(0)?, alias));
            Ok(())
        })?;
        let (strings, collation) = (&self.strings, collation());
        self.aliases = Grouped::new(aliases, |alias| {
            (name_key(&collation, strings.get(alias.name)), alias.kind)
        });
        Ok(())
    }

    fn load_relationships(&mut self, tables: &Path, database: &Database) -> Result<(), BuildError> {
        let mut relationships = Vec::new();
        for (kind, grouped) in [
            (Target::Recording, &database.recording_artists),
            (Target::Release, &database.release_artists),
        ] {
            for (target, relations) in grouped.iter() {
                relationships.extend(relations.iter().map(|relation| {
                    (relation.other, Relationship { kind, link: relation.link, target })
                }));
            }
        }
        rows(tables, "l_artist_release_group", |row| {
            let group = row.number(2)?;
            database.groups.named(group, "release group")?;
            let kind = Target::ReleaseGroup;
            let relationship = Relationship { kind, link: row.number(0)?, target: group };
            relationships.push((row.number(1)?, relationship));
            Ok(())
        })?;
        // The types' places in the order of their names.
        let types =
            places(database.link_type_names.iter().map(|(id, name)| (name.as_str(), id)).collect());
        let type_place =
            |link: u32| database.link_types.get(link).and_then(|&kind| types.get(kind)).copied();
        self.relationships = Grouped::new(relationships, |relationship| {
            let Relationship { kind, link, target } = *relationship;
            (kind, type_place(link), target, link)
        });
        Ok(())
    }

    fn load_memberships(&mut self, tables: &Path, database: &Database) -> Result<(), BuildError> {
        let membership = |link: u32| {
            database
                .link_types
                .get(link)
                .and_then(|&kind| database.link_type_names.get(kind))
                .is_some_and(|name| name == "member of band")
        };
        let mut memberships = Vec::new();
        rows(tables, "l_artist_artist", |row| {
            let link = row.number(0)?;
            if !membership(link) {
                return Ok(());
            }
            let (member, band, order) = (row.number(1)?, row.number(2)?, row.number(3)?);
            // The relationship runs from the member to the band.
            for (artist, other, forward) in [(member, band, true), (band, member, false)] {
                let relation = Relation { link, other, order, credit: Text::default(), forward };
                memberships.push((artist, relation));
            }
            Ok(())
        })?;
        self.memberships = Grouped::new(memberships, |relation| {
            (
                database.link_places.get(relation.link).copied(),
                relation.order,
                database.artist_places.get(relation.other).copied(),
                relation.other,
            )
        });
        Ok(())
    }

    fn load_urls(&mut self, tables: &Path, database: &Database) -> Result<(), BuildError> {
        let mut links = Vec::new();
        rows(tables, "l_artist_url", |row| {
            links.push((row.number(1)?, row.number(0)?, row.number(2)?));
            Ok(())
        })?;
        let linked: HashSet<u32> = links.iter().map(|&(_, _, url)| url).collect();
        let mut addresses = ById::default();
        rows(tables, "url", |row| {
            let id = row.number(0)?;
            if linked.contains(&id) {
                addresses.put(id, self.strings.put(&row.text(1)?)?);
            }
            Ok(())
        })?;
        let urls = links
            .into_iter()
            .map(|(artist, link, url)| {
                let address = *addresses.named(url, "address")?;
                Ok((artist, UrlRelation { link, address }))
            })
            .collect::<Result<Vec<_>, BuildError>>()?;
        let strings = &self.strings;
        self.urls = Grouped::new(urls, |url| {
            let name = database
                .link_types
                .get(url.link)
                .and_then(|&kind| database.link_type_names.get(kind));
            (name.cloned(), strings.get(url.address).to_string())
        });
        Ok(())
    }

    /// The recordings that artists have relationships to, and each artist's
    /// works, which its own relationships and its recordings lead to.
    fn load_recordings(&mut self, tables: &Path, database: &Database) -> Result<(), BuildError> {
        let mut works = Vec::new();
        for (work, relations) in database.work_artists.iter() {
            works.extend(relations.iter().map(|relation| (relation.other, work)));
        }
        let performed: HashSet<u32> =
            database.recording_artists.iter().map(|(recording, _)| recording).collect();
        rows(tables, "recording", |row| {
            let id = row.number(0)?;
            let credit = row.number(3)?;
            for relation in database.recording_works.get(id) {
                let names = database.credits.get(credit);
                works.extend(names.iter().map(|name| (name.artist, relation.other)));
            }
            if performed.contains(&id) {
                let recording = Performed { gid: self.strings.put(&row.text(1)?)?, credit };
                self.recordings.insert(id, recording);
            }
            Ok(())
        })?;
        works.par_sort_unstable();
        works.dedup();
        self.works = Grouped::new(works, |&work| (database.work_places.get(work).copied(), work));
        Ok(())
    }
}
