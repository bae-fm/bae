//! The Discogs requests the service answers, in Discogs's formats: a release,
//! a master, the search of releases, an artist, the list of an artist's
//! releases and the search of artists.

use crate::catalog::{Keyed, Reader};
use crate::format::{DiscogsPerson, File, Kind};
use crate::people;
use crate::search::{search, Search};
use crate::serve::{array, Failure, Host, Params};

/// The results of one page, as Discogs gives them: 50 when a request names no
/// size, and at most 100.
const PAGE: usize = 50;
const MOST: usize = 100;

/// One supported request.
pub(crate) enum Question {
    Release(u32),
    Master(u32),
    Search { asked: Search, page: usize, per_page: usize },
    Artist(u32),
    ArtistReleases { artist: u32, page: u32, per_page: u32 },
    Artists { name: String, per_page: usize },
}

impl Question {
    pub(crate) fn parse(path: &str, query: &str) -> Result<Self, Failure> {
        let number = |id: &str| {
            id.bytes()
                .all(|byte| byte.is_ascii_digit())
                .then(|| id.parse::<u32>().ok())
                .flatten()
                .ok_or_else(|| Failure::unsupported("Send a number as the id."))
        };
        match path.split_once('/').map(|(root, rest)| (root, rest.split_once('/'))) {
            Some(("", Some(("releases", id)))) => {
                Params::parse(query, &[], &[])?;
                Ok(Self::Release(number(id)?))
            }
            Some(("", Some(("masters", id)))) => {
                Params::parse(query, &[], &[])?;
                Ok(Self::Master(number(id)?))
            }
            Some(("", Some(("artists", rest)))) => match rest.split_once('/') {
                None => {
                    Params::parse(query, &[], &[])?;
                    Ok(Self::Artist(number(rest)?))
                }
                Some((id, "releases")) => Self::parse_releases(number(id)?, query),
                Some(_) => Err(Failure::unsupported("The service doesn't answer this path.")),
            },
            Some(("", Some(("database", "search")))) => Self::parse_search(query),
            _ => Err(Failure::unsupported("The service doesn't answer this path.")),
        }
    }

    fn parse_releases(artist: u32, query: &str) -> Result<Self, Failure> {
        let params = Params::parse(query, &["sort", "sort_order", "page", "per_page"], &[])?;
        if params.get("sort") != Some("year") || params.get("sort_order") != Some("asc") {
            return Err(Failure::unsupported(
                "The service lists an artist's releases with sort=year&sort_order=asc.",
            ));
        }
        Ok(Self::ArtistReleases {
            artist,
            page: params.number("page", 1, 1..=u32::MAX as usize)? as u32,
            per_page: params.number("per_page", PAGE, 1..=MOST)? as u32,
        })
    }

    fn parse_search(query: &str) -> Result<Self, Failure> {
        let params = Params::parse(
            query,
            &["type", "q", "release_title", "label", "catno", "barcode", "per_page", "page"],
            &[],
        )?;
        match params.get("type") {
            Some("release") => {}
            Some("artist") => return Self::parse_artist_search(query),
            _ => {
                return Err(Failure::unsupported(
                    "The service searches releases and artists: send type=release or type=artist.",
                ))
            }
        }
        // Discogs ignores a field with no value.
        let field = |name| params.get(name).map(str::trim).filter(|value| !value.is_empty());
        let mut asked = Search::default();
        if let Some(text) = field("q") {
            asked.add_words_but_stop_words(text, &[Kind::Artist, Kind::TrackArtist]);
        }
        if let Some(title) = field("release_title") {
            asked.add_words_but_stop_words(title, &[Kind::Title]);
        }
        if let Some(label) = field("label") {
            asked.add_label(label);
        }
        if let Some(number) = field("catno") {
            asked.add_catalog_number(number);
        }
        if let Some(barcode) = field("barcode") {
            asked.add_barcode(barcode);
        }
        if asked.words.is_empty() && asked.exact.is_empty() {
            return Err(Failure::unsupported("Name a search field."));
        }
        Ok(Self::Search {
            asked,
            page: params.number("page", 1, 1..=usize::MAX)?,
            per_page: params.number("per_page", PAGE, 1..=MOST)?,
        })
    }

    fn parse_artist_search(query: &str) -> Result<Self, Failure> {
        let params = Params::parse(query, &["type", "q", "per_page"], &[])?;
        let name = params.get("q").map(str::trim).filter(|name| !name.is_empty());
        Ok(Self::Artists {
            name: name.ok_or_else(|| Failure::unsupported("Name an artist in q."))?.to_string(),
            per_page: params.number("per_page", PAGE, 1..=MOST)?,
        })
    }

    pub(crate) async fn answer<H: Host>(self, reader: &Reader<'_, H>) -> Result<Vec<u8>, Failure> {
        match self {
            Self::Release(id) => release_document(reader, Kind::Release, id).await,
            Self::Master(id) => release_document(reader, Kind::Group, id).await,
            Self::Search { asked, page, per_page } => {
                let skip = (page - 1).saturating_mul(per_page);
                let found = search(reader, &asked, skip, per_page).await?;
                let entries = reader.documents(File::Entries, &found.documents).await?;
                let pages = found.count.div_ceil(per_page).max(1);
                let pagination = format!(
                    "{{\"pagination\":{{\"page\":{page},\"pages\":{pages},\
                     \"per_page\":{per_page},\"items\":{}}},\"results\":",
                    found.count
                );
                Ok(array(&pagination, &entries, "}"))
            }
            Self::Artist(id) => {
                let reader = &reader.with_people().await?;
                let artist = person(reader, id).await?;
                reader.document(File::Artists, artist.number).await
            }
            Self::ArtistReleases { artist, page, per_page } => {
                let reader = &reader.with_people().await?;
                let list = person(reader, artist).await?.releases;
                let skip = (page - 1).saturating_mul(per_page);
                let entries = people::page(reader, list, skip, per_page).await?;
                let pages = list.entries.div_ceil(per_page).max(1);
                let pagination = format!(
                    "{{\"pagination\":{{\"page\":{page},\"pages\":{pages},\
                     \"per_page\":{per_page},\"items\":{}}},\"releases\":",
                    list.entries
                );
                Ok(array(&pagination, &entries, "}"))
            }
            Self::Artists { name, per_page } => {
                let reader = &reader.with_people().await?;
                let found = people::search_artists(reader, &name, per_page).await?;
                Ok(array("{\"results\":", &found, "}"))
            }
        }
    }
}

async fn release_document<H: Host>(
    reader: &Reader<'_, H>,
    kind: Kind,
    id: u32,
) -> Result<Vec<u8>, Failure> {
    let key = kind.key(&id.to_be_bytes());
    reader.document_of(Keyed::Releases, File::Documents, key).await
}

async fn person<H: Host>(reader: &Reader<'_, H>, id: u32) -> Result<DiscogsPerson, Failure> {
    let value = reader.value(Keyed::People, Kind::Person.key(&id.to_be_bytes())).await?;
    Ok(DiscogsPerson::decode(&value)?)
}
