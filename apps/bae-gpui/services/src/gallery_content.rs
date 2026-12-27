use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, Title},
    strings::Strings,
    text, BridgeCoverChoice, BridgeCoverFetch, BridgeCoverGallery, BridgeCoverImageType,
    BridgeCoverItemLabel, BridgeCoverKey, BridgeGalleryCover, BridgeGalleryGroupKind,
    BridgeGalleryNeighbours, BridgePictureName, BridgeReleaseGallery, BridgeReleasePicture,
};
use bae_gpui_bae_kit_services::ImageContent;
use url::Url;

use crate::lightbox_place::{
    LightboxDiscogsLine, LightboxGroup, LightboxImage, LightboxNeighbors, LightboxPlace,
};

/// One picture of a gallery: what the Change cover sheet's tiles, its preview and the lightbox
/// draw, with the text that names it. The group it is in names its source, so the name says
/// only what the picture shows.
#[derive(Clone, Debug)]
pub struct GalleryPicture {
    /// Identifies the picture among the gallery's pictures.
    pub id: BridgeCoverKey,
    pub image: ImageContent,
    /// What the picture shows.
    pub label: String,
    /// The line under the name of an embedded picture: how many audio files hold it.
    pub count_line: Option<String>,
    /// Whether this picture is the saved cover of the release or folder, or what saving it as
    /// the cover selects.
    pub choice: BridgeCoverChoice,
    /// The name of the group the picture is in, which the preview says it comes from.
    pub source_label: String,
}

impl PartialEq for GalleryPicture {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.image == other.image
            && self.choice == other.choice
            && self.label == other.label
            && self.source_label == other.source_label
    }
}

impl LightboxImage for GalleryPicture {
    type Id = BridgeCoverKey;

    fn id(&self) -> &BridgeCoverKey {
        &self.id
    }

    fn label(&self) -> &str {
        &self.label
    }

    fn image(&self) -> &ImageContent {
        &self.image
    }
}

/// The picture a gallery shows, with its place among all its pictures counted from zero, how
/// many there are, and the pictures around it, as core's read returns them.
#[derive(Clone, Debug, PartialEq)]
pub struct GalleryShown {
    pub picture: GalleryPicture,
    pub position: u32,
    pub total: u32,
    pub neighbors: Option<LightboxNeighbors<BridgeCoverKey>>,
    /// The page on Discogs that the notice beside the picture opens; none shows no notice.
    pub discogs_page: Option<Url>,
}

/// One section of the Change cover sheet: the pictures of one source under its name, with the
/// count core's read gave it. A section waits while this device has no stored list of the
/// catalog's pictures: it holds at most the saved cover.
#[derive(Clone, Debug, PartialEq)]
pub struct GallerySection {
    pub title: String,
    pub items: Vec<GalleryPicture>,
    pub count: u32,
    pub waiting: bool,
    /// The page on Discogs that the notice after the section's pictures opens; none shows no
    /// notice.
    pub discogs_page: Option<Url>,
}

/// What a gallery draws, as core's read returns it: each source's pictures in the order the
/// sheet, the strip and the arrows walk them, and the picture shown with its place.
#[derive(Clone, Debug, PartialEq)]
pub struct GalleryContent {
    pub groups: Vec<GallerySection>,
    /// The catalogs whose list is still to arrive and that have no picture, which only the
    /// lightbox's strip names, each with a spinner.
    pub pending: Vec<String>,
    /// Whether a catalog links the release or candidate.
    pub catalog_linked: bool,
    /// Whether a catalog's list of pictures is still to arrive.
    pub waiting: bool,
    /// Whether the lightbox shows its strip.
    pub shows_strip: bool,
    /// Whether the lightbox keeps the line for Discogs' data notice.
    pub keeps_discogs_line: bool,
    pub shown: Option<GalleryShown>,
}

impl GalleryContent {
    /// Where the lightbox stands, or nothing while the gallery shows none.
    pub fn place(&self) -> Option<LightboxPlace<GalleryPicture>> {
        let shown = self.shown.as_ref()?;
        let sections = self.groups.iter().map(|group| LightboxGroup {
            title: group.title.clone(),
            items: group.items.clone(),
            waiting: group.waiting,
        });
        let pending = self.pending.iter().map(|title| LightboxGroup {
            title: title.clone(),
            items: Vec::new(),
            waiting: true,
        });
        Some(LightboxPlace {
            groups: sections.chain(pending).collect(),
            current: shown.picture.clone(),
            neighbors: shown.neighbors.clone(),
            shows_strip: self.shows_strip,
            discogs_line: self
                .keeps_discogs_line
                .then(|| LightboxDiscogsLine { page: shown.discogs_page.clone() }),
        })
    }

