//! MusicBrainz's tables as the answers need them, loaded from the extracted
//! files.

use super::rows::{rows, ById, Grouped, Strings, Text};
use crate::BuildError;
use bae_util::name_key::NameKeys;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

#[derive(Clone, Copy)]
pub(super) struct Release {
    pub(super) gid: Text,
    pub(super) name: Text,
    pub(super) credit: u32,
    pub(super) group: u32,
    pub(super) status: Option<u32>,
    pub(super) packaging: Option<u32>,
    pub(super) barcode: Text,
    pub(super) comment: Text,
}

#[derive(Clone, Copy)]
pub(super) struct Group {
    pub(super) gid: Text,
    pub(super) name: Text,
    pub(super) credit: u32,
    /// Its primary type, such as an album's.
    pub(super) kind: Option<u32>,
    /// The earliest date any of its releases came out.
    pub(super) first_date: Option<Date>,
}

/// A date of which MusicBrainz may know the year alone, or the year and month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Date {
    pub(super) year: u32,
    /// Past every month where unknown, so that a known date orders first.
    pub(super) month: u32,
    pub(super) day: u32,
}

/// The month or day of a date that states none.
pub(super) const UNKNOWN: u32 = 99;

/// When and where a release first came out.
#[derive(Clone, Copy)]
pub(super) struct Event {
    pub(super) date: Option<Date>,
    pub(super) area: Option<u32>,
}

#[derive(Clone, Copy)]
pub(super) struct ReleaseLabel {
    pub(super) label: Option<u32>,
    pub(super) catalog_number: Text,
}

#[derive(Clone, Copy)]
pub(super) struct Label {
    pub(super) gid: Text,
    pub(super) name: Text,
}

#[derive(Clone, Copy)]
pub(super) struct Medium {
    pub(super) id: u32,
    pub(super) position: u32,
    pub(super) format: Option<u32>,
}

#[derive(Clone, Copy)]
pub(super) struct Track {
    pub(super) recording: u32,
    pub(super) credit: u32,
    pub(super) length: Option<u32>,
    pub(super) position: u32,
    /// The number printed, where it isn't the position.
    pub(super) number: Text,
    /// In [`Database::track_names`].
    pub(super) name: Text,
    /// A data track or a pregap, which a release's track list leaves out.
    pub(super) hidden: bool,
}

/// A recording that has an ISRC.
#[derive(Clone, Copy)]
pub(super) struct Recording {
    pub(super) gid: Text,
    pub(super) name: Text,
    pub(super) credit: u32,
}

#[derive(Clone, Copy)]
pub(super) struct CreditName {
    pub(super) place: u32,
    pub(super) artist: u32,
    pub(super) name: Text,
    pub(super) join: Text,
}

#[derive(Clone, Copy)]
pub(super) struct Artist {
    pub(super) gid: Text,
    pub(super) name: Text,
    pub(super) sort_name: Text,
}

#[derive(Clone, Copy)]
pub(super) struct Work {
    pub(super) gid: Text,
    pub(super) name: Text,
    pub(super) kind: Option<u32>,
    pub(super) comment: Text,
}

/// A relationship from one entity to another: an artist or a work.
#[derive(Clone, Copy)]
pub(super) struct Relation {
    pub(super) link: u32,
    pub(super) other: u32,
    /// The order an editor gave it among those of its type.
    pub(super) order: u32,
    pub(super) credit: Text,
    pub(super) forward: bool,
}

/// A relationship to an address.
#[derive(Clone, Copy)]
pub(super) struct UrlRelation {
    pub(super) link: u32,
    pub(super) address: Text,
}

/// A secondary type of release groups, such as a compilation.
pub(super) struct SecondaryType {
    pub(super) name: String,
    /// Where MusicBrainz lists it among the types.
    pub(super) order: u32,
}

pub(super) struct AttributeType {
    pub(super) name: String,
    pub(super) gid: String,
}

