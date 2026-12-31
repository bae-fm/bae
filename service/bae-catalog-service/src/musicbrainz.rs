//! The MusicBrainz requests the service answers, in MusicBrainz's formats:
//! the release, release group and Disc ID lookups, the URL lookup of Discogs
//! pages, and the release and ISRC searches as bae's client writes them, and
//! the requests about people ([`crate::musicbrainz_people`]).

use crate::catalog::{Keyed, Reader};
use crate::format::{self, decode_numbers, Damaged, DiscogsPage, File, Kind};
use crate::musicbrainz_people;
use crate::search::{search, Search};
use crate::serve::{array, Failure, Host, Params};
use serde_json::{json, Value};

/// What a release lookup may include: what bae's client asks for.
const RELEASE_INCLUDES: &[&str] = &[
    "recordings",
    "artist-credits",
    "release-groups",
    "release-group-rels",
    "url-rels",
    "labels",
    "media",
    "discids",
    "recording-level-rels",
    "work-level-rels",
    "work-rels",
    "artist-rels",
    "annotation",
];
const GROUP_INCLUDES: &[&str] = &["artist-credits", "url-rels"];
const DISC_INCLUDES: &[&str] =
    &["recordings", "artist-credits", "release-groups", "url-rels", "labels", "artist-rels"];
const URL_INCLUDES: &[&str] = &["release-rels", "release-group-rels"];

/// The most addresses one URL lookup names, and the most entries one search
/// page holds, as MusicBrainz limits them.
pub(crate) const MOST: usize = 100;
pub(crate) const SEARCH_PAGE: usize = 25;

/// One supported request.
pub(crate) enum Question {
    Release([u8; 16]),
    Group([u8; 16]),
    Disc(String),
    Pages { asked: Vec<(String, DiscogsPage)>, releases: bool, groups: bool },
    Releases { fields: Fields, limit: usize },
    Recordings { isrcs: Vec<String>, limit: usize, offset: usize },
    People(musicbrainz_people::Question),
}

/// The fields of a release search.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Fields {
    artist: Option<Vec<String>>,
    release: Option<Vec<String>>,
    label: Option<String>,
    catalog_number: Option<String>,
    barcode: Option<String>,
}

/// The include values of a lookup, each one the service supports for it.
pub(crate) fn includes<'a>(
    params: &'a Params,
    supported: &[&str],
) -> Result<Vec<&'a str>, Failure> {
    let asked: Vec<&str> = params
        .get("inc")
        .map(|value| value.split([' ', '+']).filter(|part| !part.is_empty()).collect())
        .unwrap_or_default();
    match asked.iter().find(|part| !supported.contains(part)) {
        Some(part) => {
            Err(Failure::unsupported(format!("The service doesn't support inc={part} here.")))
        }
        None => Ok(asked),
    }
}

pub(crate) fn lookup_params(
    query: &str,
    allowed: &[&str],
    repeated: &[&str],
) -> Result<Params, Failure> {
    let params = Params::parse(query, allowed, repeated)?;
    match params.get("fmt") {
        None | Some("json") => Ok(params),
        Some(_) => Err(Failure::unsupported("The service answers in JSON only: send fmt=json.")),
    }
}

pub(crate) fn mbid(id: &str) -> Result<[u8; 16], Failure> {
    format::mbid_bytes(id).ok_or_else(|| Failure::unsupported("Send an MBID as the id."))
}

