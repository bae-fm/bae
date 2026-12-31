//! The files about people: each artist's own answer and search result, and
//! the pages of the list of what each artist has a part in.
//!
//! The dump of releases says who has a part in what, which is set aside by
//! artist while the releases are read. Artists are numbered from the one that
//! the most releases name as their own artist or a track's, so that a search,
//! which answers the lowest numbers, answers them first. The dump of artists
//! lacks some artists that releases name, as Various, and each of those
//! answers with the name a release gives it.

use super::answers::{credit_line, number, stated};
use super::spool::{self, damaged, put_bytes, put_strings, string, strings, Records};
use super::xml::{self, Element};
use crate::write::{Keys, Version};
use crate::{decompress, files, BuildError};
use bae_catalog_service::format::{put_number, DiscogsPerson, File, Kind, PagedList};
use bae_catalog_service::text;
use bae_types::credit_role::discogs::split_roles;
use bae_types::discogs_name::without_suffix;
use flate2::read::MultiGzDecoder;
use rayon::prelude::*;
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::BufReader;
use std::path::Path;

/// The parts the records of artists' parts are set aside in.
const PARTS: u32 = 128;

/// How many artists' records are in one part of the spool of artists.
const NUMBERS: u32 = 100_000;

/// The description of a format that says the release is unofficial.
const UNOFFICIAL: &str = "Unofficial Release";

/// What a list shows of a master or a release.
pub(super) struct Listing {
    pub(super) title: String,
    /// 0 where it states none.
    pub(super) year: u32,
    /// The line that names its artists.
    pub(super) line: String,
}

/// What a list needs of a master.
pub(super) struct Master {
    pub(super) listing: Listing,
    /// The release that Discogs names as its main one.
    main_release: u32,
}

pub(super) fn master(element: &Element) -> Result<(u32, Master), BuildError> {
    let id = number(element.attribute("id"), "a master's id")?;
    let listing = Listing {
        title: element.text_of("title").to_string(),
        year: stated(element.text_of("year"), "a master's year")?.unwrap_or(0),
        line: credit_line(element.list("artists"))?,
    };
    let main_release = stated(element.text_of("main_release"), "a main release")?.unwrap_or(0);
    Ok((id, Master { listing, main_release }))
}

/// One artist's part in one release.
#[derive(Default, Clone)]
struct Part {
    /// Whether the artist is one of the release's own artists.
    own: bool,
    /// Whether the artist is one of a track's artists.
    track: bool,
    /// The words of the artist's credits, each once.
    roles: Vec<String>,
    /// The name the release gives an artist that the dump of artists lacks.
    unlisted: Option<String>,
}

/// Who has a part in one release.
pub(super) struct Credited {
    release: u32,
    listing: Listing,
    unofficial: bool,
    parts: BTreeMap<u32, Part>,
}

/// The artists an element's list names that have an artist page, with their
/// ids.
fn named(artists: &[Element]) -> impl Iterator<Item = Result<(u32, &Element), BuildError>> {
    artists.iter().filter_map(|artist| {
        stated(artist.text_of("id"), "an artist's id")
            .map(|id| id.map(|id| (id, artist)))
            .transpose()
    })
}

/// The id of an artist of the dump of artists.
pub(super) fn listed_id(element: &Element) -> Result<u32, BuildError> {
    number(element.text_of("id"), "an artist's id")
}

/// The parts of one release as they are read.
struct Parts<'a> {
    /// The artists the dump of artists has.
    listed: &'a HashSet<u32>,
    parts: BTreeMap<u32, Part>,
}

impl Parts<'_> {
    /// The part of the artist `id`, whom `artist` names.
    fn of(&mut self, id: u32, artist: &Element) -> &mut Part {
        let part = self.parts.entry(id).or_default();
        if part.unlisted.is_none() && !self.listed.contains(&id) {
            part.unlisted = Some(artist.text_of("name").to_string());
        }
        part
    }
}

/// Add the words of each credit of `credits` to its artist's part.
fn credit(parts: &mut Parts<'_>, credits: &[Element]) -> Result<(), BuildError> {
    for named in named(credits) {
        let (id, artist) = named?;
        let roles = &mut parts.of(id, artist).roles;
        for role in split_roles(artist.text_of("role")) {
            if !roles.contains(&role) {
                roles.push(role);
            }
        }
    }
    Ok(())
}

fn tracks(parts: &mut Parts<'_>, tracks_of: &[Element]) -> Result<(), BuildError> {
    for track in tracks_of {
        for named in named(track.list("artists")) {
            let (id, artist) = named?;
            parts.of(id, artist).track = true;
        }
        credit(parts, track.list("extraartists"))?;
        tracks(parts, track.list("sub_tracks"))?;
    }
    Ok(())
}

