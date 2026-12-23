//! The stand-in the grid's tests put in the grid for the album page's detail.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use bae_gpui_bae_kit_views::{
    track_row_bounds::TrackRowBounds, view_work_counter::ViewWorkCounter, AnchorBounds,
    ContextMenu, GpuiMenuItem, MenuEntry, Presentations,
};
use bae_gpui_services::ui_store::UiStore;
use gpui::{
    canvas, div, prelude::FluentBuilder, px, AnyView, AppContext, Context, Entity, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, Pixels, Render, StatefulInteractiveElement,
    Styled,
};

/// The height of a track's row in the test's detail.
const TRACK_HEIGHT: f32 = 40.;

/// The height of the test's detail of an album once it has read it.
pub(crate) const DETAIL_HEIGHT: f32 = 200.;

/// Stands in the grid for the album page's detail: nothing until it has read
/// its album, then as tall as its height, with a button that closes it and has
/// a menu.
pub(crate) struct TestDetail {
    album: String,
    pub(crate) height: Option<Pixels>,
    /// The tracks it lists under its button, each a row of [`TRACK_HEIGHT`].
    pub(crate) tracks: usize,
    rows: TrackRowBounds,
    pub(crate) close: FocusHandle,
    ui: Entity<UiStore>,
    stack: Entity<Presentations>,
}

impl Render for TestDetail {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let (album, ui) = (self.album.clone(), self.ui.clone());
        let button = self.album.clone();
        let menu = ContextMenu {
            stack: self.stack.clone(),
            focus: self.close.clone(),
            anchor: AnchorBounds::default(),
            entries: Rc::new(|_| vec![MenuEntry::Item(GpuiMenuItem::new("Test line", |_, _| {}))]),
        };
        div().debug_selector(move || format!("test-detail-{album}")).w_full().when_some(
            self.height,
            |detail, height| {
                let close = div()
                    .id("test-detail-close")
                    .debug_selector(move || format!("test-detail-close-{button}"))
                    .role(gpui::Role::Button)
                    .aria_label("Close")
                    .track_focus(&self.close)
                    .size(px(32.))
                    .bg(gpui::red())
                    .on_click(move |_, _, cx| {
                        ui.update(cx, |ui, cx| ui.select_album(None, cx));
                    });
                let tracks = (0..self.tracks).map(|number| {
                    let track = format!("{}-track-{number}", self.album);
                    let selector = track.clone();
                    let rows = self.rows.clone();
                    let reports =
                        canvas(move |bounds, _, _| rows.report(&track, bounds), |_, (), _, _| {});
                    div()
                        .debug_selector(move || selector)
                        .h(px(TRACK_HEIGHT))
                        .flex_none()
                        .child(reports.size_full())
                });
                let detail = match self.tracks {
                    0 => detail.h(height),
                    _ => detail.flex().flex_col(),
                };
                detail.child(menu.anchor.record()).child(menu.attach(close)).children(tracks)
            },
        )
    }
}

/// The details the grid has asked for.
#[derive(Clone, Default)]
pub(crate) struct TestDetails {
    built: Rc<RefCell<Vec<Entity<TestDetail>>>>,
    /// Whether a detail built from now on still has its album to read.
    pub(crate) unread: Rc<Cell<bool>>,
    /// How many tracks a detail built from now on lists.
    pub(crate) tracks: Rc<Cell<usize>>,
}

impl TestDetails {
    /// The detail of `album` built last.
    pub(crate) fn newest(&self, album: &str, cx: &gpui::App) -> Entity<TestDetail> {
        let built = self.built.borrow();
        let detail = built.iter().rfind(|detail| detail.read(cx).album == album);
        detail.unwrap_or_else(|| panic!("no detail of {album}")).clone()
    }

    pub(crate) fn build(
        &self,
        album: &str,
        rows: TrackRowBounds,
        ui: &Entity<UiStore>,
        stack: &Entity<Presentations>,
        cx: &mut gpui::App,
    ) -> AnyView {
        let height = (!self.unread.get()).then_some(px(DETAIL_HEIGHT));
        let detail = cx.new(|cx| TestDetail {
            album: album.to_owned(),
            height,
            tracks: self.tracks.get(),
            rows,
            close: cx.focus_handle().tab_stop(true),
            ui: ui.clone(),
            stack: stack.clone(),
        });
        self.built.borrow_mut().push(detail.clone());
        detail.into()
    }
}
