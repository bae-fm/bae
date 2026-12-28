//! What bae stores of a person it downloads the data of (§2.3, "A person's
//! data"): the bio and links of each library language and the person's band
//! memberships, taken from what the person's linked sources say
//! (`person_sources`). A source that may answer when asked again keeps back
//! the fields it decides, and the fill says that it is to be asked again.

use bae_diagnostics::{ResizeError, UiErrorCategory};
use bae_types::person_link::PersonLink;
use tracing::{debug, warn};

use crate::catalog::LookupCatalog;
use crate::person_sources::{
    CatalogMembership, FetchedSource, PersonSourcesRequest, SourceValues, SourcesSnapshot,
};
use crate::providers::CatalogSession;
use crate::rate_limiter::CallClass;
use crate::remote_image::RemoteImage;

/// The source a filled bio comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BioSource {
    Wikipedia,
    Discogs,
}

/// A bio the sources give in one language, with its source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilledBio {
    pub text: String,
    pub source: BioSource,
}

/// What the sources give a person in one library language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilledText {
    /// A library language's canonical tag.
    pub language: String,
    pub bio: Option<FilledBio>,
    /// The sources' web addresses for the language, each once, MusicBrainz'
    /// first, then Discogs', then Wikipedia's.
    pub links: Vec<String>,
}

/// What the sources give a person: the text of each library language they
/// give anything in, what MusicBrainz says of them, their other names, and the
/// person's band memberships.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PersonFill {
    pub texts: Vec<FilledText>,
    pub memberships: FilledMemberships,
    /// What MusicBrainz says of the person in its short fields, which the
    /// artist picker shows under their name; none when MusicBrainz says
    /// nothing or was not asked.
    pub says: Option<crate::musicbrainz::MbArtistSays>,
    /// The other names the sources give the person: MusicBrainz' aliases,
    /// then Discogs' name variations, each trimmed, with no blank one.
    pub other_names: Vec<String>,
}

/// Each end of a person's band memberships that a catalog names anyone at.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilledMemberships {
    /// The person's members, as one catalog names them; none when no catalog
    /// that decides them names any.
    pub members: Option<Vec<CatalogMembership>>,
    /// The bands the person is in, as one catalog names them; none when no
    /// catalog that decides them names any.
    pub bands: Option<Vec<CatalogMembership>>,
}

/// The width bae asks Wikimedia Commons for a picture at: the smallest of
/// Commons' standard thumbnail widths that holds the picture bae stores.
/// Commons refuses a direct request for another width.
const COMMONS_PICTURE_WIDTH: u32 = 960;

/// The sources whose answers a fill takes.
const FILL_SOURCES: [FetchedSource; 3] =
    [FetchedSource::MusicBrainz, FetchedSource::Discogs, FetchedSource::Wikipedia];

impl PersonFill {
    /// What `snapshot`, every source's final answer, gives a person in the
    /// library languages `languages`. A Discogs record bae holds no key to
    /// ask about gives nothing.
    ///
    /// A field takes a value only when each source that could give it a
    /// preferred one, or add to it, has answered, since a person keeps what
    /// they have when a later download brings more:
    ///
    /// - In each language the bio is Wikipedia's in that language, else
    ///   Discogs', so there is none while Wikipedia can't be reached.
    /// - The links are every source's links for that language or for every
    ///   language, so there are none while any source can't be reached.
    /// - The members and the bands are each MusicBrainz' where it names any,
    ///   else Discogs', so there are none while MusicBrainz can't be reached.
    /// - What MusicBrainz says and the other names are what the sources that
    ///   answered give.
    pub fn of(snapshot: &SourcesSnapshot, languages: &[String]) -> Self {
        let answered = |source| snapshot.answered(source);
        let musicbrainz = answered(FetchedSource::MusicBrainz);
        let discogs = answered(FetchedSource::Discogs);
        let wikipedia = answered(FetchedSource::Wikipedia);
        let unreachable = |source| snapshot.may_answer_later(source);
        let links_decided = !FILL_SOURCES.into_iter().any(unreachable);

        let texts = languages
            .iter()
            .map(|language| {
                let bio_of = |values: Option<&SourceValues>, source| {
                    let text = values?.bios.get(language)?.trim();
                    (!text.is_empty()).then(|| FilledBio { text: text.to_string(), source })
                };
                let bio = if unreachable(FetchedSource::Wikipedia) {
                    None
                } else {
                    bio_of(wikipedia, BioSource::Wikipedia)
                        .or_else(|| bio_of(discogs, BioSource::Discogs))
                };
                let mut links: Vec<String> = Vec::new();
                let sources = [musicbrainz, discogs, wikipedia];
                for values in sources.into_iter().flatten().filter(|_| links_decided) {
                    for link in &values.links {
                        if link.language.as_deref().is_some_and(|own| own != language) {
                            continue;
                        }
                        let link = match PersonLink::parse(&link.url) {
                            Ok(link) => link,
                            Err(error) => {
                                warn!(
                                    "a source gives a person a link that is kept nowhere: {error}"
                                );
                                continue;
                            }
                        };
                        if !links.contains(&link.url) {
                            links.push(link.url);
                        }
                    }
                }
                FilledText { language: language.clone(), bio, links }
            })
            .filter(|text| text.bio.is_some() || !text.links.is_empty())
            .collect();

        let named = |side: fn(&SourceValues) -> &Vec<CatalogMembership>| {
            if unreachable(FetchedSource::MusicBrainz) {
                return None;
            }
            [musicbrainz, discogs]
                .into_iter()
                .flatten()
                .map(side)
                .find(|named| !named.is_empty())
                .cloned()
        };
        let memberships = FilledMemberships {
            members: named(|values| &values.members),
            bands: named(|values| &values.bands),
        };
        let says = musicbrainz.and_then(|values| values.says.clone());
        let other_names = [musicbrainz, discogs]
            .into_iter()
            .flatten()
            .flat_map(|values| &values.other_names)
            .map(|name| name.trim())
            .filter(|name| !name.is_empty())
            .map(str::to_string)
            .collect();
        Self { texts, memberships, says, other_names }
    }
}

