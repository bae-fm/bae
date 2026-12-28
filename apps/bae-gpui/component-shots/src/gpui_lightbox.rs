use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    strings::Strings, BridgeError, BridgeErrorCategory, BridgePictureFit, BridgePictureTurn,
    ShareChange,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_bae_kit_views::focus::kept_focus;
use bae_gpui_components::GpuiLightbox;
use bae_gpui_fake_core::{FakeImages, FakePictureText, SettleStep};
use bae_gpui_services::lightbox_place::{
    LightboxDiscogsLine, LightboxItem, LightboxNeighbors, LightboxPlace,
};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use gpui::{
    div, px, AnyElement, AnyWindowHandle, App, Global, HeadlessAppContext, IntoElement,
    ParentElement, Pixels, Styled, Window,
};

use crate::{
    gallery_pictures::{gallery, picture_bytes, Gallery, Shown},
    scenes::{component, preview, ComponentDraw},
};

/// The area each of the preview's lightboxes fills.
const WIDTH: Pixels = px(800.);
const HEIGHT: Pixels = px(640.);

type Sources = &'static [(&'static str, &'static [&'static str])];

/// The release's own four files.
const FILES: (&str, &[&str]) =
    ("Your files", &["cover.jpg", "back.jpg", "disc.jpg", "booklet.jpg"]);
const CATALOGS: &[&str] = &["Discogs", "Cover Art Archive"];

/// What the stage has of the shown picture.
#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Picture,
    Loading,
    /// Loading a picture two fifths of which the library has read.
    LoadingShareKnown,
    Failed,
    /// A failure with core's error behind it.
    FailedWithDetails,
}

/// One state of the preview.
#[derive(Clone, Copy)]
struct State {
    sources: Sources,
    shown: Shown,
    stage: Stage,
}

const RESTING: State = State {
    sources: &[FILES],
    shown: Shown {
        selected: "Your files:cover.jpg",
        cover: "Your files:cover.jpg",
        loading: &[],
        unknown: &[],
    },
    stage: Stage::Picture,
};

const fn selected(state: State, selected: &'static str) -> State {
    State { shown: Shown { selected, ..state.shown }, ..state }
}

/// A release whose cover is the catalog's, with `sources` besides its files.
const fn from_a_catalog(sources: Sources) -> State {
    let cover = "Cover Art Archive:Front";
    State {
        sources,
        shown: Shown { selected: cover, cover, loading: &[], unknown: &[] },
        stage: Stage::Picture,
    }
}

pub(super) const SCENES: [Scene<ComponentDraw>; 11] = [
    component("gpui.component.lightbox.resting", |w, cx| draw(RESTING, w, cx)),
    component("gpui.component.lightbox.spread-shown", |w, cx| {
        draw(selected(RESTING, "Your files:booklet.jpg"), w, cx)
    }),
    component("gpui.component.lightbox.catalog-cover-catalogs-loading", |w, cx| {
        let state = from_a_catalog(&[
            FILES,
            ("Cover Art Archive", &["Front"]),
            ("Discogs", &["Front", "Back"]),
        ]);
        draw(State { shown: Shown { loading: CATALOGS, ..state.shown }, ..state }, w, cx)
    }),
    component("gpui.component.lightbox.embedded-cover-no-stored-list", |w, cx| {
        let cover = "Embedded:Front";
        let sources: Sources =
            &[FILES, ("Embedded", &["Front"]), ("Cover Art Archive", &[]), ("Discogs", &[])];
        let shown = Shown { selected: cover, cover, loading: &[], unknown: CATALOGS };
        draw(State { sources, shown, stage: Stage::Picture }, w, cx)
    }),
    component("gpui.component.lightbox.catalog-cover-no-stored-list", |w, cx| {
        let state = from_a_catalog(&[FILES, ("Cover Art Archive", &["Front"]), ("Discogs", &[])]);
        draw(State { shown: Shown { unknown: CATALOGS, ..state.shown }, ..state }, w, cx)
    }),
    component("gpui.component.lightbox.loading", |w, cx| {
        draw(State { stage: Stage::Loading, ..RESTING }, w, cx)
    }),
    component("gpui.component.lightbox.loading-share-known", |w, cx| {
        draw(State { stage: Stage::LoadingShareKnown, ..RESTING }, w, cx)
    }),
    component("gpui.component.lightbox.failed", |w, cx| {
        draw(State { stage: Stage::Failed, ..RESTING }, w, cx)
    }),
    component("gpui.component.lightbox.failed-details", |w, cx| {
        draw(State { stage: Stage::FailedWithDetails, ..RESTING }, w, cx)
    }),
    component("gpui.component.lightbox.one-image", |w, cx| {
        draw(State { sources: &[("Your files", &["cover.jpg"])], ..RESTING }, w, cx)
    }),
    component("gpui.component.lightbox.folder", |w, cx| {
        let cover = "Images:cover.jpg";
        let sources: Sources = &[("Images", FILES.1)];
        let shown = Shown { selected: cover, cover, loading: &[], unknown: &[] };
        draw(State { sources, shown, stage: Stage::Picture }, w, cx)
    }),
];

#[derive(Clone)]
struct Capture {
    gallery: Gallery,
    state: State,
    /// The width the stage asks for the shown picture at.
    stage_pixels: u32,
}

