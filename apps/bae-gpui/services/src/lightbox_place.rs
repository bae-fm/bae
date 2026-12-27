use bae_gpui_bae_kit::strings::Strings;
use bae_gpui_bae_kit_services::ImageContent;
use url::Url;

/// An image the lightbox shows; the strip and the stage each draw it at their own size.
pub trait LightboxImage: Clone + PartialEq {
    type Id: Clone + PartialEq;

    fn id(&self) -> &Self::Id;
    fn label(&self) -> &str;
    fn image(&self) -> &ImageContent;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LightboxItem {
    pub id: String,
    pub label: String,
    pub image: ImageContent,
}

impl LightboxImage for LightboxItem {
    type Id = String;

    fn id(&self) -> &String {
        &self.id
    }

    fn label(&self) -> &str {
        &self.label
    }

    fn image(&self) -> &ImageContent {
        &self.image
    }
}

/// The images before and after the one a lightbox shows, wrapping around the ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LightboxNeighbors<Id> {
    pub previous: Id,
    pub next: Id,
}

/// The images of one source, which the strip lists under the source's name. A source is
/// `waiting` while the device has not stored its list: the strip shows its name with a spinner
/// after the images it has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LightboxGroup<Item> {
    pub title: String,
    pub items: Vec<Item>,
    pub waiting: bool,
}

/// The line for Discogs' data notice under the caption of a lightbox whose images include a
/// Discogs picture, which the lightbox keeps for each of them, so that the image keeps its size
/// and place as the person moves between them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LightboxDiscogsLine {
    /// The page the notice opens while the shown image is from Discogs; none while it is not,
    /// where the line is empty.
    pub page: Option<Url>,
}

/// Where a lightbox stands among its images: the sources its strip lists, the one image it
/// shows, and the ones before and after it, which a lone image lacks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LightboxPlace<Item: LightboxImage> {
    pub groups: Vec<LightboxGroup<Item>>,
    pub current: Item,
    pub neighbors: Option<LightboxNeighbors<Item::Id>>,
    pub shows_strip: bool,
    /// None when no image is from Discogs.
    pub discogs_line: Option<LightboxDiscogsLine>,
}

impl<Item: LightboxImage> LightboxPlace<Item> {
    /// A place whose images are all of one source, which the strip names *Images*.
    pub fn of_images(
        items: Vec<Item>,
        current: Item,
        neighbors: Option<LightboxNeighbors<Item::Id>>,
        strings: &Strings,
    ) -> Self {
        let title = bae_gpui_bae_kit::text!(strings, Localizable, "Images").into_owned();
        let shows_strip = neighbors.is_some();
        Self {
            groups: vec![LightboxGroup { title, items, waiting: false }],
            current,
            neighbors,
            shows_strip,
            discogs_line: None,
        }
    }
}