impl Question {
    pub(crate) fn parse(path: &str, query: &str) -> Result<Self, Failure> {
        let path = path
            .strip_prefix("/ws/2/")
            .ok_or_else(|| Failure::unsupported("The service doesn't answer this path."))?;
        if let Some(question) = musicbrainz_people::Question::parse(path, query) {
            return question.map(Self::People);
        }
        match path.split_once('/') {
            Some(("release", id)) => {
                let params = lookup_params(query, &["inc", "fmt"], &[])?;
                includes(&params, RELEASE_INCLUDES)?;
                Ok(Self::Release(mbid(id)?))
            }
            Some(("release-group", id)) => {
                let params = lookup_params(query, &["inc", "fmt"], &[])?;
                includes(&params, GROUP_INCLUDES)?;
                Ok(Self::Group(mbid(id)?))
            }
            Some(("discid", id)) => {
                let params = lookup_params(query, &["inc", "fmt"], &[])?;
                includes(&params, DISC_INCLUDES)?;
                let disc_id = id.len() == 28
                    && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b));
                match disc_id {
                    true => Ok(Self::Disc(id.to_string())),
                    false => Err(Failure::unsupported("Send a Disc ID as the id.")),
                }
            }
            None if path == "url" => {
                let params = lookup_params(query, &["resource", "inc", "fmt"], &["resource"])?;
                let asked_for = includes(&params, URL_INCLUDES)?;
                let asked = params
                    .all("resource")
                    .map(|address| {
                        let page = DiscogsPage::parse(address).ok_or_else(|| {
                            Failure::unsupported("The service looks up Discogs pages only.")
                        })?;
                        Ok((address.to_string(), page))
                    })
                    .collect::<Result<Vec<_>, Failure>>()?;
                if asked.is_empty() || asked.len() > MOST {
                    return Err(Failure::unsupported("Name 1 to 100 addresses in a URL lookup."));
                }
                Ok(Self::Pages {
                    asked,
                    releases: asked_for.contains(&"release-rels"),
                    groups: asked_for.contains(&"release-group-rels"),
                })
            }
            None if path == "release" => {
                let params = lookup_params(query, &["query", "limit", "fmt"], &[])?;
                let text = params.get("query").ok_or_else(|| {
                    Failure::unsupported("Send the search in the query parameter.")
                })?;
                Ok(Self::Releases {
                    fields: Fields::parse(text)?,
                    limit: params.number("limit", SEARCH_PAGE, 1..=MOST)?,
                })
            }
            None if path == "recording" => {
                let params = lookup_params(query, &["query", "limit", "offset", "fmt"], &[])?;
                let text = params.get("query").ok_or_else(|| {
                    Failure::unsupported("Send the search in the query parameter.")
                })?;
                Ok(Self::Recordings {
                    isrcs: isrcs(text)?,
                    limit: params.number("limit", SEARCH_PAGE, 1..=MOST)?,
                    offset: params.number("offset", 0, 0..=usize::MAX)?,
                })
            }
            _ => Err(Failure::unsupported("The service doesn't answer this path.")),
        }
    }

    pub(crate) async fn answer<H: Host>(self, reader: &Reader<'_, H>) -> Result<Vec<u8>, Failure> {
        match self {
            Self::Release(id) => release_document(reader, Kind::Release.key(&id)).await,
            Self::Group(id) => release_document(reader, Kind::Group.key(&id)).await,
            Self::Disc(id) => disc(reader, &id).await,
            Self::Pages { asked, releases, groups } => {
                pages(reader, &asked, releases, groups).await
            }
            Self::Releases { fields, limit } => release_search(reader, &fields, limit).await,
            Self::Recordings { isrcs, limit, offset } => {
                recording_search(reader, &isrcs, limit, offset).await
            }
            Self::People(question) => question.answer(&reader.with_people().await?).await,
        }
    }
}

async fn release_document<H: Host>(
    reader: &Reader<'_, H>,
    key: Vec<u8>,
) -> Result<Vec<u8>, Failure> {
    reader.document_of(Keyed::Releases, File::Documents, key).await
}

/// The Disc ID lookup's answer: each release's document less the recordings,
/// which MusicBrainz's answer states without their relations.
async fn disc<H: Host>(reader: &Reader<'_, H>, id: &str) -> Result<Vec<u8>, Failure> {
    let value = reader.value(Keyed::Releases, Kind::Disc.key(id.as_bytes())).await?;
    let numbers = decode_numbers(&value)?;
    let releases = reader
        .documents(File::Documents, &numbers)
        .await?
        .iter()
        .map(|document| without_recordings(document))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(array(&format!("{{\"id\":{},\"releases\":", json!(id)), &releases, "}"))
}

fn without_recordings(document: &[u8]) -> Result<Vec<u8>, Failure> {
    let mut release: Value = serde_json::from_slice(document)
        .map_err(|error| Failure::Fault(format!("a stored release doesn't parse: {error}")))?;
    let media = release.get_mut("media").and_then(Value::as_array_mut);
    for medium in media.into_iter().flatten() {
        let tracks = medium.get_mut("tracks").and_then(Value::as_array_mut);
        for track in tracks.into_iter().flatten().filter_map(Value::as_object_mut) {
            track.remove("recording");
        }
    }
    Ok(release.to_string().into_bytes())
}