pub(super) fn credited(element: &Element, listed: &HashSet<u32>) -> Result<Credited, BuildError> {
    let release = number(element.attribute("id"), "a release's id")?;
    let mut parts = Parts { listed, parts: BTreeMap::new() };
    for named in named(element.list("artists")) {
        let (id, artist) = named?;
        parts.of(id, artist).own = true;
    }
    credit(&mut parts, element.list("extraartists"))?;
    tracks(&mut parts, element.list("tracklist"))?;
    let unofficial = element.list("formats").iter().any(|format| {
        format.list("descriptions").iter().any(|description| description.text() == UNOFFICIAL)
    });
    let listing = Listing {
        title: element.text_of("title").to_string(),
        year: super::answers::year(element)?,
        line: credit_line(element.list("artists"))?,
    };
    Ok(Credited { release, listing, unofficial, parts: parts.parts })
}

/// Each artist's parts as they are set aside.
pub(super) struct Gathered {
    records: Records,
    named: Named,
    record: Vec<u8>,
}

/// What the releases say of the artists they name.
#[derive(Default)]
pub(super) struct Named {
    /// How many releases name each artist as their own artist or a track's.
    releases: HashMap<u32, u32>,
    /// The artists the dump of artists lacks, each with its name.
    unlisted: BTreeMap<u32, String>,
}

impl Gathered {
    pub(super) fn create(directory: &Path) -> Result<Self, BuildError> {
        Ok(Self {
            records: Records::create(directory)?,
            named: Named::default(),
            record: Vec::new(),
        })
    }

    /// Set aside each artist's part in `release`, of `master`, or of no master
    /// that has a page.
    pub(super) fn add(&mut self, release: &Credited, master: u32) -> Result<(), BuildError> {
        for (&artist, part) in &release.parts {
            if part.own || part.track {
                *self.named.releases.entry(artist).or_default() += 1;
            }
            if let Some(name) = &part.unlisted {
                self.named.unlisted.entry(artist).or_insert_with(|| name.clone());
            }
            let record = &mut self.record;
            record.clear();
            for number in [artist, master, release.release, release.listing.year] {
                put_number(record, u64::from(number));
            }
            let flags =
                u8::from(part.own) | u8::from(part.track) << 1 | u8::from(release.unofficial) << 2;
            record.push(flags);
            put_strings(record, &part.roles);
            // A master states its own title and artists.
            if master == 0 {
                put_bytes(record, release.listing.title.as_bytes());
                put_bytes(record, release.listing.line.as_bytes());
            }
            self.records.add(artist % PARTS, record)?;
        }
        Ok(())
    }

    pub(super) fn finish(self) -> Result<Named, BuildError> {
        self.records.finish()?;
        Ok(self.named)
    }
}

/// What a release's part is listed under.
enum Of {
    Master(u32),
    /// The release itself, which has no master, with its title and artists'
    /// line.
    Alone {
        title: String,
        line: String,
    },
}

/// One artist's part in one release, as it was set aside.
struct Held {
    of: Of,
    release: u32,
    year: u32,
    own: bool,
    track: bool,
    unofficial: bool,
    roles: Vec<String>,
}

/// An entry of an artist's list, as Discogs writes it.
#[derive(Serialize)]
struct Entry<'a> {
    id: u32,
    r#type: &'static str,
    title: &'a str,
    year: u32,
    role: String,
    artist: &'a str,
}

/// The part Discogs would give the artist in a release: the first that applies
/// of the release's own artist, the words of its credits, and a track's
/// artist.
fn role(held: &Held) -> String {
    match (held.own, held.roles.is_empty(), held.track) {
        (true, _, _) if held.unofficial => "UnofficialRelease".to_string(),
        (true, _, _) => "Main".to_string(),
        (false, false, _) => held.roles.join(", "),
        (false, true, true) => "TrackAppearance".to_string(),
        (false, true, false) => String::new(),
    }
}

fn no_release() -> BuildError {
    BuildError::Malformed("an entry of no release".to_string())
}

/// The entry of an artist's list for the releases `held` of one master, or for
/// one release of no master, with its year, title and id.
fn entry(
    held: &[Held],
    masters: &HashMap<u32, Master>,
) -> Result<(u32, String, u32, Vec<u8>), BuildError> {
    let first = held.first().ok_or_else(no_release)?;
    let (entry, year, title, id) = match &first.of {
        Of::Alone { title, line } => {
            let held = first;
            let entry = Entry {
                id: held.release,
                r#type: "release",
                title,
                year: held.year,
                role: role(held),
                artist: line,
            };
            (serde_json::to_vec(&entry), held.year, title.clone(), held.release)
        }
        &Of::Master(master) => {
            let listed = masters
                .get(&master)
                .ok_or_else(|| BuildError::Malformed(format!("master {master} wasn't kept")))?;
            // The main release where the artist has a part in it, else the
            // earliest release where they do.
            let chosen = held
                .iter()
                .min_by_key(|held| {
                    let main = held.release == listed.main_release;
                    (!main, held.year == 0, held.year, held.release)
                })
                .ok_or_else(no_release)?;
            let listing = &listed.listing;
            let entry = Entry {
                id: master,
                r#type: "master",
                title: &listing.title,
                year: listing.year,
                role: role(chosen),
                artist: &listing.line,
            };
            (serde_json::to_vec(&entry), listing.year, listing.title.clone(), master)
        }
    };
    Ok((year, title, id, entry.map_err(BuildError::Json)?))
}

