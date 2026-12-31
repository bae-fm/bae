//! Builds a version of MusicBrainz from its dump.
//!
//! Documents are numbered album by album: a release group, then its releases.
//! A search's results in order of number are then in few blocks of a file.

mod answers;
mod database;
mod extract;
mod people;
mod rows;

use crate::write::{Keys, Version};
use crate::{files, BuildError};
use answers::Answers;
use bae_catalog_service::format::{self, DiscogsPage, File, Kind};
use bae_catalog_service::text;
use database::Database;
use rayon::prelude::*;
use std::collections::HashMap;
use std::path::Path;

/// How many release groups' answers are built before they are written.
const BATCH: usize = 4096;

/// One document of a release group or a release.
struct Built {
    answer: Vec<u8>,
    /// Empty for a release group, which no search finds.
    entry: Vec<u8>,
    words: Option<Words>,
}

/// The words a search finds a release by.
struct Words {
    artist: Vec<String>,
    title: Vec<String>,
    label: Vec<String>,
}

/// Build the version in `version` from the dump at `dump`, keeping what the
/// build needs meanwhile in `work`.
pub(crate) fn build(dump: &Path, work: &Path, mut version: Version) -> Result<(), BuildError> {
    let tables = work.join("tables");
    extract::extract(dump, &tables)?;
    let database = Database::load(&tables)?;
    tracing::info!("loaded");
    write(&database, &mut version)?;
    people::write(&tables, &database, &mut version)?;
    files::remove(&tables)?;
    version.finish()
}

fn gid(database: &Database, gid: rows::Text) -> Result<[u8; 16], BuildError> {
    mbid(database.strings.get(gid))
}

fn mbid(text: &str) -> Result<[u8; 16], BuildError> {
    format::mbid_bytes(text).ok_or_else(|| BuildError::Malformed(format!("{text} is no MBID")))
}

/// Give `each` the bytes of each merged id, with what `found` has of the id it
/// became, which the dump must have.
fn redirected<T>(
    redirects: &[(String, u32)],
    found: impl Fn(u32) -> Option<T>,
    mut each: impl FnMut([u8; 16], T),
) -> Result<(), BuildError> {
    for (old, id) in redirects {
        let value = found(*id).ok_or_else(|| {
            BuildError::Malformed(format!("{old} redirects to {id}, which the dump lacks"))
        })?;
        each(mbid(old)?, value);
    }
    Ok(())
}

fn words(answers: &Answers<'_>, id: u32, release: &database::Release) -> Words {
    let database = answers.0;
    Words {
        artist: text::words(&answers.credit_line(release.credit)),
        title: text::words(database.strings.get(release.name)),
        label: database
            .labels_of_release
            .get(id)
            .iter()
            .filter_map(|held| database.labels.get(held.label?))
            .flat_map(|label| text::label_terms(database.strings.get(label.name)))
            .collect(),
    }
}

/// The keys that find the release's document by what states it exactly.
fn release_keys(
    database: &Database,
    id: u32,
    release: &database::Release,
    document: u32,
    keys: &mut Keys,
) -> Result<(), BuildError> {
    let strings = &database.strings;
    let own = gid(database, release.gid)?;
    keys.number(Kind::Release, &own, document);
    let mut exact = |kind: Kind, value: String| {
        if !value.is_empty() && value != "none" {
            keys.number(kind, value.as_bytes(), document);
        }
    };
    exact(Kind::Barcode, text::barcode(strings.get(release.barcode)));
    for held in database.labels_of_release.get(id) {
        exact(Kind::CatalogNumber, text::catalog_number(strings.get(held.catalog_number)));
    }
    for medium in database.media.get(id) {
        for &disc in database.discs.get(medium.id) {
            keys.number(Kind::Disc, strings.get(disc).as_bytes(), document);
        }
    }
    links(database, database.release_urls.get(id), |page| matches!(page, DiscogsPage::Release(_)))
        .for_each(|(kind, value)| keys.part(kind, value.as_bytes(), &own));
    Ok(())
}

/// The keys of the Discogs pages of `wanted` kind that are linked as the
/// entity's own page.
fn links<'a>(
    database: &'a Database,
    urls: &'a [database::UrlRelation],
    wanted: fn(&DiscogsPage) -> bool,
) -> impl Iterator<Item = (Kind, String)> + 'a {
    urls.iter()
        .filter(|url| {
            let name = database
                .link_types
                .get(url.link)
                .and_then(|&kind| database.link_type_names.get(kind));
            name.is_some_and(|name| name == "discogs")
        })
        .filter_map(move |url| DiscogsPage::parse(database.strings.get(url.address)))
        .filter(wanted)
        .map(DiscogsPage::key)
}

