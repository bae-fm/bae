//! The files about people: each artist's own answer and search result, the
//! works and the recordings that are looked up by their ids, and the pages of
//! each list.
//!
//! Artists are numbered from the one that the most releases name, so that a
//! search, which answers the lowest numbers, answers them first, and each
//! artist's lists follow one another in the pages file.

mod answers;
mod areas;
mod tables;

use super::answers::Answers;
use super::database::{collation, name_key, places, Database};
use super::rows::{ById, Grouped};
use super::{gid, mbid, redirected};
use crate::write::{Documents, Keys, Version};
use crate::BuildError;
use answers::PeopleAnswers;
use bae_catalog_service::format::{File, Kind, MusicBrainzPerson, PagedList};
use bae_catalog_service::text;
use rayon::prelude::*;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::path::Path;
use tables::People;

/// How many documents are built before they are written.
const BATCH: usize = 4096;

/// The type of alias that lists misspellings of a name, which are searched but
/// are no names of the artist's.
const SEARCH_HINT: &str = "Search hint";

/// Build the files about people into `version`, from `database` and the
/// tables in `tables`.
pub(super) fn write(
    tables: &Path,
    database: &Database,
    version: &mut Version,
) -> Result<(), BuildError> {
    let people = People::load(tables, database)?;
    tracing::info!("people loaded");
    let releases = Answers(database);
    let answers = PeopleAnswers { releases: &releases, people: &people };
    let mut keys = Keys::default();

    works(database, &releases, &people, version, &mut keys)?;
    let ranks = ranks(database)?;
    performances(database, &answers, &ranks, version, &mut keys)?;
    let mut pages = version.documents(File::Pages);
    group_releases(database, &answers, &mut pages, &mut keys)?;
    artists(tables, database, &answers, &ranks, pages, version, &mut keys)?;
    tracing::info!("people written");
    version.finish_keys(keys, File::PeopleKeys, File::PeopleLists)
}

/// Each work's answer, which a look-up of the work gives.
fn works(
    database: &Database,
    answers: &Answers<'_>,
    people: &People,
    version: &mut Version,
    keys: &mut Keys,
) -> Result<(), BuildError> {
    let ids: Vec<u32> = database.works.iter().map(|(id, _)| id).collect();
    let mut documents = version.documents(File::Works);
    let mut numbers: ById<u32> = ById::default();
    for batch in ids.chunks(BATCH) {
        let built =
            batch.par_iter().map(|&id| answers.whole_work(id)).collect::<Result<Vec<_>, _>>()?;
        for (&id, answer) in batch.iter().zip(built) {
            let number = documents.next_number();
            let work = database.works.named(id, "work")?;
            keys.number(Kind::Work, &gid(database, work.gid)?, number);
            numbers.put(id, number);
            documents.add(answer)?;
        }
    }
    redirected(
        &people.work_redirects,
        |id| numbers.get(id).copied(),
        |old, number| keys.number(Kind::Work, &old, number),
    )?;
    version.finish_documents(documents)
}

/// Each artist's number: the artists from the one that the most releases
/// name, on the release or on a track.
fn ranks(database: &Database) -> Result<ById<u32>, BuildError> {
    let releases: Vec<u32> = database.releases.iter().map(|(id, _)| id).collect();
    let mut counts: ById<u32> = ById::default();
    for batch in releases.chunks(BATCH * 16) {
        let named = batch
            .par_iter()
            .map(|&id| {
                let release = database.releases.named(id, "release")?;
                let tracks =
                    database.media.get(id).iter().flat_map(|medium| database.tracks.get(medium.id));
                let credits = std::iter::once(release.credit).chain(tracks.map(|t| t.credit));
                let mut artists: Vec<u32> = credits
                    .flat_map(|credit| database.credits.get(credit))
                    .map(|name| name.artist)
                    .collect();
                artists.sort_unstable();
                artists.dedup();
                Ok(artists)
            })
            .collect::<Result<Vec<_>, BuildError>>()?;
        for artist in named.into_iter().flatten() {
            match counts.get_mut(artist) {
                Some(count) => *count += 1,
                None => counts.put(artist, 1),
            }
        }
    }
    let mut ordered: Vec<(Reverse<u32>, &str, u32)> = database
        .artists
        .iter()
        .map(|(id, artist)| {
            let count = counts.get(id).copied().unwrap_or(0);
            (Reverse(count), database.strings.get(artist.gid), id)
        })
        .collect();
    ordered.par_sort_unstable();
    let mut ranks = ById::default();
    for (rank, (_, _, id)) in (0u32..).zip(ordered) {
        ranks.put(id, rank);
    }
    Ok(ranks)
}

