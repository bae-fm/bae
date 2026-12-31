//! The MusicBrainz requests about people, in MusicBrainz's formats: an
//! artist's own document and relationships, the search of artists, the lists
//! of an artist's release groups and works and of a group's releases, the
//! look-ups of a work and a recording, and the searches of releases and
//! recordings by their ids.

use crate::catalog::{Keyed, Reader};
use crate::format::{self, File, Kind, MusicBrainzPerson, PagedList};
use crate::musicbrainz::{includes, lookup_params, mbid, quoted, MOST, SEARCH_PAGE};
use crate::people;
use crate::serve::{array, Failure, Host, Params, Parts};

/// What the two look-ups of an artist include: the artist's own fields, and
/// its relationships to what it made.
const ARTIST_INCLUDES: [&str; 3] = ["url-rels", "artist-rels", "aliases"];
const RELATIONSHIP_INCLUDES: [&str; 4] =
    ["release-group-rels", "release-rels", "recording-rels", "artist-credits"];
const WORK_INCLUDES: [&str; 2] = ["artist-rels", "work-rels"];
const RECORDING_INCLUDES: [&str; 3] = ["releases", "release-groups", "artist-credits"];

/// How many recordings are read at once, so that one answer holds the blocks
/// of no more.
const RECORDINGS_READ: usize = 10;

/// One supported request about people.
pub(crate) enum Question {
    Artist([u8; 16]),
    Relationships([u8; 16]),
    Artists { name: String, limit: usize },
    ReleaseGroups { artist: [u8; 16], page: Page },
    Works { artist: [u8; 16], page: Page },
    Releases { group: [u8; 16], page: Page },
    ReleasesById(Vec<[u8; 16]>),
    Work([u8; 16]),
    Recording([u8; 16]),
    RecordingsById(Vec<[u8; 16]>),
}

/// Which entries of a list a request asks for.
#[derive(Clone, Copy)]
pub(crate) struct Page {
    offset: u32,
    limit: u32,
}

impl Page {
    fn of(params: &Params) -> Result<Self, Failure> {
        let offset = params.number("offset", 0, 0..=u32::MAX as usize)?;
        let limit = params.number("limit", SEARCH_PAGE, 1..=MOST)?;
        Ok(Self { offset: offset as u32, limit: limit as u32 })
    }
}

/// Whether the include values of a lookup are `expected` and nothing else.
fn include_exactly(params: &Params, expected: &[&str]) -> bool {
    includes(params, expected).is_ok_and(|asked| expected.iter().all(|part| asked.contains(part)))
}

/// The ids of `field:(A OR B)`, the search by id that bae's client writes, or
/// `None` for a query of another field.
fn ids(query: &str, field: &str) -> Option<Result<Vec<[u8; 16]>, Failure>> {
    let listed = query.strip_prefix(field)?.strip_prefix(":(")?;
    let Some(listed) = listed.strip_suffix(')') else {
        return Some(Err(Failure::unsupported("End the ids with a parenthesis.")));
    };
    Some(listed.split(" OR ").map(|id| mbid(id.trim())).collect::<Result<Vec<_>, _>>().and_then(
        |ids| match ids.len() <= MOST {
            true => Ok(ids),
            false => Err(Failure::unsupported("Name at most 100 ids in a search.")),
        },
    ))
}

impl Question {
    /// The request about people that `path`, below `ws/2/`, and `query` ask,
    /// or `None` when they ask about releases.
    pub(crate) fn parse(path: &str, query: &str) -> Option<Result<Self, Failure>> {
        let named = |name: &str| {
            form_urlencoded::parse(query.as_bytes())
                .find(|(had, _)| had == name)
                .map(|(_, value)| value.into_owned())
        };
        match path.split_once('/') {
            Some(("artist", id)) => Some(Self::parse_artist(id, query)),
            Some(("work", id)) => Some(Self::parse_work(id, query)),
            Some(("recording", id)) => Some(Self::parse_recording(id, query)),
            None if path == "artist" => Some(Self::parse_artists(query)),
            None if path == "release-group" => Some(Self::parse_release_groups(query)),
            None if path == "work" => Some(Self::parse_works(query)),
            None if path == "release" && named("release-group").is_some() => {
                Some(Self::parse_releases(query))
            }
            None if path == "release" => {
                let ids = ids(named("query")?.as_str(), "reid")?;
                Some(Self::search_by_id(query, ids, Self::ReleasesById))
            }
            None if path == "recording" => {
                let ids = ids(named("query")?.as_str(), "rid")?;
                Some(Self::search_by_id(query, ids, Self::RecordingsById))
            }
            _ => None,
        }
    }

