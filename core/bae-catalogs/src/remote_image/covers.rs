//! The covers catalogs offer a release: where each image and its downscaled
//! copies live, whether a catalog stated it is there, and which of them a
//! surface offers.

use crate::catalog::Catalog;
use crate::musicbrainz::DiscogsPage;
use crate::person_sources::FetchedSource;

/// Where the Cover Art Archive serves images from. Every path under it is fixed
/// by the entity's MusicBrainz id, so an image's address is knowable without
/// asking the archive anything.
pub const ARCHIVE: &str = "https://coverartarchive.org";

/// The own name of the service that serves `url`: the Cover Art Archive,
/// Discogs, Wikimedia Commons, or else the address's host. An address with no
/// host names itself: no request can be made for it, which is bae's own fault
/// and names no service.
pub fn service_of(url: &str) -> String {
    let parsed = url::Url::parse(url);
    match parsed.as_ref().map(url::Url::host_str) {
        Ok(Some("coverartarchive.org")) => Catalog::MusicBrainz.cover_source_name().to_string(),
        Ok(Some("commons.wikimedia.org")) => FetchedSource::Commons.to_string(),
        Ok(Some(host)) if is_discogs_host(host) => Catalog::Discogs.display_name().to_string(),
        Ok(Some(host)) => host.to_string(),
        Ok(None) | Err(_) => url.to_string(),
    }
}

/// Whether `url` is an address Discogs serves, which its terms ask a notice
/// beside what came from.
pub fn served_by_discogs(url: &url::Url) -> bool {
    url.host_str().is_some_and(is_discogs_host)
}

fn is_discogs_host(host: &str) -> bool {
    host == "discogs.com" || host.ends_with(".discogs.com")
}

/// A remote cover art option from an external source: where the image and its
/// downscaled copies live, and which service is offering them ([`CoverService`]).
///
/// Its `standing` says whether a catalog stated the image is there. For the
/// Cover Art Archive the address is derived from the entity id, so it exists
/// before anything is known: a MusicBrainz release document's own
/// `cover-art-archive` block states whether the archive serves its front, and
/// nothing states it for a search result, a release group or a release
/// document without that block.
///
/// This is a cover a person browses to. What bae takes by itself is an
/// [`ArchiveCover`]. [`offered_covers`] is what to offer among covers.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RemoteCover {
    pub image: RemoteImageSet,
    pub label: CoverLabel,
    pub source: CoverService,
    pub standing: CoverStanding,
}

impl RemoteCover {
    /// Whether `other` is this cover's picture, at the same address. One that
    /// is stands as stated when either of the two states it.
    fn merge(&mut self, other: &RemoteCover) -> bool {
        let same = self.image.url == other.image.url;
        if same && other.standing == CoverStanding::Stated {
            self.standing = CoverStanding::Stated;
        }
        same
    }
}

/// A picture of the Cover Art Archive: the one service bae takes a cover from
/// by itself, for the draft a pick writes and for the cards of releases and
/// albums. A picture of Discogs' is a [`RemoteCover`] only.
///
/// A record's cover is one of three things, read off
/// `MetadataResult::cover_art`: a stated cover (the record has one), an
/// unstated address (the record said nothing), or `None` (the record states
/// it has none). A pick tries the covers of
/// [`crate::source_release::pick_covers`] in turn, and a card of one release
/// shows [`card_cover`].
///
/// `Serialize`/`Deserialize`: the columns that list a pick's covers store it,
/// and `MetadataResult::cover_art` is persisted with an identify verdict.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ArchiveCover {
    pub image: RemoteImageSet,
    pub label: CoverLabel,
    pub standing: CoverStanding,
}

impl From<ArchiveCover> for RemoteCover {
    fn from(cover: ArchiveCover) -> Self {
        let ArchiveCover { image, label, standing } = cover;
        Self { image, label, source: CoverService::MusicBrainz, standing }
    }
}

impl ArchiveCover {
    /// Whether `other` is this picture, at the same address.
    pub fn is_same_picture(&self, other: &ArchiveCover) -> bool {
        self.image.url == other.image.url
    }