/// An artist's list: an entry for each master, and for each release with none,
/// in the order of their years, one that states none first, as year 0.
fn entries(held: Vec<Held>, masters: &HashMap<u32, Master>) -> Result<Vec<Vec<u8>>, BuildError> {
    // By the master, or by the release where it has none.
    let mut of_entry: BTreeMap<(u32, u32), Vec<Held>> = BTreeMap::new();
    for held in held {
        let under = match held.of {
            Of::Master(master) => (master, 0),
            Of::Alone { .. } => (0, held.release),
        };
        of_entry.entry(under).or_default().push(held);
    }
    let mut entries =
        of_entry.into_values().map(|held| entry(&held, masters)).collect::<Result<Vec<_>, _>>()?;
    entries.sort_unstable();
    Ok(entries.into_iter().map(|(_, _, _, entry)| entry).collect())
}

/// Write the pages of each artist's list from the parts set aside in
/// `directory`, and give where each is.
pub(super) fn lists(
    directory: &Path,
    masters: &HashMap<u32, Master>,
    version: &mut Version,
) -> Result<HashMap<u32, PagedList>, BuildError> {
    let mut pages = version.documents(File::Pages);
    let mut lists = HashMap::new();
    for part in 0..PARTS {
        let mut of_artist: BTreeMap<u32, Vec<Held>> = BTreeMap::new();
        spool::read(directory, part, |mut record| {
            let artist = record.small().map_err(damaged)?;
            let master = record.small().map_err(damaged)?;
            let release = record.small().map_err(damaged)?;
            let year = record.small().map_err(damaged)?;
            let flags = record.byte().map_err(damaged)?;
            let roles = strings(&mut record)?;
            let of = match master {
                0 => Of::Alone { title: string(&mut record)?, line: string(&mut record)? },
                master => Of::Master(master),
            };
            of_artist.entry(artist).or_default().push(Held {
                of,
                release,
                year,
                own: flags & 1 != 0,
                track: flags & 2 != 0,
                unofficial: flags & 4 != 0,
                roles,
            });
            Ok(())
        })?;
        let built = of_artist
            .into_par_iter()
            .map(|(artist, held)| Ok((artist, entries(held, masters)?)))
            .collect::<Result<Vec<_>, BuildError>>()?;
        for (artist, entries) in built {
            lists.insert(artist, pages.add_list(&entries)?);
        }
    }
    version.finish_documents(pages)?;
    Ok(lists)
}

#[derive(Serialize)]
struct Member<'a> {
    id: u32,
    name: &'a str,
}

/// An artist's own answer, which has no picture.
#[derive(Serialize)]
struct ArtistAnswer<'a> {
    id: u32,
    name: &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    profile: &'a str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    urls: Vec<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    namevariations: Vec<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    members: Vec<Member<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    groups: Vec<Member<'a>>,
}

/// What a search result shows of an artist, with no thumbnail.
#[derive(Serialize)]
struct Found<'a> {
    id: u32,
    r#type: &'static str,
    title: &'a str,
}

fn members(elements: &[Element]) -> Result<Vec<Member<'_>>, BuildError> {
    // Older dumps also list each member's id by itself.
    elements
        .iter()
        .filter(|member| !member.attribute("id").is_empty())
        .map(|member| {
            let id = number(member.attribute("id"), "a member's id")?;
            Ok(Member { id, name: member.text() })
        })
        .collect()
}

/// An artist of the dump, built.
struct Artist {
    id: u32,
    answer: Vec<u8>,
    found: Vec<u8>,
    /// The name and each variation of it, without the number Discogs adds.
    names: Vec<String>,
}

fn artist(element: &Element) -> Result<Artist, BuildError> {
    built(ArtistAnswer {
        id: listed_id(element)?,
        name: element.text_of("name"),
        profile: element.text_of("profile"),
        urls: element
            .list("urls")
            .iter()
            .map(Element::text)
            .filter(|url| !url.is_empty())
            .collect(),
        namevariations: element.list("namevariations").iter().map(Element::text).collect(),
        members: members(element.list("members"))?,
        groups: members(element.list("groups"))?,
    })
}

