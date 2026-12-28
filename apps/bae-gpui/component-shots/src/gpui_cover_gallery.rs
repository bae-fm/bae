//! The cover gallery, over the sample release whose pictures the board lists.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeError, BridgeErrorCategory, BridgeLookupFailure,
    BridgeReleaseGallery, BridgeReleaseGalleryRequest,
};
use bae_gpui_bae_kit_services::ImportAnswer;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeDetailAnswers, FakePictureText, OwedAnswers};
use bae_gpui_fixtures::release_gallery::{
    release_gallery, GallerySample, SampleCatalogs, SampleCover,
};
use bae_gpui_import_confirmation::{
    CoverActions, CoverPickerState, CoverServices, FindRelease, GpuiCoverGallery, GpuiCoverPreview,
    GpuiCoverTile,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    cover_gallery_state::{CoverGalleryOwner, CoverGalleryState},
    ui_store::UiStore,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    div, px, AnyElement, AnyWindowHandle, App, AppContext, Entity, Global, HeadlessAppContext,
    IntoElement, ListOffset, ListState, ParentElement, Pixels, Styled, WeakEntity, Window,
};

use crate::{
    gpui_cover_tile::{self, Pictures},
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 10] = [
    component("gpui.component.cover-gallery.resting", |w, cx| draw(Sample::default(), w, cx)),
    component("gpui.component.cover-gallery.embedded-stuck", |w, cx| {
        draw(Sample { stuck: Some(4), ..Sample::default() }, w, cx)
    }),
    component("gpui.component.cover-gallery.discogs-stuck", |w, cx| {
        draw(Sample { stuck: Some(13), height: px(500.), ..Sample::default() }, w, cx)
    }),
    component("gpui.component.cover-gallery.cover-from-a-catalog", |w, cx| {
        draw(
            Sample::of(GallerySample { cover: SampleCover::Catalog, ..GallerySample::default() }),
            w,
            cx,
        )
    }),
    component("gpui.component.cover-gallery.cover-no-listed-picture-matches", |w, cx| {
        draw(
            Sample::of(GallerySample { cover: SampleCover::Orphan, ..GallerySample::default() }),
            w,
            cx,
        )
    }),
    component("gpui.component.cover-gallery.no-embedded-pictures", |w, cx| {
        draw(Sample::of(GallerySample { embedded: false, ..GallerySample::default() }), w, cx)
    }),
    component("gpui.component.cover-gallery.fetching", |w, cx| {
        draw(Sample::catalogs(SampleCatalogs::Awaited), w, cx)
    }),
    component("gpui.component.cover-gallery.waiting-catalog", |w, cx| {
        draw(Sample::catalogs(SampleCatalogs::Waiting), w, cx)
    }),
    component("gpui.component.cover-gallery.fetch-failed", |w, cx| {
        draw(Sample { height: px(900.), ..Sample::catalogs(SampleCatalogs::Failed) }, w, cx)
    }),
    component("gpui.component.cover-gallery.no-linked-release", |w, cx| {
        draw(Sample::catalogs(SampleCatalogs::Unlinked), w, cx)
    }),
];

/// One state of the preview's release.
#[derive(Clone, Copy)]
struct Sample {
    release: GallerySample,
    height: Pixels,
    /// The row of the heading the list is scrolled to, drawn stuck at the top.
    stuck: Option<usize>,
}

impl Default for Sample {
    fn default() -> Self {
        Self { release: GallerySample::default(), height: px(820.), stuck: None }
    }
}

impl Sample {
    fn of(release: GallerySample) -> Self {
        Self { release, ..Self::default() }
    }

    fn catalogs(catalogs: SampleCatalogs) -> Self {
        Self::of(GallerySample { catalogs, ..GallerySample::default() })
    }
}

/// The list the scene's gallery scrolls, and where its settle scrolls it.
#[derive(Clone)]
struct Scroll {
    list: ListState,
    stuck: Option<usize>,
}

impl Global for Scroll {}

/// Settle the pictures, then scroll the scene that shows a stuck heading.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    gpui_cover_tile::settle(cx, window)?;
    let scroll = cx.update(|cx| cx.global::<Scroll>().clone());
    let Some(row) = scroll.stuck else { return Ok(()) };
    // A tile's row depends on the shapes of the pictures before it, which arrive as their tiles
    // come into view: walk down the sections so that they have arrived before `row` is named.
    for _ in 0..8 {
        scroll.list.scroll_by(px(300.));
        cx.update_window(window, |_, window, _| window.refresh())?;
        gpui_cover_tile::settle(cx, window)?;
    }
    // Half a tile past the heading's place, as the board scrolls.
    scroll.list.scroll_to(ListOffset { item_ix: row, offset_in_item: px(56.) });
    cx.update_window(window, |_, window, _| window.refresh())?;
    gpui_cover_tile::settle(cx, window)
}