#[derive(Default)]
pub(super) struct Database {
    pub(super) strings: Strings,
    pub(super) track_names: Strings,
    pub(super) releases: ById<Release>,
    pub(super) groups: ById<Group>,
    pub(super) releases_of_group: Grouped<u32>,
    /// Each group's secondary types, in MusicBrainz's order.
    pub(super) secondary_types_of_group: Grouped<u32>,
    pub(super) secondary_types: ById<SecondaryType>,
    pub(super) events: ById<Event>,
    pub(super) labels_of_release: Grouped<ReleaseLabel>,
    pub(super) labels: ById<Label>,
    pub(super) media: Grouped<Medium>,
    pub(super) discs: Grouped<Text>,
    pub(super) tracks: Grouped<Track>,
    pub(super) recordings: HashMap<u32, Recording>,
    pub(super) isrcs: Grouped<Text>,
    pub(super) credits: Grouped<CreditName>,
    pub(super) artists: ById<Artist>,
    pub(super) works: ById<Work>,
    pub(super) recording_artists: Grouped<Relation>,
    pub(super) release_artists: Grouped<Relation>,
    pub(super) work_artists: Grouped<Relation>,
    pub(super) recording_works: Grouped<Relation>,
    pub(super) work_works: Grouped<Relation>,
    pub(super) release_urls: Grouped<UrlRelation>,
    pub(super) group_urls: Grouped<UrlRelation>,
    /// Each link's place in MusicBrainz's order of relationships.
    pub(super) link_places: ById<u32>,
    /// Each artist's place in the order of sort names, and each work's in the
    /// order of names.
    pub(super) artist_places: ById<u32>,
    pub(super) work_places: ById<u32>,
    pub(super) link_types: ById<u32>,
    pub(super) link_type_names: ById<String>,
    pub(super) link_attributes: Grouped<u32>,
    pub(super) attribute_types: ById<AttributeType>,
    pub(super) attribute_credits: HashMap<(u32, u32), String>,
    pub(super) attribute_values: HashMap<(u32, u32), String>,
    pub(super) formats: ById<String>,
    pub(super) statuses: ById<String>,
    pub(super) packagings: ById<String>,
    pub(super) work_types: ById<String>,
    /// Each area that is a country, by its code.
    pub(super) countries: ById<String>,
    /// Each area's name.
    pub(super) areas: ById<String>,
    pub(super) release_redirects: Vec<(String, u32)>,
    pub(super) group_redirects: Vec<(String, u32)>,
}

impl<T: Send> Default for Grouped<T> {
    fn default() -> Self {
        Grouped::new(Vec::new(), |_| ())
    }
}

/// MusicBrainz's collation: ICU's root order, lowercase before uppercase and
/// numbers by their value.
pub(super) fn collation() -> Arc<NameKeys> {
    NameKeys::for_language("und-u-kf-lower-kn").expect("the collation's tag is valid")
}

/// A key that orders names as MusicBrainz does: by its collation, and names the
/// collation holds equal by their bytes.
pub(super) fn name_key(collation: &NameKeys, name: &str) -> (Vec<u8>, String) {
    (collation.key(name), name.to_string())
}

/// Each id's place in the order of its key; ids with equal keys share a place.
pub(super) fn places<K: Ord + Send>(mut keys: Vec<(K, u32)>) -> ById<u32> {
    use rayon::prelude::*;
    keys.par_sort();
    let mut places = ById::default();
    let mut place = 0;
    for at in 0..keys.len() {
        if at > 0 && keys[at].0 != keys[at - 1].0 {
            place += 1;
        }
        places.put(keys[at].1, place);
    }
    places
}

impl Database {
    pub(super) fn load(tables: &Path) -> Result<Self, BuildError> {
        let mut db = Database::default();
        db.load_releases(tables)?;
        db.load_credits(tables)?;
        db.load_media(tables)?;
        db.load_recordings(tables)?;
        db.load_relations(tables)?;
        Ok(db)
    }

