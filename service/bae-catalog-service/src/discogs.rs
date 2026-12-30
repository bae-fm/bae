//! The Discogs requests the service answers, in Discogs's formats: a release,
//! a master, and the search of releases.

use crate::catalog::Reader;
use crate::format::{File, Kind};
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
            Some(("", Some(("database", "search")))) => Self::parse_search(query),
            _ => Err(Failure::unsupported("The service doesn't answer this path.")),
        }
    }

    fn parse_search(query: &str) -> Result<Self, Failure> {
        let params = Params::parse(
            query,
            &["type", "q", "release_title", "label", "catno", "barcode", "per_page", "page"],
            &[],
        )?;
        if params.get("type") != Some("release") {
            return Err(Failure::unsupported(
                "The service searches releases only: send type=release.",
            ));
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

    pub(crate) async fn answer<H: Host>(self, reader: &Reader<'_, H>) -> Result<Vec<u8>, Failure> {
        match self {
            Self::Release(id) => reader.document_of(Kind::Release.key(&id.to_be_bytes())).await,
            Self::Master(id) => reader.document_of(Kind::Group.key(&id.to_be_bytes())).await,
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
        }
    }
}
