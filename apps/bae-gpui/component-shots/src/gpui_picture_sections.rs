//! The pictures sheet, and the sample library it and its viewer are drawn over.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme},
    BridgeCoverImageSource, BridgeFetchedSource, BridgePictureFit,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeImages, FakePeople, FakePeopleFixtures, OwedAnswers};
use bae_gpui_fixtures::person_reads::DISCOGS_NOTICE_PAGE;
pub(super) use bae_gpui_fixtures::person_reads::{PicturesSample as Sample, Remote, SAMPLE};
use bae_gpui_picture_gallery::{GpuiPictureSections, KeptPictures, PicturePick, PictureServices};
use bae_gpui_services::{app_error_alert::AppErrorAlert, ui_store::UiStore};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use bae_gpui_test_support::{panicking_bug_reports, Settling};
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext, Entity, Global, HeadlessAppContext, IntoElement,
    ParentElement, Styled, Window,
};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const PERSON: &str = "person";
/// The preview's sample person.
pub(super) const NAME: &str = "Juno Vale";

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.picture-sections.fetching", |w, cx| {
        draw(Sample { remote: Remote::Fetching, ..SAMPLE }, 1, false, w, cx)
    }),
    component("gpui.component.picture-sections.waiting-on-musicbrainz", |w, cx| {
        draw(Sample { remote: Remote::Busy, ..SAMPLE }, 1, false, w, cx)
    }),
    component("gpui.component.picture-sections.offline", |w, cx| {
        draw(Sample { remote: Remote::Offline, ..SAMPLE }, 1, false, w, cx)
    }),
    component("gpui.component.picture-sections.picture-added", |w, cx| {
        draw(Sample { kept: 3, ..SAMPLE }, 3, true, w, cx)
    }),
];

/// The reads a capture waits for.
#[derive(Clone)]
struct Staged {
    line: OwedAnswers,
    images: ImageStore<FakeImages>,
}

impl Global for Staged {}

/// Have [`settle`] answer the reads `line` owes and wait for the pictures `images` decodes.
pub(super) fn stage(line: OwedAnswers, images: ImageStore<FakeImages>, cx: &mut App) {
    cx.set_global(Staged { line, images });
}

/// Answer each read of the gallery and decode its pictures, then settle as any component.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.run_until_parked();
    let staged = cx.update(|cx| cx.global::<Staged>().clone());
    let settling = cx.update(|cx| Settling::install(cx, staged.line.clone()));
    settling
        .wait_for_shot(cx, None, |_| staged.images.unanswered_images())
        .map_err(std::io::Error::other)?;
    component_settle(cx, window)
}

pub(super) fn source_pick((section, place): (usize, usize)) -> PicturePick {
    let (source, url) = Sample::source(section, place);
    let discogs_page = (source == BridgeFetchedSource::Discogs)
        .then(|| DISCOGS_NOTICE_PAGE.parse().expect("a valid address"));
    PicturePick::Source { source, url, discogs_page }
}

pub(super) fn kept_pick(place: usize) -> PicturePick {
    PicturePick::Kept { picture_id: Sample::kept_id(place) }
}

/// The services of a fake library in the state `sample`, whose answers the capture hands on.
pub(super) fn services(
    sample: Sample,
    window: &Window,
    cx: &mut App,
) -> PictureServices<FakePeople, FakeImages> {
    let line = OwedAnswers::default();
    let images = Arc::new(FakeImages::new(line.clone()));
    let mut fixtures = FakePeopleFixtures::default();
    let pixels = |side| ImageStore::<FakeImages>::pixel_width(side, window.scale_factor());
    let (_, images_of_kept) = sample.set(PERSON, NAME, &mut fixtures.editor);
    for (image, bytes) in images_of_kept {
        let content = ImageContent::Picture(BridgeCoverImageSource::Library { image });
        // The sizes of the editor's tile, the sheet's tile and the viewer.
        for side in [72., 112., 300.] {
            images.answer_image(
                &content,
                pixels(side),
                BridgePictureFit::Cover,
                Ok(Some(bytes.clone())),
            );
        }
    }

    let images = ImageStore::new(images, cx.background_executor().clone());
    stage(line.clone(), images.clone(), cx);
    let alert = cx.new(AppErrorAlert::new);
    PictureServices::new(
        Arc::new(FakePeople::new(line, Arc::new(fixtures))),
        images,
        cx.new(|cx| UiStore::new(alert, cx)),
        cx.new(|_| BaeShotLook::strings()),
        GpuiWindowTheme::fixed(BaeShotLook::theme(), cx),
        panicking_bug_reports(),
        Rc::new(|error| unreachable!("a shot cancelled no read: {error}")),
        UnansweredCount::default(),
    )
}

/// The component on the face of the sheet that shows it.
pub(super) fn on_sheet(component: impl IntoElement) -> AnyElement {
    let theme = BaeShotLook::theme();
    preview(
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .w_full()
            .h_full()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(component),
    )
}

/// The sheet with the kept picture at `picked` picked, and marked as the added one when
/// `added`.
fn draw(
    sample: Sample,
    picked: usize,
    added: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let sheet: Entity<Entity<GpuiPictureSections<FakePeople, FakeImages>>> = window
        .use_keyed_state("picture-sections", cx, |window, cx| {
            let services = services(sample, window, cx);
            let kept = cx.new(|cx| KeptPictures::new(&services, PERSON, window, cx));
            cx.new(|cx| {
                let mut sheet = GpuiPictureSections::new(
                    services,
                    kept,
                    PERSON.into(),
                    NAME.into(),
                    Rc::new(|_, _, _| unreachable!("a shot presses nothing")),
                    Rc::new(|_, _, _| unreachable!("a shot presses nothing")),
                    |_, _| unreachable!("a shot presses nothing"),
                    window,
                    cx,
                );
                sheet.pick(kept_pick(picked), window, cx);
                if added {
                    sheet.show_added(Sample::kept_id(picked), cx);
                }
                sheet
            })
        });
    on_sheet(sheet.read(cx).clone())
}
