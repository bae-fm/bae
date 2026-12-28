//! What bae stores of a person when the person joins the library or links a
//! catalog record (§2.3, "A person's data"): the bio and links of each library
//! language and the person's band memberships, taken from what the person's
//! linked sources say (`person_sources`).

use bae_diagnostics::{error_kind, kind_only_error, ErrorFields, TypedError};
use bae_types::person_link::PersonLink;
use tracing::{debug, warn};

use crate::catalog::LookupCatalog;
use crate::person_sources::{
    CatalogMembership, FetchedSource, PersonSourcesRequest, SourceState, SourceValues,
    SourcesSnapshot,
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
/// give anything in, what MusicBrainz says of them, their other names, and, for a fill that asks
/// for them, the person's band memberships.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PersonFill {
    pub texts: Vec<FilledText>,
    /// The person's band memberships; none for a fill that does not ask for
    /// them ([`FillReach::WithoutMemberships`]).
    pub memberships: Option<FilledMemberships>,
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
    /// that answered names any.
    pub members: Option<Vec<CatalogMembership>>,
    /// The bands the person is in, as one catalog names them; none when no
    /// catalog that answered names any.
    pub bands: Option<Vec<CatalogMembership>>,
}

/// A source a person's fill reads could not be reached, or answered with an
/// error, so bae can't say what it gives the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("{0} could not be asked")]
pub struct SourceUnreachable(pub FetchedSource);

kind_only_error!(name SourceUnreachable);

/// The sources a fill reads: Wikimedia Commons gives pictures only, which a
/// fill takes from Discogs.
const FILL_SOURCES: [FetchedSource; 3] =
    [FetchedSource::MusicBrainz, FetchedSource::Discogs, FetchedSource::Wikipedia];

impl PersonFill {
    /// What `snapshot`, every source's final answer, gives a person in the
    /// library languages `languages`, as far as `reach` says. A source the
    /// fill reads that could not be reached fails the fill, as the first of
    /// them in `FILL_SOURCES`' order; a Discogs record bae holds no key to
    /// ask about gives nothing.
    ///
    /// In each language the bio is Wikipedia's in that language, else
    /// Discogs' in that language, and the links are every answering source's
    /// links for that language or for every language. The members and the
    /// bands are each MusicBrainz' where it names any, else Discogs'.
    pub fn of(
        snapshot: &SourcesSnapshot,
        languages: &[String],
        reach: FillReach,
    ) -> Result<Self, SourceUnreachable> {
        if let Some(source) = FILL_SOURCES.into_iter().find(|source| {
            snapshot
                .sources
                .iter()
                .any(|(known, state)| known == source && *state == SourceState::Unreachable)
        }) {
            return Err(SourceUnreachable(source));
        }
        let answered = |source: FetchedSource| {
            snapshot.sources.iter().find_map(|(known, state)| match state {
                SourceState::Answered(values) if *known == source => Some(values),
                _ => None,
            })
        };
        let musicbrainz = answered(FetchedSource::MusicBrainz);
        let discogs = answered(FetchedSource::Discogs);
        let wikipedia = answered(FetchedSource::Wikipedia);

        let texts = languages
            .iter()
            .map(|language| {
                let bio_of = |values: Option<&SourceValues>, source| {
                    let text = values?.bios.get(language)?.trim();
                    (!text.is_empty()).then(|| FilledBio { text: text.to_string(), source })
                };
                let bio = bio_of(wikipedia, BioSource::Wikipedia)
                    .or_else(|| bio_of(discogs, BioSource::Discogs));
                let mut links: Vec<String> = Vec::new();
                for values in [musicbrainz, discogs, wikipedia].into_iter().flatten() {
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
            [musicbrainz, discogs]
                .into_iter()
                .flatten()
                .map(side)
                .find(|named| !named.is_empty())
                .cloned()
        };
        let memberships = match reach {
            FillReach::WithMemberships => Some(FilledMemberships {
                members: named(|values| &values.members),
                bands: named(|values| &values.bands),
            }),
            FillReach::WithoutMemberships => None,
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
        Ok(Self { texts, memberships, says, other_names })
    }
}

/// The records a person links in the catalogs, which bae asks the sources
/// about and finds what it fetched for the person by.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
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

/// A picture of a person that bae keeps: the address Discogs served it from,
/// and the JPEG bae stores of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedPicture {
    pub source_url: String,
    pub jpeg: Vec<u8>,
}

/// What bae fetched for one person it fills: what the sources give, and
/// Discogs' picture of the person when it asked for one and Discogs has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedPerson {
    pub records: PersonRecords,
    pub fill: PersonFill,
    pub picture: Option<FetchedPicture>,
}

/// How far a person's fill goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FillReach {
    /// The fill of a person a write creates or links: their texts, their
    /// picture and their members and bands.
    WithMemberships,
    /// The fill of a person another person's fill creates as a member or a
    /// band: their texts and picture, and no members or bands of their own.
    WithoutMemberships,
}