    /// The name of the type of a relationship's link.
    pub(super) fn link_type_name(&self, link: u32) -> Result<&str, BuildError> {
        let kind = *self.link_types.named(link, "link")?;
        Ok(self.link_type_names.named(kind, "link type")?)
    }

    /// Group relationships to URLs, whose addresses are in `strings`, by their
    /// type and then their address.
    pub(super) fn group_urls_by_type(
        &self,
        strings: &Strings,
        urls: Vec<(u32, UrlRelation)>,
    ) -> Result<Grouped<UrlRelation>, BuildError> {
        let names = urls
            .iter()
            .map(|(_, url)| Ok((url.link, self.link_type_name(url.link)?)))
            .collect::<Result<HashMap<_, _>, BuildError>>()?;
        Ok(Grouped::new(urls, |url| (names[&url.link], strings.get(url.address).to_string())))
    }

    pub(super) fn names(tables: &Path, table: &str) -> Result<ById<String>, BuildError> {
        let mut names = ById::default();
        rows(tables, table, |row| {
            names.put(row.number(0)?, row.text(1)?.into_owned());
            Ok(())
        })?;
        Ok(names)
    }

    fn load_releases(&mut self, tables: &Path) -> Result<(), BuildError> {
        let mut of_group = Vec::new();
        rows(tables, "release", |row| {
            let id = row.number(0)?;
            let release = Release {
                gid: self.strings.put(&row.text(1)?)?,
                name: self.strings.put(&row.text(2)?)?,
                credit: row.number(3)?,
                group: row.number(4)?,
                status: row.optional(5)?,
                packaging: row.optional(6)?,
                barcode: self.strings.put(&row.text(7)?)?,
                comment: self.strings.put(&row.text(8)?)?,
            };
            of_group.push((release.group, id));
            self.releases.put(id, release);
            Ok(())
        })?;
        self.releases_of_group = Grouped::new(of_group, |id| *id);
        rows(tables, "release_group", |row| {
            let group = Group {
                gid: self.strings.put(&row.text(1)?)?,
                name: self.strings.put(&row.text(2)?)?,
                credit: row.number(3)?,
                kind: row.optional(4)?,
                first_date: None,
            };
            self.groups.put(row.number(0)?, group);
            Ok(())
        })?;
        for (_, release) in self.releases.iter() {
            self.groups.named(release.group, "release group")?;
        }
        self.load_secondary_types(tables)?;
        self.load_events(tables)?;

        rows(tables, "label", |row| {
            let label = Label {
                gid: self.strings.put(&row.text(1)?)?,
                name: self.strings.put(&row.text(2)?)?,
            };
            self.labels.put(row.number(0)?, label);
            Ok(())
        })?;
        let mut of_release = Vec::new();
        rows(tables, "release_label", |row| {
            let label = ReleaseLabel {
                label: row.optional(1)?,
                catalog_number: self.strings.put(&row.text(2)?)?,
            };
            of_release.push((row.number(0)?, label));
            Ok(())
        })?;
        // By catalog number and then the label's name, those lacking one last.
        let (strings, labels, collation) = (&self.strings, &self.labels, collation());
        self.labels_of_release = Grouped::new(of_release, |held| {
            let number = strings.get(held.catalog_number);
            let name = held
                .label
                .and_then(|id| labels.get(id))
                .map(|l| name_key(&collation, strings.get(l.name)));
            (number.is_empty(), number.to_string(), name.is_none(), name)
        });

        self.formats = Self::names(tables, "medium_format")?;
        self.statuses = Self::names(tables, "release_status")?;
        self.packagings = Self::names(tables, "release_packaging")?;
        rows(tables, "release_gid_redirect", |row| {
            self.release_redirects.push((row.text(0)?.into_owned(), row.number(1)?));
            Ok(())
        })?;
        rows(tables, "release_group_gid_redirect", |row| {
            self.group_redirects.push((row.text(0)?.into_owned(), row.number(1)?));
            Ok(())
        })
    }