    fn search_by_id(
        query: &str,
        ids: Result<Vec<[u8; 16]>, Failure>,
        question: fn(Vec<[u8; 16]>) -> Self,
    ) -> Result<Self, Failure> {
        let params = lookup_params(query, &["query", "limit", "fmt"], &[])?;
        // A search answers each id it names, which a smaller page would cut.
        params.number("limit", MOST, MOST..=MOST)?;
        Ok(question(ids?))
    }

    fn parse_artist(id: &str, query: &str) -> Result<Self, Failure> {
        let params = lookup_params(query, &["inc", "fmt"], &[])?;
        let id = mbid(id)?;
        if include_exactly(&params, &ARTIST_INCLUDES) {
            return Ok(Self::Artist(id));
        }
        if include_exactly(&params, &RELATIONSHIP_INCLUDES) {
            return Ok(Self::Relationships(id));
        }
        Err(Failure::unsupported("The service doesn't answer this artist look-up."))
    }

    fn parse_work(id: &str, query: &str) -> Result<Self, Failure> {
        let params = lookup_params(query, &["inc", "fmt"], &[])?;
        match include_exactly(&params, &WORK_INCLUDES) {
            true => Ok(Self::Work(mbid(id)?)),
            false => Err(Failure::unsupported("The service doesn't answer this work look-up.")),
        }
    }

    fn parse_recording(id: &str, query: &str) -> Result<Self, Failure> {
        let params = lookup_params(query, &["inc", "fmt"], &[])?;
        match include_exactly(&params, &RECORDING_INCLUDES) {
            true => Ok(Self::Recording(mbid(id)?)),
            false => {
                Err(Failure::unsupported("The service doesn't answer this recording look-up."))
            }
        }
    }

    fn parse_artists(query: &str) -> Result<Self, Failure> {
        let params = lookup_params(query, &["query", "limit", "fmt"], &[])?;
        let unsupported = || Failure::unsupported("Search an artist with artist:\"...\".");
        let value = params.get("query").and_then(|text| text.strip_prefix("artist:"));
        let (name, after) = quoted(value.ok_or_else(unsupported)?)?;
        if !after.is_empty() {
            return Err(unsupported());
        }
        Ok(Self::Artists { name, limit: params.number("limit", SEARCH_PAGE, 1..=MOST)? })
    }

    fn parse_release_groups(query: &str) -> Result<Self, Failure> {
        let allowed = ["artist", "inc", "release-group-status", "limit", "offset", "fmt"];
        let params = lookup_params(query, &allowed, &[])?;
        includes(&params, &["artist-credits"])?;
        if params.get("release-group-status") != Some("website-default") {
            return Err(Failure::unsupported(
                "The service lists release groups with release-group-status=website-default.",
            ));
        }
        Ok(Self::ReleaseGroups { artist: browsed(&params, "artist")?, page: Page::of(&params)? })
    }

    fn parse_works(query: &str) -> Result<Self, Failure> {
        let params = lookup_params(query, &["artist", "inc", "limit", "offset", "fmt"], &[])?;
        if !include_exactly(&params, &WORK_INCLUDES) {
            return Err(Failure::unsupported("List works with inc=artist-rels+work-rels."));
        }
        Ok(Self::Works { artist: browsed(&params, "artist")?, page: Page::of(&params)? })
    }

    fn parse_releases(query: &str) -> Result<Self, Failure> {
        let params = lookup_params(query, &["release-group", "limit", "offset", "fmt"], &[])?;
        Ok(Self::Releases { group: browsed(&params, "release-group")?, page: Page::of(&params)? })
    }

    pub(crate) async fn answer<H: Host>(self, reader: &Reader<'_, H>) -> Result<Vec<u8>, Failure> {
        reader.open_people().await?;
        match self {
            Self::Artist(id) => {
                let artist = person(reader, &id).await?;
                reader.document(File::Artists, artist.number).await
            }
            Self::Relationships(id) => {
                relationships(reader, person(reader, &id).await?.relationships).await
            }
            Self::Artists { name, limit } => {
                let found = people::search_artists(reader, &name, limit).await?;
                Ok(array("{\"artists\":", &found, "}"))
            }
            Self::ReleaseGroups { artist, page } => {
                let list = person(reader, &artist).await?.release_groups;
                listed(reader, list, page, "release-group", "release-groups").await
            }
            Self::Works { artist, page } => {
                let list = person(reader, &artist).await?.works;
                listed(reader, list, page, "work", "works").await
            }
            Self::Releases { group, page } => {
                let value = reader.value(Keyed::People, Kind::GroupReleases.key(&group)).await?;
                let list = PagedList::read(&mut format::Cursor(&value))?;
                listed(reader, list, page, "release", "releases").await
            }
            Self::ReleasesById(ids) => releases_by_id(reader, &ids).await,
            Self::Work(id) => {
                reader.document_of(Keyed::People, File::Works, Kind::Work.key(&id)).await
            }
            Self::Recording(id) => {
                let key = Kind::Performance.key(&id);
                reader.document_of(Keyed::People, File::Performances, key).await
            }
            Self::RecordingsById(ids) => recordings_by_id(reader, &ids).await,
        }
    }
}

