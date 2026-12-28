use std::{rc::Rc, sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    theme::{GpuiWindowTheme, ThemeSize, ThemeSpace},
    BridgeCoverImageSource, BridgePictureFit, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore, PersonReads};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{GpuiPopover, PopoverArrow};
use bae_gpui_components::GpuiPickList;
use bae_gpui_fake_core::{FakeImages, FakePeople, FakePeopleFixtures, OwedAnswers};
use bae_gpui_fixtures::people_picker::{
    answer_search, field, picture_of, standing_credit, suggestions, Catalogs, PICTURED, TYPED,
};
use bae_gpui_picture_gallery::PictureServices;
use bae_gpui_release_editing::{GpuiPeoplePicker, PeoplePickerServices};
use bae_gpui_services::{app_error_alert::AppErrorAlert, ui_store::UiStore};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use bae_gpui_test_support::Settling;
use gpui::{
    div, px, AnyElement, AnyWindowHandle, App, AppContext, Global, HeadlessAppContext, IntoElement,
    ParentElement, Styled, Window,
};

use crate::{
    gpui_presentations::stack,
    scenes::{board_picture_bytes, component, preview, ComponentDraw},
};

/// One row of the preview: the field's credits, each with whether it adds a person, whether a
/// new credit suggests library people, and what is typed.
#[derive(Clone, Copy)]
struct Sample {
    credits: &'static [(&'static str, bool)],
    suggested: bool,
    typed: Option<Catalogs>,
}

const CREDIT: Sample = Sample { credits: &[("Mara Quill", false)], suggested: false, typed: None };

pub(super) const SCENES: [Scene<ComponentDraw>; 8] = [
    component("gpui.component.people-picker.credit", |w, cx| draw(CREDIT, w, cx)),
    component("gpui.component.people-picker.new-credit-with-suggestions", |w, cx| {
        draw(Sample { credits: &[("Juno Vale", true)], suggested: true, ..CREDIT }, w, cx)
    }),
    component("gpui.component.people-picker.a-typed-new-name", |w, cx| {
        draw(Sample { credits: &[("Mara Quill", false), ("Juno Vale", true)], ..CREDIT }, w, cx)
    }),
    component("gpui.component.people-picker.searching", |w, cx| {
        draw(Sample { typed: Some(Catalogs::Answered), ..CREDIT }, w, cx)
    }),
    component("gpui.component.people-picker.catalogs-answering", |w, cx| {
        draw(Sample { typed: Some(Catalogs::Answering), ..CREDIT }, w, cx)
    }),
    component("gpui.component.people-picker.musicbrainz-busy", |w, cx| {
        draw(Sample { typed: Some(Catalogs::Busy), ..CREDIT }, w, cx)
    }),
    component("gpui.component.people-picker.catalogs-out-of-reach", |w, cx| {
        draw(Sample { typed: Some(Catalogs::OutOfReach), ..CREDIT }, w, cx)
    }),
    component("gpui.component.people-picker.catalogs-failed", |w, cx| {
        draw(Sample { typed: Some(Catalogs::Failed), ..CREDIT }, w, cx)
    }),
];

/// The reads a capture waits for.
#[derive(Clone)]
struct Staged {
    line: OwedAnswers,
    images: ImageStore<FakeImages>,
}

impl Global for Staged {}

/// Let both searches' pauses pass, answering each read and decoding each picture, then settle as
/// any component.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.run_until_parked();
    let staged = cx.update(|cx| cx.global::<Staged>().clone());
    let settling = cx.update(|cx| Settling::install(cx, staged.line.clone()));
    // The library's pause ends at 200 ms and the catalogs' at 500.
    for pause in [0, 200, 300] {
        cx.advance_clock(Duration::from_millis(pause));
        settling
            .wait_for_shot(cx, None, |_| staged.images.unanswered_images())
            .map_err(std::io::Error::other)?;
    }
    component_settle(cx, window)
}

/// The services of a fake library whose search answers as `catalogs` says, with the board's
/// picture of each library person in `pictured`.
pub(super) fn services(
    catalogs: Option<Catalogs>,
    pictured: &[&str],
    window: &Window,
    cx: &mut App,
) -> PeoplePickerServices<FakePeople, FakeImages> {
    let line = OwedAnswers::default();
    let images = Arc::new(FakeImages::new(line.clone()));
    let pixels =
        ImageStore::<FakeImages>::pixel_width(ThemeSize::ROW_ARTWORK.into(), window.scale_factor());
    for name in pictured {
        let content =
            ImageContent::Picture(BridgeCoverImageSource::Library { image: picture_of(name) });
        images.answer_image(
            &content,
            pixels,
            BridgePictureFit::Cover,
            Ok(Some(board_picture_bytes(name))),
        );
    }
    let mut fixtures = FakePeopleFixtures::default();
    if let Some(catalogs) = catalogs {
        answer_search(&mut fixtures, catalogs);
    }
    let images = ImageStore::new(images, cx.background_executor().clone());
    cx.set_global(Staged { line: line.clone(), images: images.clone() });
    let people = Arc::new(FakePeople::new(line, Arc::new(fixtures)));
    let alert = cx.new(AppErrorAlert::new);
    let unanswered = UnansweredCount::default();
    let pictures = PictureServices::new(
        people.clone(),
        images.clone(),
        cx.new(|cx| UiStore::new(alert, cx)),
        cx.new(|_| BaeShotLook::strings()),
        GpuiWindowTheme::fixed(BaeShotLook::theme(), cx),
        BugReports::new(Arc::new(RecordingBugReporter::default())),
        Rc::new(|error| unreachable!("a shot cancelled no read: {error}")),
        unanswered.clone(),
    );
    let artist_search = Rc::new(move |text| {
        people
            .clone()
            .artist_search(text, BugReports::new(Arc::new(RecordingBugReporter::default())))
    });
    PeoplePickerServices::new(pictures, images, unanswered, artist_search, Rc::new(|_, _, _| ()))
}

fn draw(sample: Sample, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = BaeShotLook::theme();
    let stack = stack(window, cx);
    let picker = window.use_keyed_state("people-picker", cx, |window, cx| {
        let suggestions = sample.suggested.then(suggestions);
        let credits = sample
            .credits
            .iter()
            .map(|(name, new)| standing_credit(name, *new, suggestions.clone()))
            .collect();
        let services = services(sample.typed, &PICTURED, window, cx);
        let picker = cx.new(|cx| {
            GpuiPeoplePicker::new(
                Some(field(credits)),
                services,
                stack,
                Rc::new(|_, _, _| ()),
                Rc::new(|_, _| ()),
                window,
                cx,
            )
        });
        let query = picker.read(cx).search_field().clone();
        query.update(cx, |editor, cx| {
            editor.freeze_caret();
            if sample.typed.is_some() {
                editor.set_text(TYPED.to_owned(), window, cx);
            }
        });
        picker
    });
    let popover = GpuiPopover {
        theme,
        width: GpuiPickList::WIDTH,
        flush: true,
        arrow: PopoverArrow::Middle,
        content: picker.read(cx).clone().into_any_element(),
    };
    // The preview's control is 22 high, and the dropdown hangs from the middle of its bottom.
    preview(
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .pt(px(22.) + ThemeSpace::RELATED)
            .child(div().flex().child(popover)),
    )
}