    /// A library release's gallery as core read it.
    pub(crate) fn release(gallery: BridgeReleaseGallery, strings: &Strings) -> Self {
        Self {
            groups: gallery
                .groups
                .into_iter()
                .map(|group| {
                    let source = source_label(&group.kind, strings);
                    GallerySection {
                        title: group.kind.title(strings).into_owned(),
                        items: group
                            .pictures
                            .into_iter()
                            .map(|picture| release_picture(picture, &source, strings))
                            .collect(),
                        count: group.count,
                        waiting: group.waiting,
                        discogs_page: group.discogs_page,
                    }
                })
                .collect(),
            pending: gallery.pending,
            catalog_linked: gallery.catalog_linked,
            waiting: gallery.waiting,
            shows_strip: gallery.shows_strip,
            keeps_discogs_line: gallery.keeps_discogs_line,
            shown: gallery.shown.map(|shown| GalleryShown {
                picture: release_picture(
                    shown.picture,
                    &source_label(&shown.group, strings),
                    strings,
                ),
                position: shown.position,
                total: shown.total,
                neighbors: neighbors(shown.neighbours),
                discogs_page: shown.discogs_page,
            }),
        }
    }

    /// An import candidate's gallery as core read it: a group for each catalog, then the
    /// folder's images and the embedded pictures.
    pub(crate) fn candidate(gallery: BridgeCoverGallery, strings: &Strings) -> Self {
        Self {
            groups: gallery
                .groups
                .into_iter()
                .map(|group| {
                    let title = group.kind.title(strings).into_owned();
                    GallerySection {
                        items: group
                            .pictures
                            .into_iter()
                            .map(|cover| candidate_picture(cover, &title, strings))
                            .collect(),
                        title,
                        count: group.count,
                        waiting: false,
                        discogs_page: group.discogs_page,
                    }
                })
                .collect(),
            pending: Vec::new(),
            catalog_linked: gallery.fetch != BridgeCoverFetch::Unlinked,
            waiting: false,
            shows_strip: gallery.shows_strip,
            keeps_discogs_line: gallery.keeps_discogs_line,
            shown: gallery.shown.map(|shown| GalleryShown {
                discogs_page: shown.picture.discogs_page.clone(),
                picture: candidate_picture(
                    shown.picture,
                    &source_label(&shown.group, strings),
                    strings,
                ),
                position: shown.position,
                total: shown.total,
                neighbors: neighbors(shown.neighbours),
            }),
        }
    }
}

/// The words for the source a picture comes from, which the preview says: the saved cover that
/// no listed picture matches comes from the library's own copy.
fn source_label(kind: &BridgeGalleryGroupKind, strings: &Strings) -> String {
    match kind {
        BridgeGalleryGroupKind::Cover => text!(strings, Localizable, "Library").into_owned(),
        kind => kind.title(strings).into_owned(),
    }
}

/// The name of an embedded picture, and the line that says how many audio files hold it.
fn embedded_words(
    picture_type: BridgeCoverImageType,
    file_count: u32,
    strings: &Strings,
) -> (String, String) {
    (
        picture_type.text(strings),
        text!(strings, Core, "core.cover.embedded.files", file_count).into_owned(),
    )
}

fn neighbors(around: Option<BridgeGalleryNeighbours>) -> Option<LightboxNeighbors<BridgeCoverKey>> {
    around.map(|around| LightboxNeighbors { previous: around.previous, next: around.next })
}

fn release_picture(
    picture: BridgeReleasePicture,
    source: &str,
    strings: &Strings,
) -> GalleryPicture {
    let mut count_line = None;
    let label = match picture.name {
        BridgePictureName::Cover => text!(strings, Localizable, "Picture").into_owned(),
        BridgePictureName::File { name } => name,
        BridgePictureName::Embedded { picture_type, file_count } => {
            let (label, line) = embedded_words(picture_type, file_count, strings);
            count_line = Some(line);
            label
        }
        BridgePictureName::Catalog { label } => label.text(strings),
    };
    GalleryPicture {
        id: picture.key,
        image: picture.image.into(),
        label,
        count_line,
        choice: picture.choice,
        source_label: source.to_owned(),
    }
}

fn candidate_picture(cover: BridgeGalleryCover, source: &str, strings: &Strings) -> GalleryPicture {
    let mut count_line = None;
    let label = match cover.label {
        BridgeCoverItemLabel::File { name } => name,
        BridgeCoverItemLabel::Embedded { picture_type, file_count } => {
            let (label, line) = embedded_words(picture_type, file_count, strings);
            count_line = Some(line);
            label
        }
        BridgeCoverItemLabel::Remote { label, .. } => label.text(strings),
    };
    GalleryPicture {
        id: cover.key,
        image: cover.image.into(),
        label,
        count_line,
        choice: cover.choice,
        source_label: source.to_owned(),
    }
}