    /// Whether this is the front of a MusicBrainz release group: the cover
    /// the album is represented by, which may not be this pressing's.
    fn is_release_group_front(&self) -> bool {
        self.label == CoverLabel::Lead { release_group: true }
    }
}

/// The service that offers a cover, with, for a Discogs image, the page that
/// lists it: Discogs' terms ask for a link to that page beside the image.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "catalog")]
pub enum CoverService {
    /// The Cover Art Archive, MusicBrainz's images.
    MusicBrainz,
    Discogs {
        /// The page of the Discogs release or master whose document lists the
        /// image.
        page: url::Url,
    },
}

impl CoverService {
    /// The catalog whose service this is.
    pub fn catalog(&self) -> Catalog {
        match self {
            Self::MusicBrainz => Catalog::MusicBrainz,
            Self::Discogs { .. } => Catalog::Discogs,
        }
    }

    /// The page that lists a Discogs image; `None` for another service's.
    pub fn discogs_page(&self) -> Option<&url::Url> {
        match self {
            Self::MusicBrainz => None,
            Self::Discogs { page } => Some(page),
        }
    }

    /// The service of the columns that store one: its catalog, and the page of
    /// a Discogs image. `None` for a pair that names no service: a Discogs
    /// image with no page, a page on another service's image, or a catalog
    /// that serves no covers.
    pub fn from_columns(catalog: Catalog, discogs_page: Option<url::Url>) -> Option<Self> {
        match (catalog, discogs_page) {
            (Catalog::MusicBrainz, None) => Some(Self::MusicBrainz),
            (Catalog::Discogs, Some(page)) => Some(Self::Discogs { page }),
            _ => None,
        }
    }
}

/// What a catalog offers a cover as, left for each surface to word in its
/// own language: core sends no prose about a cover.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CoverLabel {
    /// The catalog's lead image of one entity: a Discogs search result's
    /// image, a MusicBrainz release's front image, or (`release_group`) the
    /// front image of the release group the album belongs to.
    Lead { release_group: bool },
    /// One image of the catalog's own gallery of an entity.
    Gallery { types: Vec<CoverImageType>, comment: String },
}

impl CoverLabel {
    /// What a catalog's lead image shows: the front.
    pub const LEAD_TYPE: CoverImageType = CoverImageType::Front;
}

/// What a Cover Art Archive image shows, by the archive's own vocabulary.
/// A name the archive adds later reads as `Other` until bae lists it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CoverImageType {
    Front,
    Back,
    Booklet,
    Medium,
    Obi,
    Spine,
    Track,
    Liner,
    Sticker,
    Poster,
    Watermark,
    #[serde(rename = "Raw/Unedited")]
    Raw,
    #[serde(rename = "Matrix/Runout")]
    Matrix,
    Top,
    Bottom,
    Tray,
    #[serde(other)]
    Other,
}

impl CoverImageType {
    /// Every type with the key bae stores it under.
    const KEYS: [(Self, &'static str); 17] = [
        (Self::Front, "front"),
        (Self::Back, "back"),
        (Self::Booklet, "booklet"),
        (Self::Medium, "medium"),
        (Self::Obi, "obi"),
        (Self::Spine, "spine"),
        (Self::Track, "track"),
        (Self::Liner, "liner"),
        (Self::Sticker, "sticker"),
        (Self::Poster, "poster"),
        (Self::Watermark, "watermark"),
        (Self::Raw, "raw"),
        (Self::Matrix, "matrix"),
        (Self::Top, "top"),
        (Self::Bottom, "bottom"),
        (Self::Tray, "tray"),
        (Self::Other, "other"),
    ];

    /// The key bae stores the type under.
    pub fn key(self) -> &'static str {
        Self::KEYS
            .iter()
            .find_map(|(image_type, key)| (*image_type == self).then_some(*key))
            .expect("every type has a key")
    }

    /// The type stored under `key`.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::KEYS.iter().find_map(|(image_type, name)| (*name == key).then_some(*image_type))
    }
}

