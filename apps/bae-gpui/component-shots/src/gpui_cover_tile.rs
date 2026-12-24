//! The cover gallery's tiles, and the sample pictures the gallery and its preview draw too.

use std::rc::Rc;

use std::sync::Arc;

use bae_gpui_bae_kit::{
    theme::GpuiThemeColor, BridgeCoverImageSource, BridgeGallerySource, BridgeImageRef,
    BridgeLibraryImageType, ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_components::Artwork;
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use bae_gpui_import_confirmation::GpuiCoverTile;
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use bae_gpui_test_support::Settling;
use gpui::{
    div, px, AnyElement, AnyWindowHandle, App, Entity, Global, HeadlessAppContext, IntoElement,
    ParentElement, Styled, Window,
};

use crate::scenes::{board_picture_bytes, component, preview, ComponentDraw};

/// The sample album, whose cover the board's saved picture is.
pub(super) const ALBUM: &str = "Low Tide Hours";

pub(super) const SCENES: [Scene<ComponentDraw>; 7] = [
    component("gpui.component.cover-tile.resting", |w, cx| draw(Row::default(), w, cx)),
    component("gpui.component.cover-tile.selected", |w, cx| {
        draw(Row { selected: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.cover-tile.booklet-spread", |w, cx| {
        draw(Row { picture: "Low Tide Hours booklet", ..Row::default() }, w, cx)
    }),
    component("gpui.component.cover-tile.cover-chip", |w, cx| {
        draw(Row { cover: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.cover-tile.second-line", |w, cx| {
        draw(Row { detail: Some("8 files"), ..Row::default() }, w, cx)
    }),
    component("gpui.component.cover-tile.long-name", |w, cx| {
        draw(Row { name: LONG, ..Row::default() }, w, cx)
    }),
    component("gpui.component.cover-tile.long-name-with-chip", |w, cx| {
        draw(Row { name: LONG, cover: true, ..Row::default() }, w, cx)
    }),
];

const LONG: &str = "cover-front-scan-600dpi.jpg";

#[derive(Clone, Copy)]
struct Row {
    name: &'static str,
    picture: &'static str,
    detail: Option<&'static str>,
    cover: bool,
    selected: bool,
}

impl Default for Row {
    fn default() -> Self {
        Self { name: "front.jpg", picture: ALBUM, detail: None, cover: false, selected: false }
    }
}

/// The pictures a shot asks its fake library for, and the answers it hands on.
#[derive(Clone)]
pub(super) struct Pictures {
    pub line: OwedAnswers,
    images: ImageStore<FakeImages>,
    core: Arc<FakeImages>,
}

impl Global for Pictures {}

impl Pictures {
    /// A fake library's pictures, which [`settle`] waits for.
    pub(crate) fn install(cx: &mut App) -> Self {
        let line = OwedAnswers::default();
        let core = Arc::new(FakeImages::new(line.clone()));
        let images = ImageStore::new(core.clone(), cx.background_executor().clone());
        let pictures = Self { line, images, core };
        cx.set_global(pictures.clone());
        pictures
    }

    /// The store a scene's component reads its pictures from.
    pub(super) fn images(&self) -> ImageStore<FakeImages> {
        self.images.clone()
    }

    /// Answer `content`, drawn as `art` draws it, with the board's picture `name`.
    pub(crate) fn answer(&self, content: &ImageContent, name: &str, art: Artwork, window: &Window) {
        let pixels =
            ImageStore::<FakeImages>::pixel_width(art.decode_side().into(), window.scale_factor());
        let answer = Ok(Some(board_picture_bytes(name)));
        self.core.answer_image(content, pixels, art.picture_fit(), answer);
    }
}

/// The picture of the release file `id`.
pub(super) fn release_file(id: &str) -> BridgeCoverImageSource {
    BridgeCoverImageSource::ReleaseImage {
        release_id: "release".into(),
        source: BridgeGallerySource::ReleaseFile { file_id: id.into() },
    }
}

/// The library's own copy of the release's cover.
pub(super) fn saved_picture() -> BridgeCoverImageSource {
    BridgeCoverImageSource::ReleaseImage {
        release_id: "release".into(),
        source: BridgeGallerySource::Cover {
            image: BridgeImageRef {
                id: "release".into(),
                version: "1".into(),
                image_type: BridgeLibraryImageType::Cover,
            },
        },
    }
}

/// Answer each read a scene asked and decode its pictures, then settle as any component.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.run_until_parked();
    let pictures = cx.update(|cx| cx.global::<Pictures>().clone());
    let settling = cx.update(|cx| Settling::install(cx, pictures.line.clone()));
    settling
        .wait_for_shot(cx, None, |_| pictures.images.unanswered_images())
        .map_err(std::io::Error::other)?;
    component_settle(cx, window)
}

fn draw(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let strings = look.strings();
    let staged: Entity<Pictures> = window.use_keyed_state("cover-tile", cx, |window, cx| {
        let pictures = Pictures::install(cx);
        let art = GpuiCoverTile::artwork(theme, px(1000.));
        pictures.answer(&release_file("front").into(), row.picture, art, window);
        pictures
    });
    let images = staged.read(cx).images.clone();
    // The sample booklet is a spread, twice as wide as a front cover.
    let width = if row.picture.ends_with("booklet") { px(224.) } else { px(112.) };
    let picture = GpuiCoverTile::artwork(theme, width).load(
        "cover-picture",
        Some(release_file("front").into()),
        ImageTurn::Visible,
        &images,
        &strings,
        window,
        cx,
    );
    let focus = cx.focus_handle();
    let tile = GpuiCoverTile {
        name: row.name.into(),
        count_line: row.detail.map(Into::into),
        cover: row.cover,
        selected: row.selected,
        width,
        open: Rc::new(|_, _| {}),
        theme,
    }
    .element("cover-tile", &focus, true, picture, |_, _| {}, &strings, cx);
    preview(
        div().text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY)).child(tile).into_any_element(),
    )
}
