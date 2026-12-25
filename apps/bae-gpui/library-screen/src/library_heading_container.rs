//! The view of the Library's heading, apart from what the Library shows under it. The Library
//! caches it at its height until it changes, except over the albums' grid, which places it and
//! draws it in each of its draws.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_album_grid::{
    AlbumGridHeading, GpuiHeadingBesidePane, GpuiHeadingControls, GpuiHeadingControlsShape,
    GpuiLibraryHeading,
};
use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeConfig,
};
use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, MeasuredHeight, Presentations};
use bae_gpui_components::SidePaneMotion;
use bae_gpui_library_kit::LibraryBrowseSession;
use bae_gpui_page_heading::{GpuiLibraryBack, LibraryPageScrolls};
use bae_gpui_picture_gallery::PictureServices;
use bae_gpui_services::{
    header_collapse::HeaderCollapse,
    ui_store::{LibraryBrowserMode, UiStore},
};
use bae_gpui_sort_pills::sort_row_height;
use gpui::{
    div, AnyElement, AnyView, App, Context, Entity, FocusHandle, IntoElement, ParentElement,
    Render, StyleRefinement, Styled, Window,
};

use crate::heading_controls::{group_by_artist, sort_row, view_title, SortFailures};

/// What the heading stands over.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum HeadingOver {
    /// The albums, the artists or the composers.
    View(LibraryBrowserMode),
    /// A person's or a work's page, which the heading only goes back from.
    Page,
}

/// The stores of the open library that the heading shows and changes.
pub(crate) struct LibraryHeadingStores {
    session: Entity<LibraryBrowseSession>,
    config: Entity<BridgeConfig>,
    stack: Entity<Presentations>,
    scrolls: Entity<LibraryPageScrolls>,
    page_collapse: Rc<RefCell<HeaderCollapse>>,
    albums_collapse: Rc<RefCell<HeaderCollapse>>,
    side_pane: Rc<SidePaneMotion>,
}

impl LibraryHeadingStores {
    /// `scrolls` and `page_collapse` say how far the heading has collapsed over the artists or
    /// the composers, `albums_collapse` is what the albums' grid writes of it, and `side_pane`
    /// is the clock of the window's side pane, which the albums' heading moves on.
    pub(crate) fn new(
        session: Entity<LibraryBrowseSession>,
        config: Entity<BridgeConfig>,
        stack: Entity<Presentations>,
        scrolls: Entity<LibraryPageScrolls>,
        page_collapse: Rc<RefCell<HeaderCollapse>>,
        albums_collapse: Rc<RefCell<HeaderCollapse>>,
        side_pane: Rc<SidePaneMotion>,
    ) -> Self {
        Self { session, config, stack, scrolls, page_collapse, albums_collapse, side_pane }
    }
}

/// The Library's heading: Back, the view's name and its controls.
pub(crate) struct GpuiLibraryHeadingContainer {
    session: Entity<LibraryBrowseSession>,
    ui: Entity<UiStore>,
    /// Whether the library spans the window, as the config says. The heading keeps the value
    /// because a view that reads the config as it draws is drawn again for each setting.
    full_width: bool,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    page_collapse: Rc<RefCell<HeaderCollapse>>,
    albums_collapse: Rc<RefCell<HeaderCollapse>>,
    side_pane: Rc<SidePaneMotion>,
    back: Entity<GpuiLibraryBack>,
    over: HeadingOver,
    title_focus: FocusHandle,
    group_focus: FocusHandle,
    /// What the heading last laid out at, forgotten when it changes.
    height: MeasuredHeight,
}

impl GpuiLibraryHeadingContainer {
    pub(crate) fn new<P, I: ImageCore>(
        stores: LibraryHeadingStores,
        pictures: &PictureServices<P, I>,
        back: Entity<GpuiLibraryBack>,
        cx: &mut Context<Self>,
    ) -> Self {
        let LibraryHeadingStores {
            session,
            config,
            stack,
            scrolls,
            page_collapse,
            albums_collapse,
            side_pane,
        } = stores;
        let (ui, strings, theme) =
            (pictures.ui().clone(), pictures.strings().clone(), pictures.theme().clone());
        cx.observe(&session, |_, _, cx| cx.notify()).detach();
        {
            let session = session.read(cx);
            let (albums, list, composers, artists) = (
                session.albums().0.clone(),
                session.albums().1.clone(),
                session.composers().0.clone(),
                session.artists().0.clone(),
            );
            cx.observe(&albums, |_, _, cx| cx.notify()).detach();
            // The heading collapses over the grid only while the list has albums.
            cx.observe(&list, |_, _, cx| cx.notify()).detach();
            cx.observe(&composers, |_, _, cx| cx.notify()).detach();
            cx.observe(&artists, |_, _, cx| cx.notify()).detach();
        }
        cx.observe(&scrolls, |_, _, cx| cx.notify()).detach();
        // The view's name says whether its menu, which the stack keeps, is open.
        cx.observe(&stack, |_, _, cx| cx.notify()).detach();
        // A change can move the heading's height, such as a step of its collapse.
        cx.observe_self(|heading, _| heading.height.forget()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&config, |heading, config, cx| {
            let full_width = config.read(cx).library_full_width;
            if heading.full_width != full_width {
                heading.full_width = full_width;
                cx.notify();
            }
        })
        .detach();
        let full_width = config.read(cx).library_full_width;
        Self {
            session,
            ui,
            full_width,
            stack,
            strings,
            theme,
            page_collapse,
            albums_collapse,
            side_pane,
            back,
            over: HeadingOver::View(LibraryBrowserMode::Albums),
            title_focus: cx.focus_handle(),
            group_focus: cx.focus_handle(),
            height: MeasuredHeight::default(),
        }
    }

