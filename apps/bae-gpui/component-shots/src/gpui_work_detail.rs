use std::sync::Arc;

use bae_gpui_bae_kit::{theme::ThemeSpace, BridgeCoverImageSource, BridgeWorkSections};
use bae_gpui_bae_kit_services::{ImageStore, WorkPageValue};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{FakeImages, FakePeopleFixtures, OwedAnswers};
use bae_gpui_fixtures::library::work as fixture;
use bae_gpui_library_browse::{GpuiLibraryPage, GpuiWorkDetail};
use bae_gpui_shots_harness::Scene;
use gpui::{
    div, AnyElement, AnyView, App, AppContext, Context, Entity, FocusHandle, IntoElement,
    ParentElement, Render, Styled, Window,
};

use crate::{
    gpui_person_page, gpui_picture_sections, gpui_side_pane,
    scenes::{board_picture_bytes, component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.work-detail.default", draw)];

struct Sheet {
    detail: AnyView,
    stack: Entity<Presentations>,
    focus: FocusHandle,
}

impl Render for Sheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        // The detail insets its content as the page's card does, and the preview's row insets it
        // less, so it reaches past the row by the difference.
        let overhang = GpuiLibraryPage::INSET - ThemeSpace::EDGE;
        let detail = div()
            .size_full()
            .relative()
            .child(div().absolute().inset(-overhang).child(self.detail.clone()));
        focus::window_root(
            div().size_full().child(preview(detail)).child(self.stack.clone()),
            &self.focus,
        )
    }
}

fn draw(window: &mut Window, cx: &mut App) -> AnyElement {
    let sheet = window.use_keyed_state("work-detail-sheet", cx, sheet);
    div().size_full().child(sheet).into_any_element()
}

/// The preview's work: one of its releases and one of its recordings.
fn work() -> WorkPageValue {
    let mut work = fixture::page();
    work.parts.clear();
    work.releases.truncate(1);
    work.tracks.truncate(1);
    work.sections = BridgeWorkSections { child_work_count: 0, release_count: 1, track_count: 1 };
    work
}

fn sheet(window: &mut Window, cx: &mut Context<Sheet>) -> Sheet {
    let work = work();
    // The side pane stages its own pictures, so the work's are staged after its actions are built.
    let actions = gpui_side_pane::listed_actions(window, cx);
    let line = OwedAnswers::default();
    let images = Arc::new(FakeImages::new(line.clone()));
    let releases = work.releases.iter().filter_map(|release| release.cover.as_ref());
    let tracks = work.tracks.iter().filter_map(|track| track.track.display.cover_image.as_ref());
    for image in releases.chain(tracks) {
        let source = BridgeCoverImageSource::Library { image: image.clone() };
        images.answer_picture_at_every_size(&source, Ok(Some(board_picture_bytes(&image.id))));
    }
    let images = ImageStore::new(images, cx.background_executor().clone());
    gpui_picture_sections::stage(line.clone(), images.clone(), cx);
    let (services, stack, focus) =
        gpui_person_page::page_services(line, FakePeopleFixtures::default(), images, window, cx);
    let detail = cx.new(|cx| GpuiWorkDetail::new(services, actions, work, cx));
    Sheet { detail: detail.into(), stack, focus }
}
