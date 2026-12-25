//! The pictures among a folder's or a release's files, in a wrapping row under their own ruled
//! heading. A click opens a picture, and a drag carries its file's id.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, ThemeRadius, ThemeSpace},
    BridgeCoverImageSource, BridgeCoverKey, BridgeMappingImage, BridgeReleaseImage, ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, ImageStore};
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control},
    focus::kept_focus,
    view_work_counter::ViewWorkCounter,
    WindowAction,
};
use bae_gpui_components::{Artwork, ArtworkMask, PictureTile};
use gpui::{
    div, px, AnyElement, App, AppContext, Context, ElementId, Entity, InteractiveElement,
    IntoElement, ParentElement, Pixels, Render, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window,
};

use crate::{form_heading::GpuiFormHeading, import_mapping_actions::OpenFile};

const TILE: Pixels = px(128.);
const HOVER_RING: Pixels = px(2.);

/// Opens a library release's picture in the Change cover picker, at what names it there.
pub type OpenCover = Rc<dyn Fn(BridgeCoverKey, &mut Window, &mut App)>;

/// The pictures a list shows, and what a click on one does.
#[derive(Clone)]
pub enum ImportImageList {
    /// A folder's pictures, at the versions the scan read. A click names one by its file id.
    Folder { key: Vec<u8>, images: Rc<[BridgeMappingImage]>, open: OpenFile },
    /// The pictures among a library release's files.
    Release { release_id: String, images: Rc<[BridgeReleaseImage]>, open: OpenCover },
}

/// Whose pictures a list shows.
#[derive(Clone, PartialEq, Eq)]
pub enum PictureOrigin {
    /// The folder of the candidate with this key.
    Folder(Vec<u8>),
    /// The library release with this id.
    Release(String),
}

/// What a drag of a picture carries to the cover well.
pub struct PictureDrag {
    pub origin: PictureOrigin,
    pub file_id: String,
}

#[derive(IntoElement)]
pub struct GpuiImportImages<H: ImageCore> {
    list: ImportImageList,
    images: ImageStore<H>,
    strings: Entity<Strings>,
    theme: GpuiTheme,
}

/// One picture of a list.
struct Picture {
    file_id: String,
    name: SharedString,
    source: BridgeCoverImageSource,
    open: WindowAction,
}

impl ImportImageList {
    /// Whether the list has no picture, so no section is drawn for it.
    pub(crate) fn is_empty(&self) -> bool {
        match self {
            Self::Folder { images, .. } => images.is_empty(),
            Self::Release { images, .. } => images.is_empty(),
        }
    }

    fn origin(&self) -> PictureOrigin {
        match self {
            Self::Folder { key, .. } => PictureOrigin::Folder(key.clone()),
            Self::Release { release_id, .. } => PictureOrigin::Release(release_id.clone()),
        }
    }

    fn pictures(&self) -> Vec<Picture> {
        match self {
            Self::Folder { images, open, .. } => images
                .iter()
                .map(|image| {
                    let (open, file_id) = (open.clone(), image.file_id.clone());
                    Picture {
                        file_id: image.file_id.clone(),
                        name: image.name.clone().into(),
                        source: BridgeCoverImageSource::Local { file: image.file.clone() },
                        open: Rc::new(move |window, cx| open(file_id.clone(), window, cx)),
                    }
                })
                .collect(),
            Self::Release { release_id, images, open } => images
                .iter()
                .map(|image| {
                    let (open, key) = (open.clone(), image.key.clone());
                    Picture {
                        file_id: image.file_id.clone(),
                        name: image.name.clone().into(),
                        source: BridgeCoverImageSource::ReleaseImage {
                            release_id: release_id.clone(),
                            source: image.source.clone(),
                        },
                        open: Rc::new(move |window, cx| open(key.clone(), window, cx)),
                    }
                })
                .collect(),
        }
    }
}

impl<H: ImageCore> RenderOnce for GpuiImportImages<H> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let title = text!(self.strings.read(cx), Localizable, "Images").into_owned();
        let heading = GpuiFormHeading { title: title.into(), theme: self.theme };
        let direction = TextDirection::translated(self.strings.read(cx));
        let origin = self.list.origin();
        let tiles: Vec<AnyElement> = self
            .list
            .pictures()
            .into_iter()
            .map(|picture| self.tile(picture, origin.clone(), window, cx))
            .collect();
        let row = direction.row(div()).flex_wrap().items_start().gap(ThemeSpace::RELATED);
        div()
            .flex()
            .flex_col()
            .w_full()
            .gap(ThemeSpace::RELATED)
            .child(heading)
            .child(row.children(tiles))
    }
}

impl<H: ImageCore> GpuiImportImages<H> {
    pub fn new(
        list: ImportImageList,
        images: ImageStore<H>,
        strings: Entity<Strings>,
        theme: GpuiTheme,
    ) -> Self {
        Self { list, images, strings, theme }
    }

    fn tile(
        &self,
        picture: Picture,
        origin: PictureOrigin,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Picture { file_id, name, source, open } = picture;
        let id = |part: &str| {
            ElementId::from(SharedString::from(format!("import-image-{part}-{file_id}")))
        };
        let artwork = Artwork {
            mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
            ..Artwork::square(TILE, self.theme)
        };
        let face =
            load(artwork, id("face"), source.clone(), &self.images, &self.strings, window, cx);
        let focus = kept_focus(id("button"), window, cx);
        let button = PictureTile { artwork, chip: None }.button(
            Control::new(id("button"), name.clone(), &focus),
            move |_| face,
            move |window, cx| open(window, cx),
            self.strings.read(cx),
            cx,
        );
        let group = SharedString::from(format!("import-image-{file_id}"));
        let ring = div()
            .absolute()
            .inset_0()
            .rounded(ThemeRadius::ARTWORK)
            .border(HOVER_RING)
            .border_color(self.theme.accent())
            .invisible()
            .group_hover(group.clone(), |ring| ring.visible());
        let (images, strings) = (self.images.clone(), self.strings.clone());
        div()
            .id(id("drag"))
            .group(group)
            .relative()
            .child(button)
            .child(ring)
            .tooltip(help_tip(name, self.theme))
            .on_drag(PictureDrag { origin, file_id }, move |drag, _, _, cx| {
                let preview = DragPreview {
                    artwork,
                    id: SharedString::from(format!("import-image-drag-{}", drag.file_id)).into(),
                    source: source.clone(),
                    images: images.clone(),
                    strings: strings.clone(),
                };
                cx.new(|_| preview)
            })
            .into_any_element()
    }
}

fn load<H: ImageCore>(
    artwork: Artwork,
    id: ElementId,
    source: BridgeCoverImageSource,
    images: &ImageStore<H>,
    strings: &Entity<Strings>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let source = ImageContent::from(source);
    strings.update(cx, |strings, cx| {
        artwork.load(id, Some(source), ImageTurn::Visible, images, strings, window, cx)
    })
}

/// The picture that follows the pointer while it is dragged.
struct DragPreview<H: ImageCore> {
    artwork: Artwork,
    id: ElementId,
    source: BridgeCoverImageSource,
    images: ImageStore<H>,
    strings: Entity<Strings>,
}

impl<H: ImageCore> Render for DragPreview<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let (id, source) = (self.id.clone(), self.source.clone());
        load(self.artwork, id, source, &self.images, &self.strings, window, cx)
    }
}