/// Whether a catalog stated a cover is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CoverStanding {
    /// A catalog's document lists this image: a Discogs image, an archive
    /// gallery entry, a MusicBrainz release whose document says the archive
    /// serves its front.
    Stated,
    /// An address nothing has said anything about: the archive's front for a
    /// MusicBrainz search result or release group. It may hold nothing.
    Unstated,
}

/// How a standing is stored. Only the desktop's candidate and source-release
/// tables store covers.
impl CoverStanding {
    /// The stored column value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stated => "stated",
            Self::Unstated => "unstated",
        }
    }

    /// The standing a stored column value names.
    pub fn from_column(value: &str) -> Option<Self> {
        match value {
            "stated" => Some(Self::Stated),
            "unstated" => Some(Self::Unstated),
            _ => None,
        }
    }
}

/// One entry of the covers a release offers, or of the covers a pick tries.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CoverEntry {
    /// A picture at an address.
    Picture(RemoteCover),
    /// The pictures of a Discogs release or master that was read from a
    /// source with none. They are not stated, which is another thing than a
    /// document of discogs.com that lists none: discogs.com is asked what it
    /// lists when they are wanted.
    UnlistedDiscogs(DiscogsPage),
}

impl CoverEntry {
    /// The picture, where the entry is one.
    pub fn picture(&self) -> Option<&RemoteCover> {
        match self {
            Self::Picture(cover) => Some(cover),
            Self::UnlistedDiscogs(_) => None,
        }
    }

    /// The picture of the Cover Art Archive, where the entry is one.
    pub fn archive(&self) -> Option<ArchiveCover> {
        match self {
            Self::Picture(RemoteCover {
                image,
                label,
                source: CoverService::MusicBrainz,
                standing,
            }) => Some(ArchiveCover {
                image: image.clone(),
                label: label.clone(),
                standing: *standing,
            }),
            Self::Picture(RemoteCover { source: CoverService::Discogs { .. }, .. })
            | Self::UnlistedDiscogs(_) => None,
        }
    }

    /// Whether this is the front of a MusicBrainz release group: the cover
    /// the album is represented by, which may not be this pressing's.
    pub(crate) fn is_release_group_front(&self) -> bool {
        matches!(
            self,
            Self::Picture(RemoteCover { label: CoverLabel::Lead { release_group: true }, .. })
        )
    }

    fn is_stated(&self) -> bool {
        self.picture().is_some_and(|cover| cover.standing == CoverStanding::Stated)
    }
}

impl From<RemoteCover> for CoverEntry {
    fn from(cover: RemoteCover) -> Self {
        Self::Picture(cover)
    }
}

/// Put `entry` among `entries` unless it is there already: a picture by its
/// address, unlisted pictures by their page. A picture there already is stated
/// when either of the two stated it.
pub fn push_unique_entry(entries: &mut Vec<CoverEntry>, entry: CoverEntry) {
    let there = entries.iter_mut().any(|kept| match (kept, &entry) {
        (CoverEntry::Picture(kept), CoverEntry::Picture(entry)) => kept.merge(entry),
        (kept, entry) => kept == entry,
    });
    if !there {
        entries.push(entry);
    }
}

/// Whether any of `entries` is a picture a catalog states is there.
pub(crate) fn states_a_picture(entries: &[CoverEntry]) -> bool {
    entries.iter().any(CoverEntry::is_stated)
}

/// The one picture a card shows of `covers`, which has one address and no
/// second try: the first a catalog states is there; else the album's, where a
/// pressing's own cover is not stated; else the first there is.
pub fn card_cover<'a>(
    covers: impl Iterator<Item = &'a ArchiveCover> + Clone,
) -> Option<ArchiveCover> {
    covers
        .clone()
        .find(|cover| cover.standing == CoverStanding::Stated)
        .or_else(|| covers.clone().find(|cover| cover.is_release_group_front()))
        .or_else(|| covers.clone().next())
        .cloned()
}