/// Write the files about releases into `version`.
fn write(database: &Database, version: &mut Version) -> Result<(), BuildError> {
    let answers = Answers(database);
    let mut documents = version.documents(File::Documents);
    let mut entries = version.documents(File::Entries);
    let mut keys = Keys::default();
    let mut release_documents: HashMap<u32, u32> = HashMap::new();
    let mut group_documents: HashMap<u32, u32> = HashMap::new();
    // Each recording with an ISRC, and each release it is on.
    let mut on: Vec<(u32, u32)> = Vec::new();
    let mut next = 0u32;

    let groups: Vec<u32> = database.groups.iter().map(|(id, _)| id).collect();
    for batch in groups.chunks(BATCH) {
        let built = batch
            .par_iter()
            .map(|&id| {
                let group = database.groups.named(id, "release group")?;
                let mut built = vec![Built {
                    answer: answers.group(id, group)?,
                    entry: Vec::new(),
                    words: None,
                }];
                for &id in database.releases_of_group.get(id) {
                    let release = database.releases.named(id, "release")?;
                    built.push(Built {
                        answer: answers.release(id, release)?,
                        entry: answers.entry(id, release)?,
                        words: Some(words(&answers, id, release)),
                    });
                }
                Ok(built)
            })
            .collect::<Result<Vec<_>, BuildError>>()?;

        for (&group_id, built) in batch.iter().zip(built) {
            let group = database.groups.named(group_id, "release group")?;
            let own = gid(database, group.gid)?;
            keys.number(Kind::Group, &own, next);
            links(database, database.group_urls.get(group_id), |page| {
                matches!(page, DiscogsPage::Master(_))
            })
            .for_each(|(kind, value)| keys.part(kind, value.as_bytes(), &own));
            group_documents.insert(group_id, next);

            let releases = database.releases_of_group.get(group_id);
            for (position, built) in built.into_iter().enumerate() {
                documents.add(built.answer)?;
                entries.add(built.entry)?;
                if let Some(words) = built.words {
                    // The group's own document is first, before its releases'.
                    let id = releases[position - 1];
                    let release = database.releases.named(id, "release")?;
                    release_keys(database, id, release, next, &mut keys)?;
                    keys.words(Kind::Artist, next, words.artist);
                    keys.words(Kind::Title, next, words.title);
                    keys.words(Kind::Label, next, words.label);
                    release_documents.insert(id, next);
                    for medium in database.media.get(id) {
                        let tracks = database.tracks.get(medium.id);
                        on.extend(
                            tracks
                                .iter()
                                .filter(|track| database.recordings.contains_key(&track.recording))
                                .map(|track| (track.recording, next)),
                        );
                    }
                }
                next += 1;
            }
        }
    }
    version.finish_documents(documents)?;
    version.finish_documents(entries)?;

    // A redirect's old id finds what the new one does.
    for (kind, redirects, numbers) in [
        (Kind::Release, &database.release_redirects, &release_documents),
        (Kind::Group, &database.group_redirects, &group_documents),
    ] {
        redirected(
            redirects,
            |id| numbers.get(&id).copied(),
            |old, number| keys.number(kind, &old, number),
        )?;
    }
    drop((release_documents, group_documents));

    write_recordings(database, &answers, on, version, &mut keys)?;
    tracing::info!("documents written");
    version.finish_keys(keys, File::Keys, File::Lists)
}

/// The recordings file, numbered by each recording's first release, so that the
/// recordings of one album are in one block.
fn write_recordings(
    database: &Database,
    answers: &Answers<'_>,
    mut on: Vec<(u32, u32)>,
    version: &mut Version,
    keys: &mut Keys,
) -> Result<(), BuildError> {
    on.par_sort_unstable();
    on.dedup();
    let releases: HashMap<u32, Vec<u32>> = on
        .chunk_by(|a, b| a.0 == b.0)
        .map(|of| (of[0].0, of.iter().map(|(_, release)| *release).collect()))
        .collect();
    drop(on);
    let none = Vec::new();
    let mut recordings: Vec<(u32, u32)> = database
        .recordings
        .keys()
        .map(|&id| {
            let first = releases.get(&id).and_then(|releases| releases.first());
            (first.copied().unwrap_or(u32::MAX), id)
        })
        .collect();
    recordings.par_sort_unstable();

    let mut file = version.documents(File::Recordings);
    for (number, &(_, id)) in (0u32..).zip(&recordings) {
        let recording = &database.recordings[&id];
        let answer = answers.recording(id, recording)?;
        // A recording that is on no release is one MusicBrainz still lists.
        let releases = releases.get(&id).unwrap_or(&none);
        file.add(format::pack_recording(releases, &answer))?;
        for &code in database.isrcs.get(id) {
            keys.number(Kind::Isrc, database.strings.get(code).as_bytes(), number);
        }
    }
    version.finish_documents(file)
}