/// The records a person links in the catalogs, which bae asks the sources
/// about.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PersonRecords {
    pub musicbrainz: Option<String>,
    pub discogs: Option<String>,
}

impl PersonRecords {
    /// The records of the person at the other end of `membership`.
    pub fn of_membership(membership: &CatalogMembership) -> Self {
        let mut records = Self::default();
        *records.record_mut(membership.catalog) = Some(membership.id.clone());
        records
    }

    /// The record the person links in `catalog`.
    pub fn record_mut(&mut self, catalog: LookupCatalog) -> &mut Option<String> {
        match catalog {
            LookupCatalog::MusicBrainz => &mut self.musicbrainz,
            LookupCatalog::Discogs => &mut self.discogs,
        }
    }

    /// Whether the person links no record, so no source can be asked about
    /// them.
    pub fn is_empty(&self) -> bool {
        self.musicbrainz.is_none() && self.discogs.is_none()
    }
}

/// A picture of a person that bae keeps: the address its source served it
/// from, and the JPEG bae stores of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedPicture {
    pub source_url: String,
    pub jpeg: Vec<u8>,
}

/// What bae fetched for one person it downloads: what the sources give, and a
/// picture of the person when it asked for one and a source has one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FetchedPerson {
    pub fill: PersonFill,
    pub picture: Option<FetchedPicture>,
    /// Whether a source, or a picture, could not be had and may be when asked
    /// again.
    pub unanswered: bool,
    /// Whether a source asked for a key, which this device has none of or
    /// which the source refused.
    pub needs_key: bool,
}