/// The covers to offer from `covers`, in their order: every one a catalog
/// stated, or — only when none is stated — the unstated addresses. A record
/// that states it has no cover contributes none, so it is never offered.
///
/// The covers a stored link offers a picker apply this. A pick's covers keep
/// an unstated one in its place ([`crate::source_release::pick_covers`]), and a
/// card of one release takes [`card_cover`].
pub fn offered_covers(covers: impl IntoIterator<Item = RemoteCover>) -> Vec<RemoteCover> {
    let (stated, unstated): (Vec<_>, Vec<_>) =
        covers.into_iter().partition(|cover| cover.standing == CoverStanding::Stated);
    if stated.is_empty() {
        unstated
    } else {
        stated
    }
}

/// The picture the heading of a release group's card shows of `covers`: the
/// first a catalog states is there, else the first there is.
pub fn preferred_cover(covers: impl IntoIterator<Item = ArchiveCover>) -> Option<ArchiveCover> {
    let covers: Vec<ArchiveCover> = covers.into_iter().collect();
    covers.iter().find(|cover| cover.standing == CoverStanding::Stated).or(covers.first()).cloned()
}

/// One catalog image: the original, and every downscaled copy the catalog
/// serves of it with the size that copy is bounded to.
///
/// Which copy a slot draws follows from the slot's size, through
/// [`RemoteImageSet::url_covering`] — never from a caller naming a thumbnail —
/// so a large slot can never be handed a copy too small for it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RemoteImageSet {
    /// The original: the largest image the catalog serves, and the one an
    /// import commits.
    pub url: String,
    /// Smaller copies, one per box size.
    pub downscaled: Vec<DownscaledCopy>,
}

/// A copy of a catalog image scaled to fit in a `max_edge` × `max_edge` box:
/// its longer side is at most `max_edge` pixels. A catalog never scales up, so
/// a copy of an image smaller than the box is the image at its own size.
///
/// A copy is there exactly when its image is — each catalog serves its copies
/// of every image it holds — so it carries no standing of its own: the
/// cover's [`CoverStanding`] is the copies' too.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DownscaledCopy {
    pub url: String,
    pub max_edge: u32,
}

/// Whether `address` is an http or https address, the only kind bae can ask
/// for an image at.
fn is_web_address(address: &str) -> bool {
    url::Url::parse(address).is_ok_and(|parsed| matches!(parsed.scheme(), "http" | "https"))
}

/// The image address `address`, which `catalog` answered with, when bae can
/// ask for it. A catalog's answers are read through this, so one that is no
/// web address is left out, with a warning, where it enters.
pub(crate) fn served_address(address: &str, catalog: Catalog) -> Option<&str> {
    let served = is_web_address(address);
    if !served {
        let catalog = catalog.display_name();
        tracing::warn!("{catalog} answered with no web address for an image: {address:?}");
    }
    served.then_some(address)
}

impl RemoteImageSet {
    /// The first of the set's addresses that is no web address, for a set a
    /// person or an agent gives.
    pub fn non_web_address(&self) -> Option<&str> {
        std::iter::once(self.url.as_str())
            .chain(self.downscaled.iter().map(|copy| copy.url.as_str()))
            .find(|address| !is_web_address(address))
    }

    /// An image the catalog serves at one size only.
    pub fn original(url: String) -> Self {
        Self { url, downscaled: Vec::new() }
    }

    /// The image with the downscaled copies that a stored row lists, in the
    /// order the read returns them. The read's query sorts the copies
    /// smallest first, and the copies table's key allows one copy for each box
    /// size, so this constructor neither sorts nor removes copies.
    pub fn stored(url: String, downscaled: Vec<DownscaledCopy>) -> Self {
        Self { url, downscaled }
    }

    /// The image with its downscaled copies, one per box size, smallest first.
    pub fn with_copies(url: String, mut downscaled: Vec<DownscaledCopy>) -> Self {
        downscaled.sort_by_key(|copy| copy.max_edge);
        downscaled.dedup_by_key(|copy| copy.max_edge);
        Self { url, downscaled }
    }