    /// `heading` as the Library embeds it: cached until it changes, and over the albums moved
    /// as the side pane moves.
    pub(crate) fn embedded(heading: &Entity<Self>, cx: &App) -> AnyElement {
        let this = heading.read(cx);
        let cached = this.height.cached(heading, StyleRefinement::default().w_full());
        this.beside_pane(cached, cx)
    }

    /// `heading` as the albums' grid places it at its top, which draws it in each of its draws.
    pub(crate) fn over_grid(heading: &Entity<Self>, cx: &App) -> AlbumGridHeading {
        let shape = controls_shape(LibraryBrowserMode::Albums);
        let height = |collapse| GpuiLibraryHeading::height(Some(shape), collapse, cx);
        let collapse = heading.read(cx).albums_collapse.clone();
        let heading = heading.clone();
        AlbumGridHeading::new(
            move |cx| {
                let this = heading.read(cx);
                // The grid gives it its height, so no draw waits for a measured one.
                this.height.forget();
                this.beside_pane(AnyView::from(heading.clone()).into_any_element(), cx)
            },
            collapse,
            height(0.),
            height(1.),
        )
    }

    fn beside_pane(&self, heading: AnyElement, cx: &App) -> AnyElement {
        match self.over {
            // The albums move to their new places as the side pane does, and the heading
            // stays in line with the first column.
            HeadingOver::View(LibraryBrowserMode::Albums) => {
                let side_pane = self.side_pane.clone();
                let full_width = self.full_width;
                let direction = TextDirection::translated(self.strings.read(cx));
                GpuiHeadingBesidePane { side_pane, full_width, direction, heading }
                    .into_any_element()
            }
            HeadingOver::View(LibraryBrowserMode::Artists | LibraryBrowserMode::Composers)
            | HeadingOver::Page => heading,
        }
    }

    /// Stand over `over`.
    pub(crate) fn stand_over(&mut self, over: HeadingOver, cx: &mut Context<Self>) {
        if self.over != over {
            self.over = over;
            cx.notify();
        }
    }

    /// The controls of the view `mode`, after its name.
    fn controls(
        &mut self,
        mode: LibraryBrowserMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiHeadingControls {
        let theme = self.theme.read(cx).theme();
        let failures = SortFailures { ui: self.ui.clone(), strings: self.strings.clone() };
        let row = div().flex().items_center().gap(ThemeSpace::RELATED);
        let session = self.session.read(cx);
        let controls = match mode {
            LibraryBrowserMode::Albums => {
                let slot = session.albums().0.clone();
                row.child(group_by_artist(
                    &self.session,
                    &self.group_focus,
                    &self.strings,
                    theme,
                    cx,
                ))
                .child(sort_row(&slot, failures, &self.stack, theme, window, cx))
            }
            LibraryBrowserMode::Composers => {
                let slot = session.composers().0.clone();
                row.child(sort_row(&slot, failures, &self.stack, theme, window, cx))
            }
            LibraryBrowserMode::Artists => {
                let slot = session.artists().0.clone();
                row.child(sort_row(&slot, failures, &self.stack, theme, window, cx))
            }
        };
        GpuiHeadingControls { row: controls.into_any_element(), shape: controls_shape(mode) }
    }

    /// The heading's row.
    fn row(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.theme.read(cx).theme();
        let HeadingOver::View(mode) = self.over else {
            return GpuiLibraryHeading::Back(self.back.clone().into_any_element()).element(theme);
        };
        let has_back = self.session.read(cx).back_step(mode, cx).is_some();
        let back = has_back.then(|| self.back.clone().into_any_element());
        let title =
            view_title(mode, &self.title_focus, &self.ui, &self.stack, &self.strings, window, cx);
        let controls = Some(self.controls(mode, window, cx));
        let collapse = match mode {
            LibraryBrowserMode::Albums => {
                // At its full size while something else stands in the grid's place.
                let list = self.session.read(cx).albums().1.read(cx);
                match list.initial_error().is_none() && list.position_count() > 0 {
                    true => self.albums_collapse.clone(),
                    false => Rc::default(),
                }
            }
            LibraryBrowserMode::Artists | LibraryBrowserMode::Composers => {
                self.page_collapse.clone()
            }
        };
        let full_width = self.full_width;
        GpuiLibraryHeading::Titled { back, title, controls, full_width, collapse }.element(theme)
    }
}

/// The shape of the controls of the view `mode`: the sort row, after the *Group
/// by artist* checkbox over the albums.
fn controls_shape(mode: LibraryBrowserMode) -> GpuiHeadingControlsShape {
    GpuiHeadingControlsShape {
        height: sort_row_height(),
        holds_checkbox: mode == LibraryBrowserMode::Albums,
    }
}

impl Render for GpuiLibraryHeadingContainer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let row = self.row(window, cx);
        let measure = self.height.measure_for_the_next_draw(cx).absolute().size_full();
        div().relative().w_full().child(row).child(measure)
    }
}