/// The id a browse lists the entries of.
fn browsed(params: &Params, name: &str) -> Result<[u8; 16], Failure> {
    let id = params
        .get(name)
        .ok_or_else(|| Failure::unsupported(format!("Send the {name} to list the entries of.")))?;
    mbid(id)
}

async fn person<H: Host>(
    reader: &Reader<'_, H>,
    id: &[u8; 16],
) -> Result<MusicBrainzPerson, Failure> {
    let value = reader.value(Keyed::People, Kind::Person.key(id)).await?;
    Ok(MusicBrainzPerson::decode(&value)?)
}

/// A page of a browse, with the count of the whole list.
async fn listed<H: Host>(
    reader: &Reader<'_, H>,
    list: PagedList,
    page: Page,
    entity: &str,
    entities: &str,
) -> Result<Vec<u8>, Failure> {
    let entries = people::page(reader, list, page.offset, page.limit).await?;
    let before = format!(
        "{{\"{entity}-count\":{},\"{entity}-offset\":{},\"{entities}\":",
        list.entries, page.offset
    );
    Ok(array(&before, &entries, "}"))
}

/// Every relationship of an artist, which MusicBrainz answers at once.
async fn relationships<H: Host>(
    reader: &Reader<'_, H>,
    list: PagedList,
) -> Result<Vec<u8>, Failure> {
    let mut parts = Parts::new(reader.host());
    parts.push(b"{\"relations\":[").await?;
    let mut pages = reader.run(File::Pages, list.documents(0, list.entries));
    let mut first = true;
    while let Some(documents) = pages.next().await? {
        for document in documents {
            for entry in format::entries(&document) {
                if !first {
                    parts.push(b",").await?;
                }
                first = false;
                parts.push(entry).await?;
            }
        }
    }
    Ok(parts.end(b"]}"))
}

/// The releases of each id, as the release search shows them. An id that was
/// merged answers with the release it became, and a release is answered once.
async fn releases_by_id<H: Host>(
    reader: &Reader<'_, H>,
    ids: &[[u8; 16]],
) -> Result<Vec<u8>, Failure> {
    let keys: Vec<Vec<u8>> = ids.iter().map(|id| Kind::Release.key(id)).collect();
    let numbers = numbers(reader.values(Keyed::Releases, &keys).await?)?;
    let entries = reader.documents(File::Entries, &numbers).await?;
    Ok(array("{\"releases\":", &entries, "}"))
}

/// Each recording with its releases, in the order of their numbers, so that
/// those that are read at once are in few blocks.
async fn recordings_by_id<H: Host>(
    reader: &Reader<'_, H>,
    ids: &[[u8; 16]],
) -> Result<Vec<u8>, Failure> {
    let keys: Vec<Vec<u8>> = ids.iter().map(|id| Kind::Performance.key(id)).collect();
    let numbers = numbers(reader.values(Keyed::People, &keys).await?)?;
    let mut parts = Parts::new(reader.host());
    parts.push(b"{\"recordings\":[").await?;
    for (read, numbers) in numbers.chunks(RECORDINGS_READ).enumerate() {
        let documents = reader.documents(File::Performances, numbers).await?;
        for (position, document) in documents.iter().enumerate() {
            if read > 0 || position > 0 {
                parts.push(b",").await?;
            }
            parts.push(document).await?;
        }
    }
    Ok(parts.end(b"]}"))
}

/// The numbers that the values of found keys name, each once and in order.
fn numbers(values: Vec<Option<Vec<u8>>>) -> Result<Vec<u32>, Failure> {
    let mut numbers = Vec::new();
    for value in values.into_iter().flatten() {
        numbers.extend(format::decode_numbers(&value)?);
    }
    numbers.sort_unstable();
    numbers.dedup();
    Ok(numbers)
}