/// Each recording that an artist has a relationship to, with its releases.
/// They are numbered by their artists, so that the recordings a list of one
/// artist names are in few blocks.
fn performances(
    database: &Database,
    answers: &PeopleAnswers<'_>,
    ranks: &ById<u32>,
    version: &mut Version,
    keys: &mut Keys,
) -> Result<(), BuildError> {
    let people = answers.people;
    let mut on: Vec<(u32, u32)> = Vec::new();
    for (id, _) in database.releases.iter() {
        for medium in database.media.get(id) {
            let tracks = database.tracks.get(medium.id).iter();
            let performed = tracks.filter(|t| people.recordings.contains_key(&t.recording));
            on.extend(performed.map(|track| (track.recording, id)));
        }
    }
    on.par_sort_unstable();
    on.dedup();
    let releases = Grouped::new(on, |&id| {
        let date = database.events.get(id).and_then(|event| event.date);
        let gid = database.releases.get(id).map(|release| database.strings.get(release.gid));
        (date.is_none(), date, gid)
    });

    let mut recordings: Vec<(u32, u32)> = people
        .recordings
        .keys()
        .map(|&id| {
            let artists = database.recording_artists.get(id);
            let first = artists.iter().filter_map(|held| ranks.get(held.other)).min();
            (first.copied().unwrap_or(u32::MAX), id)
        })
        .collect();
    recordings.par_sort_unstable();

    let mut documents = version.documents(File::Performances);
    let mut numbers: HashMap<u32, u32> = HashMap::with_capacity(recordings.len());
    for batch in recordings.chunks(BATCH) {
        let built = batch
            .par_iter()
            .map(|&(_, id)| answers.recording(id, releases.get(id)))
            .collect::<Result<Vec<_>, _>>()?;
        for (&(_, id), answer) in batch.iter().zip(built) {
            let number = documents.next_number();
            let recording = people.recordings[&id];
            let own = super::mbid(people.strings.get(recording.gid))?;
            keys.number(Kind::Performance, &own, number);
            numbers.insert(id, number);
            documents.add(answer)?;
        }
    }
    // A recording that was merged into one no artist has a relationship to is
    // one that no list names.
    for (old, id) in &people.recording_redirects {
        if let Some(&number) = numbers.get(id) {
            keys.number(Kind::Performance, &mbid(old)?, number);
        }
    }
    version.finish_documents(documents)
}

/// The pages of each release group's releases, in MusicBrainz's order: by
/// date, then the country's name and the barcode.
fn group_releases(
    database: &Database,
    answers: &PeopleAnswers<'_>,
    pages: &mut Documents,
    keys: &mut Keys,
) -> Result<(), BuildError> {
    let collation = collation();
    let order = |id: u32| {
        let event = database.events.get(id);
        let date = event.and_then(|event| event.date);
        let country = event
            .and_then(|event| event.area)
            .and_then(|area| database.areas.get(area))
            .map(|name| name_key(&collation, name));
        let release = database.releases.get(id);
        let barcode = release.map(|release| database.strings.get(release.barcode));
        let gid = release.map(|release| database.strings.get(release.gid));
        (date.is_none(), date, country.is_none(), country, barcode, gid)
    };
    let ids: Vec<u32> = database.groups.iter().map(|(id, _)| id).collect();
    let mut lists: ById<PagedList> = ById::default();
    for batch in ids.chunks(BATCH) {
        let built = batch
            .par_iter()
            .map(|&id| {
                let mut releases = database.releases_of_group.get(id).to_vec();
                releases.sort_by_cached_key(|&release| order(release));
                releases.into_iter().map(|release| answers.group_release(release)).collect()
            })
            .collect::<Result<Vec<Vec<_>>, BuildError>>()?;
        for (&id, entries) in batch.iter().zip(built) {
            let list = pages.add_list(&entries)?;
            let group = database.groups.named(id, "release group")?;
            keys.part(Kind::GroupReleases, &gid(database, group.gid)?, &paged(list));
            lists.put(id, list);
        }
    }
    redirected(
        &database.group_redirects,
        |id| lists.get(id).copied(),
        |old, list| keys.part(Kind::GroupReleases, &old, &paged(list)),
    )
}

fn paged(list: PagedList) -> Vec<u8> {
    let mut value = Vec::new();
    list.put(&mut value);
    value
}

