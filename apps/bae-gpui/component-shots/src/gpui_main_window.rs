//! The main window: the title bar with the menu bar under it, a slot in place of the section,
//! and the playback bar.

use std::rc::Rc;

use bae_gpui::{GpuiMainWindowLayout, MainWindowLayoutState, MainWindowSection};
use bae_gpui_bae_kit::theme::ThemeSpace;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_services::ui_store::MainSection;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    div, px, AnyElement, App, AppContext, Context, Entity, IntoElement, ParentElement, Render,
    Styled, Window,
};

use crate::{
    gpui_menu_bar, gpui_now_playing_bar as playback_bar, gpui_title_bar as title_bar,
    scenes::{component, preview, preview_slot, ComponentDraw},
};

#[derive(Clone, Copy)]
struct Shown {
    title: title_bar::Row,
    bar: playback_bar::Row,
}

const LIBRARY: Shown = Shown { title: title_bar::LIBRARY, bar: playback_bar::PLAYING };

pub(super) const SCENES: [Scene<ComponentDraw>; 11] = [
    component("gpui.component.main-window.library", |w, cx| draw(LIBRARY, w, cx)),
    component("gpui.component.main-window.inactive", |w, cx| {
        let title = title_bar::Row { inactive: true, ..title_bar::LIBRARY };
        draw(Shown { title, ..LIBRARY }, w, cx)
    }),
    component("gpui.component.main-window.import", |w, cx| {
        let title = title_bar::Row { section: MainSection::Importing, ..title_bar::LIBRARY };
        draw(Shown { title, ..LIBRARY }, w, cx)
    }),
    component("gpui.component.main-window.nothing-played", |w, cx| {
        let bar = playback_bar::Row { track: false, ..playback_bar::PLAYING };
        draw(Shown { bar, ..LIBRARY }, w, cx)
    }),
    component("gpui.component.main-window.queue-open", |w, cx| {
        let bar = playback_bar::Row { queue_open: true, ..playback_bar::PLAYING };
        draw(Shown { bar, ..LIBRARY }, w, cx)
    }),
    component("gpui.component.main-window.search-focused", |w, cx| {
        let title = title_bar::Row { searching: true, ..title_bar::LIBRARY };
        draw(Shown { title, ..LIBRARY }, w, cx)
    }),
    component("gpui.component.main-window.sync-attention", |w, cx| {
        let title = title_bar::Row { attention: true, ..title_bar::LIBRARY };
        draw(Shown { title, ..LIBRARY }, w, cx)
    }),
    component("gpui.component.main-window.sync-moving", |w, cx| {
        let title = title_bar::Row { moving: true, ..title_bar::LIBRARY };
        draw(Shown { title, ..LIBRARY }, w, cx)
    }),
    component("gpui.component.main-window.sync-paused", |w, cx| {
        let title = title_bar::Row { held: true, ..title_bar::LIBRARY };
        draw(Shown { title, ..LIBRARY }, w, cx)
    }),
    component("gpui.component.main-window.track-no-cover", |w, cx| {
        let bar = playback_bar::Row { cover: false, ..playback_bar::PLAYING };
        draw(Shown { bar, ..LIBRARY }, w, cx)
    }),
    component("gpui.component.main-window.waiting", |w, cx| {
        let bar = playback_bar::Row { waiting: true, ..playback_bar::PLAYING };
        draw(Shown { bar, ..LIBRARY }, w, cx)
    }),
];

/// What stands where the section's content shows.
struct Slot;

impl Render for Slot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div().m(ThemeSpace::GROUP).child(preview_slot("The section’s content", cx))
    }
}

fn draw(shown: Shown, window: &mut Window, cx: &mut App) -> AnyElement {
    let kept: Entity<(Rc<MainWindowLayoutState>, Entity<Slot>)> =
        window.use_keyed_state("main-window", cx, |_, cx| {
            (Rc::new(MainWindowLayoutState::new(false)), cx.new(|_| Slot))
        });
    let (state, slot) = kept.read(cx).clone();
    let title = title_bar::bar(shown.title, window, cx);
    let layout = GpuiMainWindowLayout {
        state,
        side_pane_open: false,
        title_bar: div()
            .flex()
            .flex_col()
            .child(title)
            .child(gpui_menu_bar::element(None))
            .into_any_element(),
        section: MainWindowSection { view: slot.into(), moves_itself: false },
        side_pane: div().into_any_element(),
        playback_bar: playback_bar::view(shown.bar, window, cx).into_any_element(),
        theme: BaeShotLook::COMPONENT.theme(),
    };
    preview(div().w(px(1100.)).h(px(520.)).child(layout))
}