/// The lookup of the catalogs' pictures, in the state the sample shows.
fn lookup(catalogs: SampleCatalogs) -> ImportAnswer<()> {
    match catalogs {
        SampleCatalogs::Awaited | SampleCatalogs::Waiting => Box::pin(std::future::pending()),
        SampleCatalogs::Failed => Box::pin(async {
            let unreached = BridgeErrorCategory::CatalogLookupFailed {
                catalog: "Discogs".into(),
                failure: BridgeLookupFailure::Network,
            };
            Err(BridgeError::diagnostic(unreached, "offline"))
        }),
        SampleCatalogs::Listed | SampleCatalogs::Unstored | SampleCatalogs::Unlinked => {
            Box::pin(async { Ok(()) })
        }
    }
}

/// A gallery over a fake library in the state `sample`, whose answers the capture hands on.
fn staged(
    sample: Sample,
    window: &mut Window,
    cx: &mut App,
) -> Entity<GpuiCoverGallery<bae_gpui_fake_core::FakeImages>> {
    let look = BaeShotLook::COMPONENT;
    let fixed = look.theme();
    let pictures = Pictures::install(cx);
    let (gallery, art) = release_gallery(sample.release);
    let tile = GpuiCoverTile::artwork(fixed, px(1000.));
    let large = GpuiCoverPreview::artwork(fixed, px(400.));
    for (image, name) in art {
        let content = image.into();
        pictures.answer(&content, name, tile, window);
        pictures.answer(&content, name, large, window);
    }
    let reads = Rc::new(FakeDetailAnswers::<_, BridgeReleaseGallery>::default());
    let line: OwedAnswers = pictures.line.clone();
    let owner = CoverGalleryOwner::Release {
        id: "release".into(),
        open: Rc::new({
            let (reads, line) = (reads.clone(), line.clone());
            move |request| reads.open(&line, "subscribe_release_gallery", request)
        }),
    };
    let strings = cx.new(|_| look.strings());
    let catalogs = sample.release.catalogs;
    let covers = cx.new(|cx| {
        CoverGalleryState::new(
            owner,
            None,
            move || lookup(catalogs),
            strings.clone(),
            UnansweredCount::default(),
            |error| unreachable!("a shot cancelled no read: {error}"),
            |bug| unreachable!("a shot fails no read with an internal error: {bug}"),
            cx,
        )
    });
    reads.answer(
        BridgeReleaseGalleryRequest { release_id: "release".into(), focus: None },
        Some(gallery),
    );
    let theme = GpuiWindowTheme::fixed(fixed, cx);
    let alert = cx.new(AppErrorAlert::new);
    let services = CoverServices::new(
        pictures.images(),
        cx.new(|cx| UiStore::new(alert, cx)),
        strings.clone(),
        theme,
        UnansweredCount::default(),
        Rc::new(|error| unreachable!("a shot cancelled no read: {error}")),
        Arc::new(FakePictureText::default()),
        Rc::new(|bug| unreachable!("a shot opens no lightbox: {bug}")),
        Rc::new(|url, _, _| unreachable!("a shot opens no page: {url}")),
    );
    let picker = cx.new(|_| CoverPickerState::new(UnansweredCount::default(), strings));
    let list = GpuiCoverGallery::<bae_gpui_fake_core::FakeImages>::sections_list();
    cx.set_global(Scroll { list: list.clone(), stuck: sample.stuck });
    let actions = CoverActions {
        save: Rc::new(|_, _, _| unreachable!("a shot saves nothing")),
        find_release: Some(FindRelease { find: Rc::new(|_, _| {}), held: None }),
        done: Rc::new(|_, _| {}),
    };
    // No shot presses a failure's Details.
    let stack = WeakEntity::new_invalid();
    cx.new(|cx| GpuiCoverGallery::new(services, stack, covers, picker, actions, list, cx))
}

fn draw(sample: Sample, window: &mut Window, cx: &mut App) -> AnyElement {
    let view = window
        .use_keyed_state("cover-gallery", cx, |window, cx| staged(sample, window, cx))
        .read(cx)
        .clone();
    let theme = BaeShotLook::COMPONENT.theme();
    preview(
        div()
            .w_full()
            .h(sample.height)
            .bg(theme.surfaces().elevated)
            .text_color(theme.color(bae_gpui_bae_kit::theme::GpuiThemeColor::TEXT_PRIMARY))
            .child(view)
            .into_any_element(),
    )
}