    fn load_secondary_types(&mut self, tables: &Path) -> Result<(), BuildError> {
        rows(tables, "release_group_secondary_type", |row| {
            let secondary =
                SecondaryType { name: row.text(1)?.into_owned(), order: row.number(2)? };
            self.secondary_types.put(row.number(0)?, secondary);
            Ok(())
        })?;
        let mut of_group = Vec::new();
        rows(tables, "release_group_secondary_type_join", |row| {
            let (group, secondary) = (row.number(0)?, row.number(1)?);
            self.secondary_types.named(secondary, "secondary type")?;
            of_group.push((group, secondary));
            Ok(())
        })?;
        let types = &self.secondary_types;
        self.secondary_types_of_group =
            Grouped::new(of_group, |&id| types.get(id).map(|kind| (kind.order, id)));
        Ok(())
    }

    /// Each release's first event, which is its date and country, and each
    /// group's earliest date.
    fn load_events(&mut self, tables: &Path) -> Result<(), BuildError> {
        self.countries = Self::names(tables, "iso_3166_1")?;
        let areas = Self::names(tables, "area")?;
        let collation = collation();
        let area_key = |area: Option<u32>| {
            area.and_then(|id| areas.get(id)).map(|name| name_key(&collation, name))
        };
        let date = |row: &super::rows::Row, at: usize| -> Result<Option<Date>, BuildError> {
            row.optional(at)?
                .map(|year| (year, row.optional(at + 1), row.optional(at + 2)))
                .map(|(year, month, day)| {
                    Ok::<_, BuildError>(Date {
                        year,
                        month: month?.unwrap_or(UNKNOWN),
                        day: day?.unwrap_or(UNKNOWN),
                    })
                })
                .transpose()
        };
        // The earliest date first, then the area's name; a dated event before
        // an undated one.
        let order = |event: &Event| (event.date.is_none(), event.date, area_key(event.area));
        let put = |db: &mut Database, release: u32, event: Event| {
            if db.events.get(release).is_none_or(|held| order(&event) < order(held)) {
                db.events.put(release, event);
            }
            let group = db.releases.named(release, "release")?.group;
            if let (Some(date), Some(group)) = (event.date, db.groups.get_mut(group)) {
                group.first_date = Some(group.first_date.map_or(date, |first| first.min(date)));
            }
            Ok::<_, BuildError>(())
        };
        rows(tables, "release_country", |row| {
            let event = Event { date: date(row, 2)?, area: Some(row.number(1)?) };
            put(self, row.number(0)?, event)
        })?;
        rows(tables, "release_unknown_country", |row| {
            let event = Event { date: date(row, 1)?, area: None };
            put(self, row.number(0)?, event)
        })?;
        self.areas = areas;
        Ok(())
    }

    fn load_credits(&mut self, tables: &Path) -> Result<(), BuildError> {
        let mut names = Vec::new();
        rows(tables, "artist_credit_name", |row| {
            let name = CreditName {
                place: row.number(1)?,
                artist: row.number(2)?,
                name: self.strings.put(&row.text(3)?)?,
                join: self.strings.put(&row.text(4)?)?,
            };
            names.push((row.number(0)?, name));
            Ok(())
        })?;
        self.credits = Grouped::new(names, |name| name.place);
        rows(tables, "artist", |row| {
            let artist = Artist {
                gid: self.strings.put(&row.text(1)?)?,
                name: self.strings.put(&row.text(2)?)?,
                sort_name: self.strings.put(&row.text(3)?)?,
            };
            self.artists.put(row.number(0)?, artist);
            Ok(())
        })
    }

