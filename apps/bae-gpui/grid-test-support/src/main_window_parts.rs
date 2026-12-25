//! The main window's parts around the test grid: plain panels for the title bar, the side
//! pane and the playback bar, and the grid's section with the library's heading in it.

use std::{cell::RefCell, rc::Rc};

use bae_gpui::{GpuiMainWindowLayout, MainWindowLayoutState, MainWindowSection};
use bae_gpui_album_grid::{
    AlbumGridHeading, GpuiAlbumGrid, GpuiHeadingBesidePane, GpuiLibraryHeading,
    GpuiLibraryViewTitle,
};
use bae_gpui_bae_kit::{strings::Strings, text_direction::TextDirection, theme::GpuiTheme};
use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_bae_kit_views::{control::Control, view_work_counter::ViewWorkCounter, AnchorBounds};
use bae_gpui_components::SidePaneMotion;
use bae_gpui_services::header_collapse::HeaderCollapse;
use gpui::{
    div, px, AnyView, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    Render, StatefulInteractiveElement, StyleRefinement, Styled, Window,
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

/// The library's heading, a view of its own as on the library screen, which the grid places
/// over its rows.
struct Heading {
    collapse: Rc<RefCell<HeaderCollapse>>,
    title: FocusHandle,
    theme: GpuiTheme,
}

impl Render for Heading {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        GpuiLibraryHeading::Titled {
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
        }
        .element(self.theme)
    }
}

/// The library's section: the grid, cached as the library screen caches the albums' view.
pub(crate) struct LibrarySection<I: ImageCore> {
    grid: Entity<GpuiAlbumGrid<I>>,
}

impl<I: ImageCore> Render for LibrarySection<I> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        AnyView::from(self.grid.clone()).cached(StyleRefinement::default().size_full())
    }
}

/// What the window shows around the grid.
pub(crate) struct MainWindowParts<I: ImageCore> {
    pub(crate) side_pane_open: bool,
    /// Whether another section shows in place of the library.
    pub(crate) other_section_shown: bool,
    library: Entity<LibrarySection<I>>,
    /// How far the grid has its heading collapsed.
    pub(crate) collapse: Rc<RefCell<HeaderCollapse>>,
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
        strings: Entity<Strings>,
        cx: &mut Context<V>,
    ) -> Self {
        let mut panel = |id, height| {
            cx.new(|cx| Panel { id, height, clicks: 0, focus: cx.focus_handle().tab_stop(true) })
        };
        let title_bar = panel("title-bar", Some(TITLE_HEIGHT));
        let playback_bar = panel("playback-bar", Some(BAR_HEIGHT));
        let side_pane_panel = panel("side-pane", None);
        let other_section = panel("other-section", None);
        let collapse = Rc::<RefCell<HeaderCollapse>>::default();
        let heading = cx.new(|cx| {
            let title = cx.focus_handle();
            Heading { collapse: collapse.clone(), title, theme }
        });
        let height = |collapse| GpuiLibraryHeading::height(None, collapse, cx);
        let over_grid = AlbumGridHeading::new(
            move |cx| {
                let side_pane = side_pane.clone();
                let direction = TextDirection::translated(strings.read(cx));
                let heading = heading.clone().into_any_element();
                GpuiHeadingBesidePane { side_pane, full_width: false, direction, heading }
                    .into_any_element()
            },
            collapse.clone(),
            height(0.),
            height(1.),
        );
        grid.update(cx, |grid, cx| grid.set_heading(over_grid, cx));
        let library = cx.new(|_| LibrarySection { grid });
        Self {
            side_pane_open: false,
            other_section_shown: false,
            library,
            collapse,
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
        direction: TextDirection,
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
            direction,
            theme,
        }
    }
}
