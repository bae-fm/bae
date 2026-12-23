//! A person dragging the window's edge while a page or one of its whole lists is open.

use bae_gpui_bae_kit::{theme::ThemeSpace, BridgePersonSectionKind};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_library_browse::{GpuiArtistAlbumGrid, GpuiLibraryPage};
use gpui::{px, size, Pixels, TestAppContext};

use super::person_stage::{albums, fixtures, list_key, section, PersonStage};

/// Thirty steps of a point cross at most one count of tiles, since a tile and its gap are
/// wider than the drag.
const STEPS: usize = 30;
/// The window's width before the drag.
const WIDTH: f32 = 1000.;
/// The sidebar's width.
const SIDEBAR: Pixels = px(174.);

fn stage(cx: &mut TestAppContext) -> PersonStage {
    let kind = BridgePersonSectionKind::Albums;
    let mut fixtures = fixtures(vec![section(kind.clone(), 40, 12)], Vec::new());
    fixtures.lists.set(list_key(kind), vec![Ok(albums(40))]);
    PersonStage::open(fixtures, cx)
}

/// How often the tiles of a row change while a window of [`WIDTH`] narrows by [`STEPS`]
/// points, each row `beside` narrower than the card.
fn crossings(beside: Pixels) -> usize {
    // The card opened in place keeps a gap on each side of the window.
    let columns = |window: f32| {
        let card = px(window) - ThemeSpace::SECTION * 2.;
        GpuiArtistAlbumGrid::new(card - GpuiLibraryPage::INSET * 2. - beside).columns()
    };
    (0..STEPS)
        .filter(|step| columns(WIDTH - *step as f32) != columns(WIDTH - 1. - *step as f32))
        .count()
}

/// Narrow the window a point at a time, and check that the page reads nothing again but at a
/// change of the count of tiles, and renders once for each draw.
fn drag(mut stage: PersonStage, crossings: usize, cx: &mut TestAppContext) {
    let sections = stage.calls("subscribe_person_sections").len();
    let images = stage.calls("fetch_library_image_bytes").len();
    stage.work.take();
    for step in 1..=STEPS {
        stage.window.resize(size(px(WIDTH - step as f32), px(700.)));
        stage.settle(cx);
    }
    assert_eq!(stage.calls("subscribe_person_sections").len() - sections, crossings);
    assert_eq!(stage.calls("fetch_library_image_bytes").len(), images);
    for window in stage.work.take().values() {
        for (view, instances) in &window.renders {
            if view.contains("GpuiPersonPage") {
                let renders: usize = instances.values().sum();
                assert!(renders <= window.draws, "{renders} renders in {} draws", window.draws);
            }
        }
    }
    stage.close();
}

#[gpui::test]
fn page_body(cx: &mut TestAppContext) {
    let stage = stage(cx);
    drag(stage, crossings(SIDEBAR + ThemeSpace::PAGE), cx);
}

#[gpui::test]
fn see_all_body(cx: &mut TestAppContext) {
    let mut stage = stage(cx);
    stage.press(Role::Link, "See all", cx);
    // The whole list's columns don't retarget the preview's sections.
    drag(stage, crossings(SIDEBAR + ThemeSpace::PAGE), cx);
}
