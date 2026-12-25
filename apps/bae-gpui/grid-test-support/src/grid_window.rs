//! A test window with the album grid over a library, and the stack that shows
//! the grid's menus.

use std::{
    cell::{Cell, RefCell},
    path::Path,
    rc::Rc,
};

use bae_gpui::MainWindowLayoutState;
use bae_gpui_album_grid::{
    AlbumGridHost, AlbumGridListSlot, AlbumGridLook, AlbumGridScrolled, AlbumGridStores,
    GpuiAlbumGrid,
};
use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearance,
    strings::{LocalePreferences, MessageBugs, Strings},
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeAlbumAppearance, BridgeSortField,
};
use bae_gpui_bae_kit_services::{
    AlbumGrouping, ImageCore, ImageStore, Library, LibraryCalls, LibrarySessionHandle,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_components::{ErrorAlert, SidePaneMotion};
use bae_gpui_services::{
    album_grid_selection::AlbumGridSelection, app_error_alert::AppErrorAlert,
    browse_list_slot::BrowseListSlot, drag_payload::DragSession, ui_store::UiStore,
    user_defaults_codable::BrowseSortPreferences,
};
use gpui::{
    div, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Pixels, Render,
    Styled, Task, WindowAppearance, WindowHandle,
};

#[cfg(test)]
use crate::main_window_parts::MainWindowParts;

/// The view the tests draw the grid in.
pub const WIDTH: f32 = 800.;
pub const HEIGHT: f32 = 600.;

/// A window with the grid and the stack that shows its menus.
pub struct GridHost<I: ImageCore> {
    root: FocusHandle,
    pub(crate) grid: Entity<GpuiAlbumGrid<I>>,
    stack: Entity<Presentations>,
    /// Opens the app's errors on the stack.
    _error_alert: Entity<ErrorAlert>,
    #[cfg(test)]
    pub(crate) theme: Entity<GpuiWindowTheme>,
    #[cfg(test)]
    layout: Rc<MainWindowLayoutState>,
    /// The other parts of the main window, around the grid once a test of this crate stands it
    /// in the main window's layout.
    #[cfg(test)]
    pub(crate) parts: Option<MainWindowParts<I>>,
}

impl<I: ImageCore> Render for GridHost<I> {
    fn render(&mut self, window: &mut gpui::Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let shown = self.grid.clone().into_any_element();
        #[cfg(test)]
        let shown = match &self.parts {
            None => shown,
            Some(parts) => {
                parts.layout(self.layout.clone(), self.theme.read(cx).theme()).into_any_element()
            }
        };
        let content = div().size_full().relative().child(shown).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// What a grid reads its albums and covers from.
pub struct GridReads<L: LibrarySessionHandle, I: ImageCore> {
    pub library: Rc<Library<L>>,
    pub images: ImageStore<I>,
    /// Counts the reads and commands that core has not answered.
    pub unanswered: UnansweredCount,
    /// Whether the albums' list is read grouped by artist.
    pub grouped: Rc<Cell<bool>>,
}

/// A grid whose window is opening, and what it is made over.
pub struct OpeningGrid<I: ImageCore> {
    pub ui: Entity<UiStore>,
    pub slot: Entity<AlbumGridListSlot>,
    /// The side pane beside the grid.
    pub side_pane: Rc<SidePaneMotion>,
    /// The offsets the grid has scrolled to, in order.
    pub offsets: Rc<RefCell<Vec<Pixels>>>,
    pub window: Task<gpui::Result<WindowHandle<GridHost<I>>>>,
}

/// What a grid's window gives the grid's callbacks.
pub struct GridWindowParts {
    pub ui: Entity<UiStore>,
    /// The alert that shows the errors of `ui`.
    pub alert: Entity<AppErrorAlert>,
    pub stack: Entity<Presentations>,
    pub theme: Entity<GpuiWindowTheme>,
    pub strings: Entity<Strings>,
}

/// Open a window with the grid over `reads`, which keeps its sort preferences
/// in `preferences`. `host` gives the grid's callbacks.
pub fn open_grid<L, I>(
    reads: GridReads<L, I>,
    preferences: &Path,
    host: impl FnOnce(GridWindowParts) -> AlbumGridHost + 'static,
    cx: &mut App,
) -> OpeningGrid<I>
where
    L: LibrarySessionHandle + LibraryCalls,
    I: ImageCore,
{
    let GridReads { library, images, unanswered, grouped } = reads;
    let alert = cx.new(AppErrorAlert::new);
    let ui = cx.new(|cx| UiStore::new(alert.clone(), cx));
    let selection = cx.new(|_| AlbumGridSelection::default());
    let sort_preferences = BrowseSortPreferences::new(preferences);
    let sort = sort_preferences.read::<BridgeSortField>().unwrap();
    let (slot, list) = BrowseListSlot::new(
        sort_preferences,
        sort,
        {
            let library = library.clone();
            move |sort| library.album_list(sort, AlbumGrouping { by_artist: grouped.get() })
        },
        |row: &BridgeAlbumAppearance| row.album.id.clone(),
        unanswered.clone(),
        |error| panic!("{error}"),
        cx,
    );
    slot.update(cx, |slot, cx| slot.show(cx));
    let theme = GpuiWindowTheme::fixed(
        GpuiTheme::resolve(GpuiAppearance::default(), WindowAppearance::Light),
        cx,
    );
    let strings = cx.new(|_| {
        Strings::new(
            LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }.resolve(),
            MessageBugs::new(|detail| panic!("{detail}")),
        )
    });
    let drag = Rc::new(DragSession::default());
    let layout = Rc::new(MainWindowLayoutState::new(false));
    let side_pane = layout.side_pane();
    let look = AlbumGridLook::new(images, strings.clone(), theme.clone());
    let offsets = Rc::new(RefCell::new(Vec::new()));
    let window = {
        let (ui, slot, scrolled) = (ui.clone(), slot.clone(), offsets.clone());
        let side_pane = side_pane.clone();
        #[cfg(test)]
        let layout = layout.clone();
        cx.open_window(Default::default(), move |window, cx| {
            let root = cx.focus_handle();
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings.clone(), true, window, cx)
            });
            let error_alert = cx.new(|cx| {
                ErrorAlert::new(alert.clone(), stack.clone(), strings.clone(), window, cx)
            });
            let parts = GridWindowParts {
                ui: ui.clone(),
                alert,
                stack: stack.clone(),
                theme: theme.clone(),
                strings,
            };
            let host = host(parts);
            let stores =
                AlbumGridStores::new(list, slot, selection, ui, drag, stack.clone(), side_pane);
            let grid = cx
                .new(|cx| GpuiAlbumGrid::new(stores, look, library, unanswered, host, window, cx));
            cx.new(|cx| {
                cx.subscribe(&grid, move |_, _, event: &AlbumGridScrolled, _| {
                    scrolled.borrow_mut().push(event.0);
                })
                .detach();
                GridHost {
                    root,
                    grid,
                    stack,
                    _error_alert: error_alert,
                    #[cfg(test)]
                    theme,
                    #[cfg(test)]
                    layout,
                    #[cfg(test)]
                    parts: None,
                }
            })
        })
    };
    OpeningGrid { ui, slot, side_pane, offsets, window }
}