/// The release groups that each artist's list of them has: those that credit
/// the artist, as MusicBrainz's `website-default` lists them and in its order.
fn groups_of_artists(tables: &Path, database: &Database) -> Result<Grouped<u32>, BuildError> {
    let mut primary: ById<u32> = ById::default();
    super::rows::rows(tables, "release_group_primary_type", |row| {
        primary.put(row.number(0)?, row.number(1)?);
        Ok(())
    })?;
    // A group is unofficial when it has releases, each of a status other than
    // official and withdrawn, which was official once.
    let unofficial = |group: u32| {
        let releases = database.releases_of_group.get(group);
        !releases.is_empty()
            && releases.iter().all(|&id| {
                database
                    .releases
                    .get(id)
                    .and_then(|release| release.status)
                    .and_then(|status| database.statuses.get(status))
                    .is_some_and(|status| status != "Official" && status != "Withdrawn")
            })
    };
    let collation = collation();
    let keyed = database
        .groups
        .iter()
        .map(|(id, group)| {
            let secondary = database.secondary_types_of_group.get(id);
            let orders: Vec<u32> = secondary
                .iter()
                .filter_map(|&kind| database.secondary_types.get(kind))
                .map(|kind| kind.order)
                .collect();
            let mut kinds = secondary.to_vec();
            kinds.sort_unstable();
            let order = group.kind.and_then(|kind| primary.get(kind)).copied();
            let name = name_key(&collation, database.strings.get(group.name));
            let date = (group.first_date.is_none(), group.first_date);
            ((order, group.kind, orders, kinds, date, name, id), id)
        })
        .collect();
    let group_places = places(keyed);
    let mut credited: Vec<(u32, u32)> = Vec::new();
    for (id, group) in database.groups.iter() {
        if unofficial(id) {
            continue;
        }
        let names = database.credits.get(group.credit);
        credited.extend(names.iter().map(|name| (name.artist, id)));
    }
    credited.par_sort_unstable();
    credited.dedup();
    Ok(Grouped::new(credited, |&group| group_places.get(group).copied()))
}

/// One artist's documents, built.
struct Artist {
    answer: Vec<u8>,
    found: Vec<u8>,
    relationships: Vec<Vec<u8>>,
    release_groups: Vec<Vec<u8>>,
    works: Vec<Vec<u8>>,
    /// The artist's names as it is looked up by one, and the words of each
    /// name it is found by.
    names: Vec<String>,
    words: Vec<String>,
}

fn artist(
    database: &Database,
    answers: &PeopleAnswers<'_>,
    groups: &Grouped<u32>,
    id: u32,
) -> Result<Artist, BuildError> {
    let people = answers.people;
    let held = database.artists.named(id, "artist")?;
    let own = [held.name, held.sort_name].map(|name| database.strings.get(name));
    let mut names: Vec<String> = own.iter().map(|name| text::name(name)).collect();
    let mut words: Vec<String> = own.iter().flat_map(|name| text::words(name)).collect();
    for alias in people.aliases.get(id) {
        let name = people.strings.get(alias.name);
        let hint = alias
            .kind
            .and_then(|kind| people.alias_types.get(kind))
            .is_some_and(|kind| kind == SEARCH_HINT);
        if !hint {
            names.push(text::name(name));
        }
        words.extend(text::words(name));
    }
    names.sort_unstable();
    names.dedup();
    names.retain(|name| !name.is_empty());
    Ok(Artist {
        answer: answers.artist(id)?,
        found: answers.found(id)?,
        relationships: people
            .relationships
            .get(id)
            .iter()
            .map(|held| answers.relationship(held))
            .collect::<Result<_, _>>()?,
        release_groups: groups
            .get(id)
            .iter()
            .map(|&group| answers.listed_group(group))
            .collect::<Result<_, _>>()?,
        works: people
            .works
            .get(id)
            .iter()
            .map(|&work| answers.releases.whole_work(work))
            .collect::<Result<_, _>>()?,
        names,
        words,
    })
}

/// Each artist's answer, search result, lists and keys.
fn artists(
    tables: &Path,
    database: &Database,
    answers: &PeopleAnswers<'_>,
    ranks: &ById<u32>,
    mut pages: Documents,
    version: &mut Version,
    keys: &mut Keys,
) -> Result<(), BuildError> {
    let groups = groups_of_artists(tables, database)?;
    let mut ordered: Vec<(u32, u32)> = ranks.iter().map(|(id, &rank)| (rank, id)).collect();
    ordered.par_sort_unstable();
    let mut documents = version.documents(File::Artists);
    let mut matches = version.documents(File::Matches);
    let mut persons: ById<MusicBrainzPerson> = ById::default();
    for batch in ordered.chunks(BATCH) {
        let built = batch
            .par_iter()
            .map(|&(_, id)| artist(database, answers, &groups, id))
            .collect::<Result<Vec<_>, _>>()?;
        for (&(number, id), built) in batch.iter().zip(built) {
            let person = MusicBrainzPerson {
                number,
                relationships: pages.add_list(&built.relationships)?,
                release_groups: pages.add_list(&built.release_groups)?,
                works: pages.add_list(&built.works)?,
            };
            documents.add(built.answer)?;
            matches.add(built.found)?;
            let held = database.artists.named(id, "artist")?;
            keys.part(Kind::Person, &gid(database, held.gid)?, &person.encode());
            persons.put(id, person);
            for name in &built.names {
                keys.number(Kind::Name, name.as_bytes(), number);
            }
            keys.words(Kind::NameWord, number, built.words);
        }
    }
    redirected(
        &answers.people.artist_redirects,
        |id| persons.get(id).map(|person| person.encode()),
        |old, person| keys.part(Kind::Person, &old, &person),
    )?;
    version.finish_documents(pages)?;
    version.finish_documents(documents)?;
    version.finish_documents(matches)
}
