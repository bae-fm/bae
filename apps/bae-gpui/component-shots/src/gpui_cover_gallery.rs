//! The cover gallery, over the sample release whose pictures the board lists.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeCatalog, BridgeCoverChoice, BridgeCoverImageSource,
    BridgeCoverImageType, BridgeCoverKey, BridgeCoverLabel, BridgeCoverSelection, BridgeError,
    BridgeErrorCategory, BridgeGalleryGroupKind, BridgeGalleryNeighbours, BridgeGallerySource,
    BridgeLookupFailure, BridgePictureName, BridgeReleaseGallery, BridgeReleaseGalleryRequest,
    BridgeReleasePicture, BridgeReleasePictureGroup, BridgeReleaseShown,
    BridgeRemoteCoverSelection, BridgeRemoteImageSet,
};
use bae_gpui_bae_kit_services::ImportAnswer;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeDetailAnswers, FakePictureText, OwedAnswers};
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
    gpui_cover_tile::{self, release_file, saved_picture, Pictures, ALBUM},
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
        draw(Sample { cover: Cover::Catalog, ..Sample::default() }, w, cx)
    }),
    component("gpui.component.cover-gallery.cover-no-listed-picture-matches", |w, cx| {
        draw(Sample { cover: Cover::Orphan, ..Sample::default() }, w, cx)
    }),
    component("gpui.component.cover-gallery.no-embedded-pictures", |w, cx| {
        draw(Sample { embedded: false, ..Sample::default() }, w, cx)
    }),
    component("gpui.component.cover-gallery.fetching", |w, cx| {
        draw(Sample { catalogs: Catalogs::Awaited, ..Sample::default() }, w, cx)
    }),
    component("gpui.component.cover-gallery.waiting-catalog", |w, cx| {
        draw(Sample { catalogs: Catalogs::Waiting, ..Sample::default() }, w, cx)
    }),
    component("gpui.component.cover-gallery.fetch-failed", |w, cx| {
        draw(Sample { catalogs: Catalogs::Failed, height: px(900.), ..Sample::default() }, w, cx)
    }),
    component("gpui.component.cover-gallery.no-linked-release", |w, cx| {
        draw(Sample { catalogs: Catalogs::Unlinked, ..Sample::default() }, w, cx)
    }),
];

/// One state of the preview's release.
#[derive(Clone, Copy)]
struct Sample {
    cover: Cover,
    embedded: bool,
    catalogs: Catalogs,
    height: Pixels,
    /// The row of the heading the list is scrolled to, drawn stuck at the top.
    stuck: Option<usize>,
}