/// The URL lookup's answer. A page that no release or group links is one
/// MusicBrainz has no address for.
async fn pages<H: Host>(
    reader: &Reader<'_, H>,
    asked: &[(String, DiscogsPage)],
    releases: bool,
    groups: bool,
) -> Result<Vec<u8>, Failure> {
    let keys: Vec<Vec<u8>> = asked
        .iter()
        .map(|(_, page)| {
            let (kind, value) = page.key();
            kind.key(value.as_bytes())
        })
        .collect();
    let mut documents = Vec::new();
    let values = reader.values(Keyed::Releases, &keys).await?;
    for ((address, page), linked) in asked.iter().zip(values) {
        let Some(linked) = linked else { continue };
        let (included, target) = match page {
            DiscogsPage::Release(_) => (releases, "release"),
            DiscogsPage::Master(_) => (groups, "release_group"),
        };
        let (ids, rest) = linked.as_chunks::<16>();
        if !rest.is_empty() {
            return Err(Damaged("a link's ids end early".into()).into());
        }
        let relations: Vec<Value> = ids
            .iter()
            .filter(|_| included)
            .map(|id| {
                let id = format::mbid_text(id);
                json!({ "type": "discogs", "target-type": target, target: { "id": id } })
            })
            .collect();
        documents.push(json!({ "resource": address, "relations": relations }));
    }
    let answer = match asked.len() {
        1 => documents.pop().ok_or(Failure::NotFound)?,
        _ => json!({ "url-count": documents.len(), "url-offset": 0, "urls": documents }),
    };
    Ok(answer.to_string().into_bytes())
}

async fn release_search<H: Host>(
    reader: &Reader<'_, H>,
    fields: &Fields,
    limit: usize,
) -> Result<Vec<u8>, Failure> {
    let mut asked = Search::default();
    for (words, kind) in [(&fields.artist, Kind::Artist), (&fields.release, Kind::Title)] {
        if let Some(words) = words {
            asked.add_words(&words.join(" "), &[kind]);
        }
    }
    if let Some(label) = &fields.label {
        asked.add_label(label);
    }
    if let Some(number) = &fields.catalog_number {
        asked.add_catalog_number(number);
    }
    if let Some(barcode) = &fields.barcode {
        asked.add_barcode(barcode);
    }
    let found = search(reader, &asked, 0, limit).await?;
    let entries = reader.documents(File::Entries, &found.documents).await?;
    Ok(array(&format!("{{\"count\":{},\"offset\":0,\"releases\":", found.count), &entries, "}"))
}

/// The recordings registered under any of the codes, each with its releases.
async fn recording_search<H: Host>(
    reader: &Reader<'_, H>,
    isrcs: &[String],
    limit: usize,
    offset: usize,
) -> Result<Vec<u8>, Failure> {
    let keys: Vec<Vec<u8>> = isrcs.iter().map(|code| Kind::Isrc.key(code.as_bytes())).collect();
    let mut recordings = Vec::new();
    for value in reader.values(Keyed::Releases, &keys).await?.into_iter().flatten() {
        recordings.extend(decode_numbers(&value)?);
    }
    recordings.sort_unstable();
    recordings.dedup();
    let count = recordings.len();
    let page: Vec<u32> = recordings.into_iter().skip(offset).take(limit).collect();

    let documents = reader.documents(File::Recordings, &page).await?;
    let unpacked = documents
        .iter()
        .map(|document| format::unpack_recording(document))
        .collect::<Result<Vec<_>, _>>()?;
    let mut releases: Vec<u32> = unpacked.iter().flat_map(|(on, _)| on.iter().copied()).collect();
    releases.sort_unstable();
    releases.dedup();
    let entries = reader.documents(File::Entries, &releases).await?;

    let answered = unpacked
        .into_iter()
        .map(|(on, recording)| {
            let on = on
                .iter()
                .map(|release| {
                    let at = releases.binary_search(release).expect("each release was asked for");
                    entries[at].clone()
                })
                .collect::<Vec<_>>();
            // The stored recording is an object, which gains its releases.
            let fields = recording
                .strip_suffix(b"}")
                .ok_or_else(|| Damaged("a recording is no object".into()))?;
            let before = [fields, b",\"releases\":"].concat();
            let mut out = before;
            out.extend(array("", &on, "}"));
            Ok(out)
        })
        .collect::<Result<Vec<_>, Damaged>>()?;
    Ok(array(&format!("{{\"count\":{count},\"offset\":{offset},\"recordings\":"), &answered, "}"))
}