/// Why what bae stores of a person could not be fetched. The write that asked
/// for it fails with why, and asking again fetches it again.
#[derive(Debug, thiserror::Error)]
pub enum PersonFetchError {
    #[error(transparent)]
    Unreachable(#[from] SourceUnreachable),
    #[error(transparent)]
    Picture(#[from] PictureFetchError),
}

/// A person whose data could not be fetched, by the name the write that
/// asked for it gives them, and why.
#[derive(Debug, thiserror::Error)]
#[error("{name}'s data could not be fetched: {failure}")]
pub struct PersonLookupFailed {
    pub name: String,
    pub failure: PersonFetchError,
}

impl TypedError for PersonLookupFailed {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(name PersonLookupFailed));
        self.failure.record(fields);
    }
}

impl TypedError for PersonFetchError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, PersonFetchError { Unreachable, Picture }));
        match self {
            Self::Unreachable(error) => error.record(fields),
            Self::Picture(error) => error.record(fields),
        }
    }
}

impl PersonLookupFailed {
    /// The class a surface words this failure in. A source that could not be
    /// reached, or a picture whose fetch can pass when asked again, names the
    /// person, as trying again later can pass; any other picture failure
    /// keeps its cause's class, such as a picture that is no image, and its
    /// detail names the person.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        let cause = match &self.failure {
            PersonFetchError::Unreachable(_) => C::Import,
            PersonFetchError::Picture(PictureFetchError::Catalog(error)) => error.category(),
            PersonFetchError::Picture(PictureFetchError::Image(error)) => error.category.clone(),
            PersonFetchError::Picture(PictureFetchError::Resize(
                bae_diagnostics::ResizeError::Image { .. },
            )) => C::CatalogAnswerUnreadable {
                catalog: crate::catalog::Catalog::Discogs.display_name().to_string(),
            },
            PersonFetchError::Picture(PictureFetchError::Resize(
                bae_diagnostics::ResizeError::Unfinished(_),
            )) => C::Internal,
        };
        if cause.retry_can_help() {
            C::PersonLookupFailed { person: self.name.clone() }
        } else {
            cause
        }
    }
}

/// Why Discogs' picture of a person could not be had.
#[derive(Debug, thiserror::Error)]
pub enum PictureFetchError {
    #[error(transparent)]
    Catalog(#[from] crate::CatalogError),
    #[error(transparent)]
    Image(#[from] bae_diagnostics::CategorizedError),
    #[error("a person's picture could not be read: {0}")]
    Resize(#[from] bae_diagnostics::ResizeError),
}

impl TypedError for PictureFetchError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, PictureFetchError { Catalog, Image, Resize }));
        match self {
            Self::Catalog(error) => error.record(fields),
            Self::Image(error) => error.record(fields),
            Self::Resize(error) => error.record(fields),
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
/// library's languages, through one catalog session, and Discogs' picture,
/// through the images its caller gives it.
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

    /// What the sources `records` leads to give the person, as far as `reach`
    /// says, and, with `picture`, Discogs' picture of the person when Discogs
    /// has one. A source that can't be reached, or a picture that can't be
    /// fetched, fails the fetch.
    pub async fn fetch(
        &self,
        records: PersonRecords,
        reach: FillReach,
        picture: bool,
    ) -> Result<FetchedPerson, PersonFetchError> {
        let request = PersonSourcesRequest {
            musicbrainz: records.musicbrainz.clone(),
            discogs: records.discogs.clone(),
            languages: self.languages.clone(),
        };
        let fill = self.session.fetch_person_fill(request, reach, self.class).await?;
        let picture = match records.discogs.as_deref().filter(|_| picture) {
            Some(discogs_id) => self.discogs_picture(discogs_id).await?,
            None => None,
        };
        Ok(FetchedPerson { records, fill, picture })
    }

    /// Discogs' picture of the artist `discogs_id`, downscaled to the JPEG
    /// bae stores; none when Discogs has none, or no key lets bae ask.
    async fn discogs_picture(
        &self,
        discogs_id: &str,
    ) -> Result<Option<FetchedPicture>, PictureFetchError> {
        let Some(source_url) = self.session.artist_image_url(discogs_id).await? else {
            return Ok(None);
        };
        let Some(image) = self.images.fetch(&source_url).await? else {
            debug!(discogs_artist_id = %discogs_id, %source_url, "Discogs' picture of a person is no image");
            return Ok(None);
        };
        let jpeg = self.diagnostics.stored_jpeg("resize an artist picture", image.bytes).await?;
        Ok(Some(FetchedPicture { source_url, jpeg }))
    }
}

#[cfg(test)]
#[path = "person_fill_tests.rs"]
mod tests;