    /// The smallest downscaled copy whose box is at least `pixels` on a
    /// side, or `None` when no copy's is and the original is the image to
    /// read.
    pub fn copy_covering(&self, pixels: u32) -> Option<&DownscaledCopy> {
        self.downscaled
            .iter()
            .filter(|copy| copy.max_edge >= pixels)
            .min_by_key(|copy| copy.max_edge)
    }

    /// Where to read the image at `pixels` on its longer side or more: the
    /// smallest copy that is that long, or the original when no copy is.
    pub fn url_covering(&self, pixels: u32) -> &str {
        self.copy_covering(pixels).map_or(&self.url, |copy| &copy.url)
    }
}

impl ArchiveCover {
    /// The archive's address for a MusicBrainz release's front image — this
    /// pressing's own cover, if the archive holds one. Unstated: only the
    /// release's document says whether it does ([`musicbrainz_release_cover`]).
    pub fn musicbrainz_release(release_id: &str) -> Self {
        Self::cover_art_archive("release", release_id, CoverLabel::Lead { release_group: false })
    }

    /// The archive's address for a MusicBrainz release group's front image —
    /// the cover the album is represented by, which is some release in the
    /// group's and may not be this pressing's. Unstated: no document says
    /// whether the archive holds one.
    pub fn musicbrainz_release_group(release_group_id: &str) -> Self {
        Self::cover_art_archive(
            "release-group",
            release_group_id,
            CoverLabel::Lead { release_group: true },
        )
    }

    fn cover_art_archive(entity: &str, id: &str, label: CoverLabel) -> Self {
        let front = format!("{ARCHIVE}/{entity}/{id}/front");
        let downscaled = ARCHIVE_COPY_EDGES
            .iter()
            .map(|&max_edge| DownscaledCopy { url: format!("{front}-{max_edge}"), max_edge })
            .collect();
        Self {
            image: RemoteImageSet::with_copies(front, downscaled),
            label,
            standing: CoverStanding::Unstated,
        }
    }
}

/// The bounding boxes the Cover Art Archive serves every image's copies at:
/// `front-250`, `front-500`, `front-1200` beside `front`. The archive's API
/// serves these for every image it holds (and each gallery entry lists them
/// under `thumbnails`), so a derived copy exists exactly when its image does:
/// the copies share the cover's [`CoverStanding`]. A copy that answers with
/// nothing is an image that is not there, not a copy missing beside it.
const ARCHIVE_COPY_EDGES: [u32; 3] = [250, 500, 1200];

/// This pressing's own front image, as the release document's
/// `cover-art-archive` block states it: stated where the archive serves one (an
/// image is registered and the release's art isn't darkened), and `None` where
/// it serves none. A document without the block states nothing, so the
/// archive's address is offered unstated, as a search result's is.
pub fn musicbrainz_release_cover(
    response: &crate::musicbrainz::MbReleaseResponse,
) -> Option<ArchiveCover> {
    let address = ArchiveCover::musicbrainz_release(&response.id);
    match &response.cover_art_archive {
        Some(block) => (block.front && !block.darkened)
            .then_some(ArchiveCover { standing: CoverStanding::Stated, ..address }),
        None => Some(address),
    }
}

/// The album this release belongs to, as the archive addresses it.
///
/// No statement anywhere in MusicBrainz's data says whether the archive holds
/// an image there — a release group document carries no `cover-art-archive`
/// block — so the address is offered and the fetch is what answers. That is
/// why it is an album option and never a pressing's: it may be some other
/// release's cover, and it may be nothing at all.
pub fn musicbrainz_album_cover(
    response: &crate::musicbrainz::MbReleaseResponse,
) -> Option<ArchiveCover> {
    response.release_group.as_ref().map(|group| ArchiveCover::musicbrainz_release_group(&group.id))
}

/// Append `cover` unless the list already offers the same image. Two identity
/// rows on one release can name the same archive entity, and the picker should
/// show that image once — stated, when either of the two stated it.
pub fn push_unique_cover(covers: &mut Vec<RemoteCover>, cover: RemoteCover) {
    if !covers.iter_mut().any(|kept| kept.merge(&cover)) {
        covers.push(cover);
    }
}

#[cfg(test)]
#[path = "covers_tests.rs"]
mod tests;