/// Why a source's picture of a person could not be had.
#[derive(Debug, thiserror::Error)]
pub enum PictureFetchError {
    #[error(transparent)]
    Catalog(#[from] crate::CatalogError),
    #[error(transparent)]
    Image(#[from] bae_diagnostics::CategorizedError),
    #[error("a person's picture could not be read: {0}")]
    Resize(#[from] ResizeError),
}

impl PictureFetchError {
    /// Whether the failure says the source serves no picture bae can keep:
    /// an answer bae cannot read, or bytes that are no image. Any other
    /// failure may pass, or is bae's own, so bae asks again.
    fn says_no_picture(&self) -> bool {
        match self {
            Self::Catalog(error) => {
                matches!(error.category(), UiErrorCategory::CatalogAnswerUnreadable { .. })
            }
            Self::Image(error) => {
                matches!(error.category, UiErrorCategory::CatalogAnswerUnreadable { .. })
            }
            Self::Resize(ResizeError::Image { .. }) => true,
            Self::Resize(ResizeError::Unfinished(_)) => false,
        }
    }
}

/// Where a person's picture comes from: the images of an address, kept by
/// the caller, which this crate does not own.
#[async_trait::async_trait]
pub trait PictureImages: Send + Sync {
    /// The image at `url`; none when its host serves none.
    async fn fetch(
        &self,
        url: &str,
    ) -> Result<Option<RemoteImage>, bae_diagnostics::CategorizedError>;
}

/// Fetches what bae stores of a person: what the sources give in the
/// library's languages, through one catalog session, and a picture of the
/// person, through the images its caller gives it.
pub struct PersonFetcher {
    session: CatalogSession,
    images: std::sync::Arc<dyn PictureImages>,
    diagnostics: bae_diagnostics::Diagnostics,
    /// The library's languages, canonical tags in the library's order.
    languages: Vec<String>,
    /// How the sources' calls are admitted, and the work they are part of.
    class: CallClass,
}

impl PersonFetcher {
    pub fn new(
        session: CatalogSession,
        images: std::sync::Arc<dyn PictureImages>,
        diagnostics: bae_diagnostics::Diagnostics,
        languages: Vec<String>,
        class: CallClass,
    ) -> Self {
        Self { session, images, diagnostics, languages, class }
    }

    /// What the sources `records` leads to give the person, and, with
    /// `picture`, a picture of the person when a source has one
    /// ([`Self::picture`]).
    pub async fn fetch(&self, records: &PersonRecords, picture: bool) -> FetchedPerson {
        let request = PersonSourcesRequest {
            musicbrainz: records.musicbrainz.clone(),
            discogs: records.discogs.clone(),
            languages: self.languages.clone(),
        };
        let (states, _) = tokio::sync::watch::channel(SourcesSnapshot::asking(&request));
        self.session.ask_person_sources(request, &states, self.class).await;
        let snapshot = states.borrow().clone();
        let fill = PersonFill::of(&snapshot, &self.languages);
        let mut unanswered =
            FILL_SOURCES.into_iter().any(|source| snapshot.may_answer_later(source));
        let picture = match picture {
            true => self.picture(records, &snapshot).await,
            false => Ok(None),
        };
        let picture = picture.unwrap_or_else(|PictureLater| {
            unanswered = true;
            None
        });
        FetchedPerson { fill, picture, unanswered, needs_key: snapshot.needs_key() }
    }

    /// The picture of the person: Discogs' where it has one, else the one
    /// Wikimedia Commons has; none when neither has one. A source that may
    /// have one when asked again gives [`PictureLater`], and none after it
    /// is taken, since a person keeps the first picture stored.
    async fn picture(
        &self,
        records: &PersonRecords,
        snapshot: &SourcesSnapshot,
    ) -> Result<Option<FetchedPicture>, PictureLater> {
        if let Some(discogs_id) = records.discogs.as_deref() {
            if snapshot.may_answer_later(FetchedSource::Discogs) {
                return Err(PictureLater);
            }
            // A Discogs that answered nothing about the person is not asked
            // a second time.
            if snapshot.answered(FetchedSource::Discogs).is_some() {
                let fetched = self.discogs_picture(discogs_id).await;
                if let Some(picture) = had("Discogs", discogs_id, fetched)? {
                    return Ok(Some(picture));
                }
            }
        }
        if snapshot.may_answer_later(FetchedSource::Commons) {
            return Err(PictureLater);
        }
        let commons = snapshot.answered(FetchedSource::Commons);
        let Some(address) = commons.and_then(|values| values.pictures.first()) else {
            return Ok(None);
        };
        had("Wikimedia Commons", address, self.commons_picture(address).await)
    }

    /// Discogs' picture of the artist `discogs_id`; none when Discogs has
    /// none, or no key lets bae ask.
    async fn discogs_picture(
        &self,
        discogs_id: &str,
    ) -> Result<Option<FetchedPicture>, PictureFetchError> {
        let Some(source_url) = self.session.artist_image_url(discogs_id, self.class).await? else {
            return Ok(None);
        };
        self.picture_at(&source_url, &source_url).await
    }

    /// The picture of the Commons file at `address`, which names it in the
    /// library, asked at [`COMMONS_PICTURE_WIDTH`].
    async fn commons_picture(
        &self,
        address: &str,
    ) -> Result<Option<FetchedPicture>, PictureFetchError> {
        let sized = format!("{address}?width={COMMONS_PICTURE_WIDTH}");
        self.picture_at(&sized, address).await
    }

    /// The picture served at `url`, downscaled to the JPEG bae stores, which
    /// `source_url` names; none when `url` serves no image.
    async fn picture_at(
        &self,
        url: &str,
        source_url: &str,
    ) -> Result<Option<FetchedPicture>, PictureFetchError> {
        let Some(image) = self.images.fetch(url).await? else {
            debug!(%url, "a person's picture is no image");
            return Ok(None);
        };
        let jpeg = self.diagnostics.stored_jpeg("resize an artist picture", image.bytes).await?;
        Ok(Some(FetchedPicture { source_url: source_url.to_string(), jpeg }))
    }
}

/// A source may have a picture of the person when asked again.
struct PictureLater;

/// What `source`'s fetch of the picture `of` came to.
fn had(
    source: &str,
    of: &str,
    fetched: Result<Option<FetchedPicture>, PictureFetchError>,
) -> Result<Option<FetchedPicture>, PictureLater> {
    fetched.or_else(|error| {
        warn!("{source}'s picture of a person, {of}, could not be had: {error}");
        match error.says_no_picture() {
            true => Ok(None),
            false => Err(PictureLater),
        }
    })
}

#[cfg(test)]
#[path = "person_fill_tests.rs"]
mod tests;
