use std::sync::Arc;

use bae_gpui_bae_kit::{
    theme::GpuiThemeColor, BridgeCoverImageSource, BridgeImageRef, BridgeLibraryImageType,
    BridgeRemoteImageSet, ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_components::GpuiThumbnailStrip;
use bae_gpui_fake_core::{FakeImages, OwedAnswers, SettleStep};
use bae_gpui_services::lightbox_place::{LightboxGroup, LightboxItem};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use gpui::{
    div, AnyElement, AnyWindowHandle, App, Global, HeadlessAppContext, ParentElement, Styled,
    Window,
};

use crate::scenes::{board_picture_bytes, component, preview, ComponentDraw};

/// The preview's sample release.
const ALBUM: &str = "Low Tide Hours";
const GROUPS: [(&str, &[&str]); 4] = [
    ("Your files", &["front.jpg", "back.jpg", "booklet.jpg", "disc.jpg"]),
    ("Embedded", &["Front", "Back"]),
    ("Cover Art Archive", &["Front", "Back"]),
    ("Discogs", &["Front", "Back", "Booklet"]),
];
const CATALOGS: &[&str] = &["Discogs", "Cover Art Archive"];

/// One state of the preview. A picture is named `Source:name`.
#[derive(Clone, Copy)]
struct Shown {
    selected: &'static str,
    cover: &'static str,
    /// Sources whose pictures are still downloading.
    loading: &'static [&'static str],
    /// Sources whose picture list this device has not stored.
    unknown: &'static [&'static str],
}

const FIRST: Shown = Shown {
    selected: "Your files:front.jpg",
    cover: "Your files:front.jpg",
    loading: &[],
    unknown: &[],
};

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.thumbnail-strip.first", |w, cx| draw(FIRST, w, cx)),
    component("gpui.component.thumbnail-strip.spread-shown", |w, cx| {
        draw(Shown { selected: "Your files:booklet.jpg", ..FIRST }, w, cx)
    }),
    component("gpui.component.thumbnail-strip.cover-from-a-catalog", |w, cx| {
        let cover = "Cover Art Archive:Front";
        draw(Shown { selected: cover, cover, ..FIRST }, w, cx)
    }),
    component("gpui.component.thumbnail-strip.pictures-loading", |w, cx| {
        draw(Shown { selected: "Cover Art Archive:Front", loading: CATALOGS, ..FIRST }, w, cx)
    }),
    component("gpui.component.thumbnail-strip.no-stored-list", |w, cx| {
        draw(Shown { unknown: CATALOGS, ..FIRST }, w, cx)
    }),
];

/// The strip's pictures and the library that answers for them.
#[derive(Clone)]
struct Pictures {
    line: OwedAnswers,
    images: ImageStore<FakeImages>,
    groups: Vec<LightboxGroup<LightboxItem>>,
    /// The pictures the library has, which the capture waits for.
    stored: Vec<ImageContent>,
    /// The width each picture is asked at.
    pixels: u32,
}

impl Global for Pictures {}

/// Give the strip each picture the library has, then settle as any component.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.run_until_parked();
    let pictures = cx.update(|cx| cx.global::<Pictures>().clone());
    let requests: Vec<_> = pictures
        .stored
        .into_iter()
        .map(|picture| pictures.images.request(picture, pictures.pixels, ImageTurn::Visible))
        .collect();
    while pictures.line.settle_step(false, 0).map_err(std::io::Error::other)?
        == SettleStep::Delivered
    {
        cx.run_until_parked();
    }
    // The pictures decode on worker threads, which the app's executor waits for here.
    cx.allow_parking();
    for request in requests {
        cx.foreground_executor()
            .block_on(request.result())
            .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
    }
    component_settle(cx, window)
}

fn draw(shown: Shown, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let pictures = window.use_keyed_state("pictures", cx, |window, cx| {
        let pictures = pictures(shown, window.scale_factor(), cx.background_executor().clone());
        cx.set_global(pictures.clone());
        pictures
    });
    let pictures = pictures.read(cx);
    let strip = GpuiThumbnailStrip::new(
        pictures.groups.clone(),
        shown.selected.to_owned(),
        pictures.images.clone(),
        theme,
        |_, _, _| (),
        |_, _| (),
    )
    .element("strip", &look.strings(), window, cx);
    preview(div().w_full().bg(theme.color(GpuiThemeColor::BACKDROP)).child(strip))
}

fn pictures(shown: Shown, scale: f32, executor: gpui::BackgroundExecutor) -> Pictures {
    let line = OwedAnswers::default();
    // A picture still downloading is never answered.
    line.hold("fetch_remote_image_bytes");
    let fake = Arc::new(FakeImages::new(line.clone()));
    // The strip asks for each picture at twice its height.
    let pixels = ImageStore::<FakeImages>::pixel_width(112., scale);
    let mut stored_pictures = Vec::new();
    let groups = GROUPS
        .iter()
        .map(|(title, names)| {
            let unknown = shown.unknown.contains(title);
            let items = names
                .iter()
                .map(|name| (format!("{title}:{name}"), *name))
                .filter(|(id, _)| !unknown || id == shown.selected)
                .map(|(id, name)| {
                    let image = if shown.loading.contains(title) && id != shown.selected {
                        downloading(&id)
                    } else {
                        let image = stored(&id);
                        let asset = if id == shown.cover { ALBUM.to_owned() } else { scan(name) };
                        fake.answer_image(&image, pixels, Ok(Some(board_picture_bytes(&asset))));
                        stored_pictures.push(image.clone());
                        image
                    };
                    LightboxItem { id, label: name.to_owned(), image }
                })
                .collect();
            LightboxGroup { title: (*title).to_owned(), items, waiting: unknown }
        })
        .collect();
    let images = ImageStore::new(fake, executor);
    Pictures { line, images, groups, stored: stored_pictures, pixels }
}

/// The board picture that stands for a scan or a catalog's image named `name`.
fn scan(name: &str) -> String {
    let name = name.to_lowercase();
    let kind = ["booklet", "disc", "back"].into_iter().find(|kind| name.contains(kind));
    kind.map_or_else(|| ALBUM.to_owned(), |kind| format!("{ALBUM} {kind}"))
}

fn stored(id: &str) -> ImageContent {
    BridgeCoverImageSource::Library {
        image: BridgeImageRef {
            id: id.to_owned(),
            version: "1".to_owned(),
            image_type: BridgeLibraryImageType::Cover,
        },
    }
    .into()
}

fn downloading(id: &str) -> ImageContent {
    BridgeCoverImageSource::Remote {
        image: BridgeRemoteImageSet {
            url: format!("https://example.invalid/{id}"),
            downscaled: Vec::new(),
        },
    }
    .into()
}
