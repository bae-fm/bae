//! The main window's parts around the test grid: plain panels for the title bar, the side
//! pane and the playback bar, and the grid's section under the library's heading.

use std::{cell::RefCell, rc::Rc};

use bae_gpui::{GpuiMainWindowLayout, MainWindowLayoutState, MainWindowSection};
use bae_gpui_album_grid::{
    AlbumGridScrolled, GpuiAlbumGrid, GpuiHeadingBesidePane, GpuiLibraryHeading,
    GpuiLibraryViewTitle,
};
use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, AnchorBounds, MeasuredHeight,
};
use bae_gpui_components::SidePaneMotion;
use bae_gpui_services::header_collapse::HeaderCollapse;
use gpui::{
    div, px, AnyView, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, StatefulInteractiveElement, StyleRefinement, Styled, Window,
};

pub(crate) const TITLE_HEIGHT: f32 = 52.;
pub(crate) const BAR_HEIGHT: f32 = 72.;

/// A part that stands for a screen's view, which counts the clicks it takes.
pub(crate) struct Panel {
    id: &'static str,
    /// The panel's height, or none for one that takes the height it is given.
    height: Option<f32>,
    pub(crate) clicks: usize,
    /// The panel's place in the keyboard's order.
    focus: FocusHandle,
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let id = self.id;
        let panel = div()
            .id(id)
            .role(gpui::Role::Group)
            .track_focus(&self.focus)
            .debug_selector(move || id.into())
            .w_full()
            .on_click(cx.listener(|panel, _, _, _| panel.clicks += 1));
        match self.height {
            Some(height) => panel.h(px(height)),
            None => panel.h_full(),
        }
    }
}

/// The library's heading, a view of its own as on the library screen, which collapses as the
/// grid scrolls.
struct Heading {
    side_pane: Rc<SidePaneMotion>,
    collapse: Rc<RefCell<HeaderCollapse>>,
    title: FocusHandle,
    theme: GpuiTheme,
    /// What the heading last laid out at, forgotten when it changes.
    height: MeasuredHeight,
}

impl Render for Heading {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let heading = GpuiLibraryHeading::Titled {
            back: None,
            title: GpuiLibraryViewTitle {
                control: Control::new("library-view-title", "Albums", &self.title),
                anchor: AnchorBounds::default(),
                menu_open: false,
                open_menu: Box::new(|_, _| {}),
            },
            controls: None,
            full_width: false,
            collapse: self.collapse.clone(),
        };
        let measure = self.height.measure_for_the_next_draw(cx).absolute().size_full();
        div().relative().w_full().child(heading.element(self.theme)).child(measure)
    }
}

/// The library's heading above the grid, each cached as the library screen caches them.
pub(crate) struct LibrarySection<I: ImageCore> {
    grid: Entity<GpuiAlbumGrid<I>>,
    heading: Entity<Heading>,
}

impl<I: ImageCore> Render for LibrarySection<I> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let heading = self.heading.read(cx);
        let cached = heading.height.cached(&self.heading, StyleRefinement::default().w_full());
        let heading = GpuiHeadingBesidePane {
            side_pane: heading.side_pane.clone(),
            full_width: false,
            heading: cached,
        };
        let grid = AnyView::from(self.grid.clone()).cached(StyleRefinement::default().size_full());
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(heading)
            .child(div().debug_selector(|| "grid-view".into()).flex_1().min_h_0().child(grid))
    }
}

/// What the window shows around the grid.
pub(crate) struct MainWindowParts<I: ImageCore> {
    pub(crate) side_pane_open: bool,
    /// Whether another section shows in place of the library.
    pub(crate) other_section_shown: bool,
    library: Entity<LibrarySection<I>>,
    pub(crate) other_section: Entity<Panel>,
    title_bar: Entity<Panel>,
    pub(crate) side_pane: Entity<Panel>,
    playback_bar: Entity<Panel>,
}

impl<I: ImageCore> MainWindowParts<I> {
    pub(crate) fn new<V: 'static>(
        grid: Entity<GpuiAlbumGrid<I>>,
        side_pane: Rc<SidePaneMotion>,
        theme: GpuiTheme,
        cx: &mut Context<V>,
    ) -> Self {
        let mut panel = |id, height| {
            cx.new(|cx| Panel { id, height, clicks: 0, focus: cx.focus_handle().tab_stop(true) })
        };
        let title_bar = panel("title-bar", Some(TITLE_HEIGHT));
        let playback_bar = panel("playback-bar", Some(BAR_HEIGHT));
        let side_pane_panel = panel("side-pane", None);
        let other_section = panel("other-section", None);
        let heading = cx.new(|cx| {
            let collapse = Rc::<RefCell<HeaderCollapse>>::default();
            let scrolled = collapse.clone();
            cx.subscribe(&grid, move |_, _, event: &AlbumGridScrolled, cx| {
                if scrolled.borrow_mut().update(event.0).is_some() {
                    cx.notify();
                }
            })
            .detach();
            // A step of the collapse moves the heading's height.
            cx.observe_self(|heading: &mut Heading, _| heading.height.forget()).detach();
            let title = cx.focus_handle();
            Heading { side_pane, collapse, title, theme, height: MeasuredHeight::default() }
        });
        let library = cx.new(|_| LibrarySection { grid, heading });
        Self {
            side_pane_open: false,
            other_section_shown: false,
            library,
            other_section,
            title_bar,
            side_pane: side_pane_panel,
            playback_bar,
        }
    }

    pub(crate) fn layout(
        &self,
        state: Rc<MainWindowLayoutState>,
        theme: GpuiTheme,
    ) -> GpuiMainWindowLayout {
        let section = if self.other_section_shown {
            MainWindowSection { view: self.other_section.clone().into(), moves_itself: false }
        } else {
            MainWindowSection { view: self.library.clone().into(), moves_itself: true }
        };
        GpuiMainWindowLayout {
            state,
            side_pane_open: self.side_pane_open,
            title_bar: self.title_bar.clone().into_any_element(),
            section,
            side_pane: self.side_pane.clone().into_any_element(),
            playback_bar: self.playback_bar.clone().into_any_element(),
            theme,
        }
    }
}