impl Global for Capture {}

/// Set once the strip's thumbnails are decoded, so that the lightbox draws them at once.
struct Thumbnails;

impl Global for Thumbnails {}

impl Capture {
    fn current(&self) -> LightboxItem {
        let selected = self.state.shown.selected;
        let listed = self.gallery.groups.iter().flat_map(|group| &group.items);
        listed
            .clone()
            .find(|item| item.id == selected)
            .expect("the state lists its picture")
            .clone()
    }

    fn place(&self) -> LightboxPlace<LightboxItem> {
        let items: Vec<_> =
            self.gallery.groups.iter().flat_map(|group| &group.items).cloned().collect();
        let current = self.current();
        let count = items.len();
        let at = items.iter().position(|item| item.id == current.id).expect("a listed picture");
        let neighbors = (count > 1).then(|| LightboxNeighbors {
            previous: items[(at + count - 1) % count].id.clone(),
            next: items[(at + 1) % count].id.clone(),
        });
        let shows_strip = neighbors.is_some();
        let discogs = self.gallery.groups.iter().find(|group| group.title == "Discogs");
        let discogs_line = discogs.filter(|group| !group.items.is_empty()).map(|group| {
            let shown = group.items.iter().any(|item| item.id == current.id);
            let page = || "https://www.discogs.com/release/1".parse().expect("an address");
            LightboxDiscogsLine { page: shown.then(page) }
        });
        LightboxPlace {
            groups: self.gallery.groups.clone(),
            current,
            neighbors,
            shows_strip,
            discogs_line,
        }
    }
}

/// Give the strip its thumbnails, then the stage its answer, and settle as any component.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.run_until_parked();
    let capture = cx.update(|cx| cx.global::<Capture>().clone());
    capture.gallery.deliver_thumbnails(cx)?;
    let waits = matches!(capture.state.stage, Stage::Loading | Stage::LoadingShareKnown);
    if waits {
        capture.gallery.line.hold("fetch_library_image_bytes");
    }
    cx.update_window(window, |_, window, cx| {
        cx.set_global(Thumbnails);
        window.refresh();
        window.draw(cx).clear(cx);
    })?;
    cx.run_until_parked();
    if !waits {
        // Joins the stage's request, to wait for its answer.
        let picture: ImageContent = capture.current().image;
        let request = capture.gallery.images().request(
            picture,
            capture.stage_pixels,
            BridgePictureFit::Contain,
            BridgePictureTurn::Focused,
        );
        capture.gallery.deliver(cx)?;
        // A failed state's answer is the failure the stage shows.
        let _answer = cx.foreground_executor().block_on(request.result());
        cx.run_until_parked();
    }
    if capture.state.stage == Stage::LoadingShareKnown {
        // The stage follows the read once it has asked for the picture.
        component_settle(cx, window)?;
        let share = ShareChange { key: Vec::new(), value: Some(0.4) };
        capture.gallery.fake.read_shares().owe(Ok(vec![share]));
        cx.run_until_parked();
        let line = capture.gallery.line.clone();
        while line.settle_step(0).map_err(std::io::Error::other)? == SettleStep::Delivered {
            cx.run_until_parked();
        }
    }
    component_settle(cx, window)
}

fn draw(state: State, window: &mut Window, cx: &mut App) -> AnyElement {
    let capture = window.use_keyed_state("capture", cx, |window, cx| {
        let scale = window.scale_factor();
        let executor = cx.background_executor().clone();
        let gallery = gallery(state.sources, state.shown, scale, executor);
        let stage_pixels = ImageStore::<FakeImages>::pixel_width(WIDTH.into(), scale);
        let capture = Capture { gallery, state, stage_pixels };
        answer_stage(&capture);
        cx.set_global(capture.clone());
        capture
    });
    if !cx.has_global::<Thumbnails>() {
        return preview(div());
    }
    let capture = capture.read(cx).clone();
    let strings =
        window.use_keyed_state("strings", cx, |_, _| -> Strings { BaeShotLook::strings() });
    let focus = kept_focus("focus", window, cx);
    let lightbox = GpuiLightbox::new(
        capture.place(),
        capture.gallery.images(),
        strings,
        BaeShotLook::theme(),
        focus,
        |_, _, _| (),
        |_, _| (),
        |_, _, _, _| (),
        |bug| panic!("{bug}"),
        Arc::new(FakePictureText::default()),
        Rc::new(|_, _, _| ()),
    )
    .element("lightbox", window, cx);
    preview(div().relative().flex_none().w(WIDTH).h(HEIGHT).child(lightbox).into_any_element())
}

/// What the library answers for the shown picture at the stage's width.
fn answer_stage(capture: &Capture) {
    let current = capture.current();
    let answer = match capture.state.stage {
        Stage::Picture => Ok(Some(picture_bytes(capture.state.shown, &current.id, &current.label))),
        // Held, so never handed on.
        Stage::Loading | Stage::LoadingShareKnown => return,
        Stage::Failed => Ok(None),
        Stage::FailedWithDetails => {
            Err(BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "database is locked"))
        }
    };
    capture.gallery.fake.answer_image(
        &current.image,
        capture.stage_pixels,
        BridgePictureFit::Contain,
        answer,
    );
}