    fn load_media(&mut self, tables: &Path) -> Result<(), BuildError> {
        let mut media = Vec::new();
        rows(tables, "medium", |row| {
            let medium =
                Medium { id: row.number(0)?, position: row.number(2)?, format: row.optional(3)? };
            media.push((row.number(1)?, medium));
            Ok(())
        })?;
        self.media = Grouped::new(media, |medium| medium.position);

        let mut toc = ById::default();
        rows(tables, "cdtoc", |row| {
            toc.put(row.number(0)?, self.strings.put(&row.text(1)?)?);
            Ok(())
        })?;
        let mut discs = Vec::new();
        rows(tables, "medium_cdtoc", |row| {
            discs.push((row.number(0)?, *toc.named(row.number(1)?, "disc")?));
            Ok(())
        })?;
        let strings = &self.strings;
        self.discs = Grouped::new(discs, |id| strings.get(*id).to_string());

        let mut tracks = Vec::new();
        rows(tables, "track", |row| {
            let position = row.number(2)?;
            let number = row.text(3)?;
            let number = match number.parse() == Ok(position) {
                true => Text::default(),
                false => self.track_names.put(&number)?,
            };
            let track = Track {
                recording: row.number(0)?,
                credit: row.number(5)?,
                length: row.optional(6)?,
                position,
                number,
                name: self.track_names.put(&row.text(4)?)?,
                hidden: row.flag(7) || position == 0,
            };
            tracks.push((row.number(1)?, track));
            Ok(())
        })?;
        self.tracks = Grouped::new(tracks, |track| track.position);
        Ok(())
    }

    fn load_recordings(&mut self, tables: &Path) -> Result<(), BuildError> {
        let mut isrcs = Vec::new();
        rows(tables, "isrc", |row| {
            isrcs.push((row.number(0)?, self.strings.put(&row.text(1)?)?));
            Ok(())
        })?;
        let coded: HashSet<u32> = isrcs.iter().map(|(recording, _)| *recording).collect();
        let strings = &self.strings;
        self.isrcs = Grouped::new(isrcs, |code| strings.get(*code).to_string());
        rows(tables, "recording", |row| {
            let id = row.number(0)?;
            if coded.contains(&id) {
                let recording = Recording {
                    gid: self.strings.put(&row.text(1)?)?,
                    name: self.strings.put(&row.text(2)?)?,
                    credit: row.number(3)?,
                };
                self.recordings.insert(id, recording);
            }
            Ok(())
        })
    }

    fn load_relations(&mut self, tables: &Path) -> Result<(), BuildError> {
        // MusicBrainz orders an entity's relationships by their type, then the
        // order an editor gave them, then their dates and targets.
        let mut type_names = ById::default();
        rows(tables, "link_type", |row| {
            type_names.put(row.number(0)?, row.text(1)?.into_owned());
            Ok(())
        })?;
        self.link_type_names = type_names;
        let mut link_keys = Vec::new();
        rows(tables, "link", |row| {
            let (link, link_type) = (row.number(0)?, row.number(1)?);
            let name = self.link_type_names.named(link_type, "link type")?.clone();
            let mut dates = [None; 6];
            for (at, date) in dates.iter_mut().enumerate() {
                *date = row.optional(at + 2)?;
            }
            link_keys.push(((name, dates, row.flag(8)), link));
            self.link_types.put(link, link_type);
            Ok(())
        })?;
        self.link_places = places(link_keys);

        rows(tables, "work", |row| {
            let work = Work {
                gid: self.strings.put(&row.text(1)?)?,
                name: self.strings.put(&row.text(2)?)?,
                kind: row.optional(3)?,
                comment: self.strings.put(&row.text(4)?)?,
            };
            self.works.put(row.number(0)?, work);
            Ok(())
        })?;
        self.work_types = Self::names(tables, "work_type")?;

        let (strings, collation) = (&self.strings, collation());
        let key = |text: Text| name_key(&collation, strings.get(text));
        self.artist_places =
            places(self.artists.iter().map(|(id, a)| (key(a.sort_name), id)).collect());
        self.work_places = places(self.works.iter().map(|(id, w)| (key(w.name), id)).collect());
        let (link_places, artist_places, work_places) =
            (&self.link_places, &self.artist_places, &self.work_places);
        let order = |targets: &ById<u32>, relation: &Relation| {
            (
                link_places.get(relation.link).copied(),
                relation.order,
                targets.get(relation.other).copied(),
                relation.other,
            )
        };

        let strings = &mut self.strings;
        let mut relations = |table: &str, from_first: bool, forward: bool| {
            let mut relations = Vec::new();
            rows(tables, table, |row| {
                let (first, second) = (row.number(1)?, row.number(2)?);
                let (on, other) = match from_first {
                    true => (first, second),
                    false => (second, first),
                };
                // The first entity's credit is stated where an artist is it.
                let credit = match table.starts_with("l_artist_") {
                    true => strings.put(&row.text(4)?)?,
                    false => Text::default(),
                };
                let link = row.number(0)?;
                let order_by = row.number(3)?;
                relations.push((on, Relation { link, other, order: order_by, credit, forward }));
                Ok(())
            })?;
            Ok::<_, BuildError>(relations)
        };
        let by_artist = relations("l_artist_recording", false, false)?;
        let on_release = relations("l_artist_release", false, false)?;
        let on_work = relations("l_artist_work", false, false)?;
        let to_work = relations("l_recording_work", true, true)?;
        let mut between = relations("l_work_work", true, true)?;
        between.extend(relations("l_work_work", false, false)?);
        self.recording_artists = Grouped::new(by_artist, |r| order(artist_places, r));
        self.release_artists = Grouped::new(on_release, |r| order(artist_places, r));
        self.work_artists = Grouped::new(on_work, |r| order(artist_places, r));
        self.recording_works = Grouped::new(to_work, |r| order(work_places, r));
        self.work_works = Grouped::new(between, |r| order(work_places, r));

        self.load_urls(tables)?;
        self.load_attributes(tables)
    }