/// The codes of `isrc:(A OR B)`, the one recording search bae's client writes.
fn isrcs(query: &str) -> Result<Vec<String>, Failure> {
    let codes = query
        .strip_prefix("isrc:(")
        .and_then(|rest| rest.strip_suffix(')'))
        .ok_or_else(|| Failure::unsupported("Search a recording with isrc:(...)."))?;
    codes
        .split(" OR ")
        .map(|code| {
            let code = code.trim();
            match !code.is_empty() && code.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
                true => Ok(code.to_ascii_uppercase()),
                false => Err(Failure::unsupported("Write each ISRC with letters and digits only.")),
            }
        })
        .collect()
}

impl Fields {
    /// A release search's query as bae's client writes it:
    /// `artist:(+"a" +"b") AND release:(+"c") AND label:"d" AND catno:"e" AND
    /// barcode:1`. The barcode is written last and as the person typed it, so
    /// the rest of the query is its text. A field with no value counts as not
    /// given.
    fn parse(query: &str) -> Result<Self, Failure> {
        let mut fields = Self::default();
        let mut rest = query.trim();
        loop {
            let (name, value) = rest.split_once(':').ok_or_else(|| {
                Failure::unsupported("Start each clause with a field and a colon.")
            })?;
            let (repeated, after) = match name {
                "artist" | "release" => {
                    let (mut words, after) = required_words(value)?;
                    words.retain(|word| !word.trim().is_empty());
                    let field = match name {
                        "artist" => &mut fields.artist,
                        _ => &mut fields.release,
                    };
                    (given(field, words, |words| words.is_empty()), after)
                }
                "label" | "catno" => {
                    let (phrase, after) = quoted(value)?;
                    let field = match name {
                        "label" => &mut fields.label,
                        _ => &mut fields.catalog_number,
                    };
                    (given(field, phrase, |phrase| phrase.trim().is_empty()), after)
                }
                "barcode" => {
                    let text = value.to_string();
                    (given(&mut fields.barcode, text, |text| text.trim().is_empty()), "")
                }
                _ => {
                    return Err(Failure::unsupported(format!(
                        "The service doesn't support the search field {name}."
                    )))
                }
            };
            if repeated {
                return Err(Failure::unsupported(format!("Name the search field {name} once.")));
            }
            if after.is_empty() {
                if fields == Self::default() {
                    return Err(Failure::unsupported("Name a search field."));
                }
                return Ok(fields);
            }
            rest = after
                .strip_prefix(" AND ")
                .ok_or_else(|| Failure::unsupported("Join clauses with AND."))?;
        }
    }
}

/// Keep `value` as a field's, unless it is blank, and say whether the field was
/// given before.
fn given<T>(field: &mut Option<T>, value: T, blank: impl Fn(&T) -> bool) -> bool {
    !blank(&value) && field.replace(value).is_some()
}

/// A quoted phrase at the start of `text`, unescaped, and what follows it.
pub(crate) fn quoted(text: &str) -> Result<(String, &str), Failure> {
    let open = text.strip_prefix('"').ok_or_else(|| Failure::unsupported("Quote the value."))?;
    let mut phrase = String::new();
    let mut chars = open.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '"' => return Ok((phrase, &open[at + 1..])),
            '\\' => phrase.extend(chars.next().map(|(_, escaped)| escaped)),
            c => phrase.push(c),
        }
    }
    Err(Failure::unsupported("End the quoted value with a quotation mark."))
}

/// The words of `(+"a" +"b")` at the start of `text`, and what follows.
fn required_words(text: &str) -> Result<(Vec<String>, &str), Failure> {
    let mut rest = text
        .strip_prefix('(')
        .ok_or_else(|| Failure::unsupported("Put the words in parentheses."))?;
    let mut words = Vec::new();
    loop {
        rest = rest
            .strip_prefix('+')
            .ok_or_else(|| Failure::unsupported("Put + before each word."))?;
        let (word, after) = quoted(rest)?;
        words.push(word);
        if let Some(after) = after.strip_prefix(')') {
            return Ok((words, after));
        }
        rest = after
            .strip_prefix(' ')
            .ok_or_else(|| Failure::unsupported("Separate the words with spaces."))?;
    }
}