impl Default for Sample {
    fn default() -> Self {
        Self {
            cover: Cover::File,
            embedded: true,
            catalogs: Catalogs::Listed,
            height: px(820.),
            stuck: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Cover {
    File,
    Catalog,
    Orphan,
}

#[derive(Clone, Copy, PartialEq)]
enum Catalogs {
    Listed,
    /// The lookup runs, with no catalog's list yet.
    Awaited,
    /// Discogs's list is still to arrive.
    Waiting,
    Failed,
    Unlinked,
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

/// The pictures of a group, each with what the board's picture of it is named.
fn pictures(
    sample: Sample,
) -> Vec<(BridgeGalleryGroupKind, Vec<(BridgeReleasePicture, &'static str)>)> {
    let picture = |key, image, name, choice| BridgeReleasePicture { key, image, name, choice };
    let mut groups = Vec::new();
    if sample.cover == Cover::Orphan {
        let name = BridgePictureName::Cover;
        let saved = picture(BridgeCoverKey::Saved, saved_picture(), name, BridgeCoverChoice::Cover);
        groups.push((BridgeGalleryGroupKind::Cover, vec![(saved, ALBUM)]));
    }
    let files = [
        ("front.jpg", ALBUM),
        ("back.jpg", "Low Tide Hours back"),
        ("booklet.jpg", "Low Tide Hours booklet"),
        ("disc.jpg", "Low Tide Hours disc"),
    ];
    let files = files.map(|(file, art)| {
        let selection = BridgeCoverSelection::ReleaseImage { file_id: file.into() };
        let name = BridgePictureName::File { name: file.into() };
        let key = BridgeCoverKey::File { file_id: file.into() };
        let choice = BridgeCoverChoice::Offered { selection };
        (picture(key, release_file(file), name, choice), art)
    });
    groups.push((BridgeGalleryGroupKind::ReleaseFiles, files.into()));
    if sample.embedded {
        let embedded = [
            (BridgeCoverImageType::Front, 8, ALBUM),
            (BridgeCoverImageType::Back, 1, "Low Tide Hours back"),
        ];
        let embedded = embedded.map(|(picture_type, file_count, art)| {
            let hash = format!("{picture_type:?}");
            let image = BridgeCoverImageSource::ReleaseImage {
                release_id: "release".into(),
                source: BridgeGallerySource::EmbeddedPicture { picture_id: hash.clone() },
            };
            let name = BridgePictureName::Embedded { picture_type, file_count };
            let selection = BridgeCoverSelection::EmbeddedCover { hash: hash.clone() };
            let key = BridgeCoverKey::Embedded { hash };
            let choice = BridgeCoverChoice::Offered { selection };
            (picture(key, image, name, choice), art)
        });
        groups.push((BridgeGalleryGroupKind::Embedded, embedded.into()));
    }
    if sample.catalogs == Catalogs::Listed {
        use BridgeCoverImageType::{Back, Booklet, Front, Liner, Medium, Spine, Tray};
        let listed: [(&str, BridgeCatalog, &[BridgeCoverImageType]); 2] = [
            (
                "Cover Art Archive",
                BridgeCatalog::MusicBrainz,
                &[Front, Back, Booklet, Booklet, Medium, Tray, Spine, Liner],
            ),
            ("Discogs", BridgeCatalog::Discogs, &[Front, Back, Booklet, Booklet, Booklet]),
        ];
        for (source, catalog, types) in listed {
            let pictures = types.iter().enumerate().map(|(place, picture_type)| {
                let art = match picture_type {
                    Booklet | Liner => "Low Tide Hours booklet",
                    Medium => "Low Tide Hours disc",
                    Back | Tray | Spine => "Low Tide Hours back",
                    _ => ALBUM,
                };
                let url = format!("https://example.invalid/{source}/{place}");
                let image = BridgeRemoteImageSet { url: url.clone(), downscaled: Vec::new() };
                let label = BridgeCoverLabel::Gallery {
                    types: vec![*picture_type],
                    comment: String::new(),
                };
                let selection = BridgeCoverSelection::RemoteCover {
                    selection: BridgeRemoteCoverSelection { image: image.clone(), source: catalog },
                };
                let key = BridgeCoverKey::Remote { url };
                let image = BridgeCoverImageSource::Remote { image };
                let name = BridgePictureName::Catalog { label };
                let choice = BridgeCoverChoice::Offered { selection };
                (picture(key, image, name, choice), art)
            });
            let kind = BridgeGalleryGroupKind::Catalog { source_name: source.into() };
            groups.push((kind, pictures.collect()));
        }
    }
    groups
}

/// The release's gallery as core would read it, showing its saved cover.
fn gallery(sample: Sample) -> (BridgeReleaseGallery, Vec<(BridgeCoverImageSource, &'static str)>) {
    let mut groups = pictures(sample);
    let cover = match sample.cover {
        Cover::File => BridgeCoverKey::File { file_id: "front.jpg".into() },
        Cover::Catalog => {
            BridgeCoverKey::Remote { url: "https://example.invalid/Discogs/0".into() }
        }
        Cover::Orphan => BridgeCoverKey::Saved,
    };
    let mut art = Vec::new();
    for (_, pictures) in &mut groups {
        for (picture, name) in pictures {
            // The board draws the album's own artwork for the saved cover.
            if picture.key == cover {
                picture.choice = BridgeCoverChoice::Cover;
                *name = ALBUM;
            }
            art.push((picture.image.clone(), *name));
        }
    }
    let all: Vec<_> = groups
        .iter()
        .flat_map(|(kind, pictures)| pictures.iter().map(move |(picture, _)| (kind, picture)))
        .collect();
    let at = all.iter().position(|(_, picture)| picture.key == cover).expect("the cover is listed");
    let neighbor = |step: usize| all[(at + step) % all.len()].1.key.clone();
    let shown = BridgeReleaseShown {
        picture: all[at].1.clone(),
        group: all[at].0.clone(),
        position: at as u32,
        total: all.len() as u32,
        neighbours: Some(BridgeGalleryNeighbours {
            previous: neighbor(all.len() - 1),
            next: neighbor(1),
        }),
    };
    let mut groups: Vec<_> = groups
        .into_iter()
        .map(|(kind, pictures)| BridgeReleasePictureGroup {
            kind,
            count: pictures.len() as u32,
            waiting: false,
            pictures: pictures.into_iter().map(|(picture, _)| picture).collect(),
        })
        .collect();
    if sample.catalogs == Catalogs::Waiting {
        groups.push(BridgeReleasePictureGroup {
            kind: BridgeGalleryGroupKind::Catalog { source_name: "Discogs".into() },
            count: 0,
            waiting: true,
            pictures: Vec::new(),
        });
    }
    let gallery = BridgeReleaseGallery {
        groups,
        pending: Vec::new(),
        catalog_linked: sample.catalogs != Catalogs::Unlinked,
        waiting: sample.catalogs == Catalogs::Waiting,
        cover: Some(cover),
        shows_strip: true,
        shown: Some(shown),
    };
    (gallery, art)
}

/// The lookup of the catalogs' pictures, in the state the sample shows.
fn lookup(catalogs: Catalogs) -> ImportAnswer<()> {
    match catalogs {
        Catalogs::Awaited | Catalogs::Waiting => Box::pin(std::future::pending()),
        Catalogs::Failed => Box::pin(async {
            let unreached = BridgeErrorCategory::CatalogLookupFailed {
                catalog: "Discogs".into(),
                failure: BridgeLookupFailure::Network,
            };
            Err(BridgeError::diagnostic(unreached, "offline"))
        }),
        Catalogs::Listed | Catalogs::Unlinked => Box::pin(async { Ok(()) }),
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
    let (gallery, art) = gallery(sample);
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
    let catalogs = sample.catalogs;
    let covers = cx.new(|cx| {
        CoverGalleryState::new(
            owner,
            None,
            move || lookup(catalogs),
            strings.clone(),
            UnansweredCount::default(),
            |error| unreachable!("a shot cancelled no read: {error}"),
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
    );
    let picker = cx.new(|_| CoverPickerState::new(UnansweredCount::default(), strings));
    let list = GpuiCoverGallery::<bae_gpui_fake_core::FakeImages>::sections_list();
    cx.set_global(Scroll { list: list.clone(), stuck: sample.stuck });
    let actions = CoverActions {
        save: Rc::new(|_| unreachable!("a shot saves nothing")),
        find_release: Some(FindRelease { find: Rc::new(|_, _| {}), held: None }),
        done: Rc::new(|_, _| {}),
    };
    // No shot presses a failure's Details.
    let stack = WeakEntity::new_invalid();
    cx.new(|cx| GpuiCoverGallery::new(services, stack, covers, picker, actions, list, window, cx))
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