    fn load_urls(&mut self, tables: &Path) -> Result<(), BuildError> {
        // Keep the addresses that a release or a group links.
        let mut linked = HashSet::new();
        for table in ["l_release_url", "l_release_group_url"] {
            rows(tables, table, |row| {
                linked.insert(row.number(2)?);
                Ok(())
            })?;
        }
        let mut addresses = ById::default();
        rows(tables, "url", |row| {
            let id = row.number(0)?;
            if linked.contains(&id) {
                addresses.put(id, self.strings.put(&row.text(1)?)?);
            }
            Ok(())
        })?;
        let urls = |table: &str| {
            let mut urls = Vec::new();
            rows(tables, table, |row| {
                let address = *addresses.named(row.number(2)?, "address")?;
                urls.push((row.number(1)?, UrlRelation { link: row.number(0)?, address }));
                Ok(())
            })?;
            Ok::<_, BuildError>(urls)
        };
        let (of_releases, of_groups) = (urls("l_release_url")?, urls("l_release_group_url")?);
        self.release_urls = self.group_urls_by_type(&self.strings, of_releases)?;
        self.group_urls = self.group_urls_by_type(&self.strings, of_groups)?;
        Ok(())
    }

    fn load_attributes(&mut self, tables: &Path) -> Result<(), BuildError> {
        rows(tables, "link_attribute_type", |row| {
            let attribute =
                AttributeType { gid: row.text(1)?.into_owned(), name: row.text(2)?.into_owned() };
            self.attribute_types.put(row.number(0)?, attribute);
            Ok(())
        })?;
        let mut of_link = Vec::new();
        rows(tables, "link_attribute", |row| {
            of_link.push((row.number(0)?, row.number(1)?));
            Ok(())
        })?;
        let types = &self.attribute_types;
        self.link_attributes =
            Grouped::new(of_link, |id| types.get(*id).map(|attribute| attribute.name.clone()));
        for (table, into) in [
            ("link_attribute_credit", &mut self.attribute_credits),
            ("link_attribute_text_value", &mut self.attribute_values),
        ] {
            rows(tables, table, |row| {
                into.insert((row.number(0)?, row.number(1)?), row.text(2)?.into_owned());
                Ok(())
            })?;
        }
        Ok(())
    }
}