fn built(artist: ArtistAnswer<'_>) -> Result<Artist, BuildError> {
    let ArtistAnswer { id, name, .. } = artist;
    let mut names: Vec<String> = std::iter::once(name)
        .chain(artist.namevariations.iter().copied())
        .map(without_suffix)
        .collect();
    names.dedup();
    let answer = serde_json::to_vec(&artist).map_err(BuildError::Json)?;
    let found = serde_json::to_vec(&Found { id, r#type: "artist", title: name })
        .map_err(BuildError::Json)?;
    Ok(Artist { id, answer, found, names })
}

/// Sets each artist aside under its number.
struct Numbered {
    records: Records,
    ranks: HashMap<u32, u32>,
    /// The number of the next artist that no release names.
    next: u32,
    record: Vec<u8>,
}

impl Numbered {
    fn add(&mut self, artist: Artist) -> Result<(), BuildError> {
        let number = match self.ranks.get(&artist.id) {
            Some(&rank) => rank,
            None => {
                self.next += 1;
                self.next - 1
            }
        };
        let record = &mut self.record;
        record.clear();
        put_number(record, u64::from(number));
        put_number(record, u64::from(artist.id));
        put_bytes(record, &artist.answer);
        put_bytes(record, &artist.found);
        put_strings(record, &artist.names);
        self.records.add(number / NUMBERS, record)
    }
}

/// The number of each artist that a release names: from the one the most do.
fn ranks(releases: HashMap<u32, u32>) -> HashMap<u32, u32> {
    let mut ordered: Vec<(Reverse<u32>, u32)> =
        releases.into_iter().map(|(id, count)| (Reverse(count), id)).collect();
    ordered.par_sort_unstable();
    (0u32..).zip(ordered).map(|(rank, (_, id))| (id, rank)).collect()
}

/// Write the artists of the dump at `dump`, and those that `named` has and
/// the dump lacks, with their keys and the lists of `lists`.
pub(super) fn artists(
    dump: &Path,
    work: &Path,
    named: Named,
    mut lists: HashMap<u32, PagedList>,
    version: &mut Version,
) -> Result<(), BuildError> {
    let ranks = ranks(named.releases);
    let parts = work.join("artists");
    // The artists that no release names are numbered after those that one
    // does: the dump's in its order, then those it lacks.
    let next = ranks.len() as u32;
    let mut numbered =
        Numbered { records: Records::create(&parts)?, ranks, next, record: Vec::new() };
    let decoder = MultiGzDecoder::new(BufReader::new(files::open(dump)?));
    decompress::ahead(decoder, |xml| {
        xml::elements(xml, "artist", |batch| {
            let built = batch
                .par_iter()
                .map(|element| artist(&Element::parse(element)?))
                .collect::<Result<Vec<_>, _>>()?;
            built.into_iter().try_for_each(|artist| numbered.add(artist))
        })
    })?;
    for (id, name) in &named.unlisted {
        numbered.add(built(ArtistAnswer {
            id: *id,
            name,
            profile: "",
            urls: Vec::new(),
            namevariations: Vec::new(),
            members: Vec::new(),
            groups: Vec::new(),
        })?)?;
    }
    let count = numbered.records.finish()?;

    let mut answers = version.documents(File::Artists);
    let mut matches = version.documents(File::Matches);
    let mut keys = Keys::default();
    for part in 0..count {
        let mut held = Vec::new();
        spool::read(&parts, part, |mut record| {
            let number = record.small().map_err(damaged)?;
            let id = record.small().map_err(damaged)?;
            let answer = record.length_and_bytes().map_err(damaged)?.to_vec();
            let found = record.length_and_bytes().map_err(damaged)?.to_vec();
            held.push((number, Artist { id, answer, found, names: strings(&mut record)? }));
            Ok(())
        })?;
        held.sort_unstable_by_key(|(number, _)| *number);
        for (number, artist) in held {
            // A key names an artist's documents by the artist's number.
            if answers.next_number() != number {
                return Err(BuildError::Malformed(format!(
                    "the dump of artists has artist {} twice",
                    artist.id
                )));
            }
            answers.add(artist.answer)?;
            matches.add(artist.found)?;
            let person =
                DiscogsPerson { number, releases: lists.remove(&artist.id).unwrap_or_default() };
            keys.part(Kind::Person, &artist.id.to_be_bytes(), &person.encode());
            let mut words = Vec::new();
            for name in &artist.names {
                let key = text::name(name);
                if !key.is_empty() {
                    keys.number(Kind::Name, key.as_bytes(), number);
                }
                words.extend(text::words(name));
            }
            keys.words(Kind::NameWord, number, words);
        }
    }
    files::remove(&parts)?;
    version.finish_documents(answers)?;
    version.finish_documents(matches)?;
    version.finish_keys(keys, File::PeopleKeys, File::PeopleLists)
}
