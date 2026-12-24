//! The albums view: the album grid, or what stands in its place.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_album_grid::{
    AlbumCardCommand, AlbumGridHost, AlbumGridLook, AlbumGridScrolled, AlbumGridStores,
    GpuiAlbumGrid,
};
use bae_gpui_album_page::{AlbumPageParts, GpuiAlbumPanelContainer};
use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiWindowTheme, BridgeConfig, BridgeError};
use bae_gpui_bae_kit_services::{
    AlbumWrites, Downloads, ImageCore, ImageStore, Library, LibraryCalls, LibrarySessionHandle,
    ReleaseEditor, Sync,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_library_kit::{
    delete_album_confirmation, list_read_failure, LibraryBrowseSession, LibraryEmptyState,
    QueueActions, ReadFailureFocus,
};
use bae_gpui_services::{
    drag_payload::DragSession,
    header_collapse::HeaderCollapse,
    outputs::OutputCalls,
    track_save::TrackSave,
    ui_store::{self, LibraryBrowserMode, UiStore},
};
use gpui::{
    div, App, AppContext, Context, Entity, IntoElement, Render, Styled, Task, WeakEntity, Window,
};

/// The stores of the open library that the albums view shows and changes.
pub(crate) struct LibraryAlbumsStores {
    session: Entity<LibraryBrowseSession>,
    ui: Entity<UiStore>,
    config: Entity<BridgeConfig>,
    stack: Entity<Presentations>,
    drag: Rc<DragSession>,
    unanswered: UnansweredCount,
}

impl LibraryAlbumsStores {
    pub(crate) fn new(
        session: Entity<LibraryBrowseSession>,
        ui: Entity<UiStore>,
        config: Entity<BridgeConfig>,
        stack: Entity<Presentations>,
        drag: Rc<DragSession>,
        unanswered: UnansweredCount,
    ) -> Self {
        Self { session, ui, config, stack, drag, unanswered }
    }
}

/// The albums view of the Library: the album grid, or, before core answers, nothing, a failed
/// read's notice or the empty library's message.
pub(crate) struct GpuiLibraryAlbums<H: LibrarySessionHandle, I: ImageCore> {
    session: Entity<LibraryBrowseSession>,
    ui: Entity<UiStore>,
    stack: Entity<Presentations>,
    library: Rc<Library<H>>,
    queue: Rc<QueueActions<H>>,
    unanswered: UnansweredCount,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    grid: Entity<GpuiAlbumGrid<I>>,
    empty: Entity<LibraryEmptyState>,
    /// How far the heading over the grid has collapsed, as the grid is scrolled.
    collapse: Rc<RefCell<HeaderCollapse>>,
    failure_focus: ReadFailureFocus,
    /// The read of what the last Play of albums plays, which another such Play drops.
    play: Option<Task<()>>,
}

/// What the view draws with.
pub(crate) struct LibraryAlbumsLook<I> {
    images: ImageStore<I>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
}

impl<I> LibraryAlbumsLook<I> {
    pub(crate) fn new(
        images: ImageStore<I>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
    ) -> Self {
        Self { images, strings, theme }
    }
}

impl<H: LibrarySessionHandle + LibraryCalls, I: ImageCore> GpuiLibraryAlbums<H, I> {
    /// `album_page` is what the page of the open album reads and draws with, and
    /// `open_key_settings` opens the settings where a person adds their Discogs key.
    pub(crate) fn new<C, E, R, S, D>(
        stores: LibraryAlbumsStores,
        look: LibraryAlbumsLook<I>,
        library: Rc<Library<H>>,
        queue: Rc<QueueActions<H>>,
        album_page: Rc<AlbumPageParts<H, C, E, R, S, D, I>>,
        open_key_settings: impl Fn(&mut Window, &mut App) + 'static,
        on_cancel_error: impl Fn(BridgeError) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self
    where
        C: OutputCalls,
        E: TrackSave,
        R: ReleaseEditor,
        S: Sync,
        D: Downloads,
    {
        let LibraryAlbumsStores { session, ui, config, stack, drag, unanswered } = stores;
        let LibraryAlbumsLook { images, strings, theme } = look;
        let (slot, list, selection) = {
            let session = session.read(cx);
            let (slot, list) = session.albums();
            (slot.clone(), list.clone(), session.album_selection().clone())
        };
        let view = cx.weak_entity();
        let host = AlbumGridHost::new(
            move |command, window, cx| Self::run(&view, command, window, cx),
            move |album, rows, window, cx| {
                let parts = album_page.clone();
                let album = album.to_owned();
                cx.new(|cx| GpuiAlbumPanelContainer::new(parts, album, rows, window, cx)).into()
            },
            on_cancel_error,
        );
        let grid = {
            let stores = AlbumGridStores::new(
                list.clone(),
                slot,
                selection,
                ui.clone(),
                drag,
                stack.clone(),
            );
            let look = AlbumGridLook::new(images, strings.clone(), theme.clone());
            let library = library.clone();
            let unanswered = unanswered.clone();
            cx.new(|cx| GpuiAlbumGrid::new(stores, look, library, unanswered, host, window, cx))
        };
        let empty = cx.new(|cx| {
            LibraryEmptyState::new(
                LibraryBrowserMode::Albums,
                session.clone(),
                ui.clone(),
                config.clone(),
                strings.clone(),
                theme.clone(),
                open_key_settings,
                cx,
            )
        });
        let collapse = Rc::<RefCell<HeaderCollapse>>::default();
        let scrolled = collapse.clone();
        cx.subscribe(&grid, move |_, _, event: &AlbumGridScrolled, cx| {
            if scrolled.borrow_mut().update(event.0).is_some() {
                cx.notify();
            }
        })
        .detach();
        // The last album can leave the list with no grid to see it go, so no album stays open.
        cx.observe(&list, |view, list, cx| {
            let list = list.read(cx);
            if list.count().is_some() && list.position_count() == 0 {
                view.ui.update(cx, |ui, cx| ui.select_album(None, cx));
            }
            cx.notify();
        })
        .detach();
        cx.observe(&config, |view, config, cx| {
            let full_width = config.read(cx).library_full_width;
            view.grid.update(cx, |grid, cx| grid.set_full_width(full_width, cx));
        })
        .detach();
        cx.observe(&ui, |view, ui, cx| {
            let open = ui.read(cx).side_pane().0;
            view.grid.update(cx, |grid, _| grid.set_side_pane_open(open));
        })
        .detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        let full_width = config.read(cx).library_full_width;
        let side_pane_open = ui.read(cx).side_pane().0;
        grid.update(cx, |grid, cx| {
            grid.set_full_width(full_width, cx);
            grid.set_side_pane_open(side_pane_open);
        });
        Self {
            session,
            ui,
            stack,
            library,
            queue,
            unanswered,
            strings,
            theme,
            grid,
            empty,
            collapse,
            failure_focus: ReadFailureFocus {
                retry: cx.focus_handle(),
                details: cx.focus_handle(),
            },
            play: None,
        }
    }

    /// How far the heading over the view has collapsed: as far as the grid is scrolled, and not
    /// at all while something else stands in the grid's place.
    pub(crate) fn collapse(&self, cx: &App) -> Rc<RefCell<HeaderCollapse>> {
        let list = self.session.read(cx).albums().1.read(cx);
        match list.initial_error().is_none() && list.position_count() > 0 {
            true => self.collapse.clone(),
            false => Rc::default(),
        }
    }

    /// Run what a person picked from a card's menu.
    fn run(view: &WeakEntity<Self>, command: AlbumCardCommand, window: &mut Window, cx: &mut App) {
        // A released view has no grid whose cards have a menu.
        drop(view.update(cx, |view, cx| match command {
            AlbumCardCommand::Play(albums) => {
                view.play = Some(view.queue.play_albums(albums, window, cx));
            }
            AlbumCardCommand::AddToQueue(albums) => {
                view.queue.add_albums_to_queue(albums, window, cx);
            }
            AlbumCardCommand::AddNext(albums) => view.queue.add_albums_next(albums, window, cx),
            AlbumCardCommand::Delete(album) => view.ask_to_delete(album, window, cx),
        }));
    }

    fn ask_to_delete(&mut self, album: String, window: &mut Window, cx: &mut Context<Self>) {
        let strings = self.strings.read(cx);
        let library = self.library.clone();
        let (ui, words, unanswered) =
            (self.ui.clone(), self.strings.clone(), self.unanswered.clone());
        let request = delete_album_confirmation(strings, move |window, cx| {
            delete_album(&library, album.clone(), &ui, &words, &unanswered, window, cx);
        });
        self.stack.update(cx, |stack, cx| stack.open_alert(request, window, cx));
    }
}

/// Delete `album`. A delete that fails leaves the album in the library and says why.
fn delete_album<H: LibrarySessionHandle>(
    library: &Library<H>,
    album: String,
    ui: &Entity<UiStore>,
    strings: &Entity<Strings>,
    unanswered: &UnansweredCount,
    window: &mut Window,
    cx: &mut App,
) {
    let writes = library.album_writes();
    let mut command = unanswered.command();
    let (ui, strings) = (ui.clone(), strings.clone());
    let window = window.window_handle().window_id();
    cx.spawn(async move |cx| {
        let deleted = command.run(writes.delete_album(album)).await;
        if let Err(error) = deleted {
            cx.update(|cx| {
                let title = text!(strings.read(cx), Localizable, "Delete failed").into_owned();
                ui_store::show_error(&ui, &strings, window, &error, Some(title), cx);
            });
        }
    })
    .detach();
}

impl<H: LibrarySessionHandle + LibraryCalls, I: ImageCore> Render for GpuiLibraryAlbums<H, I> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let list = self.session.read(cx).albums().1.clone();
        let read = list.read(cx);
        if let Some(error) = read.initial_error().cloned() {
            return list_read_failure(
                "library-albums-failure",
                &list,
                &error,
                &self.failure_focus,
                &self.stack,
                &self.strings,
                theme,
                cx,
            );
        }
        match (read.count().is_some(), read.position_count()) {
            // The first page is a local read; nothing shows until it lands.
            (false, _) => div().size_full().into_any_element(),
            (true, 0) => self.empty.clone().into_any_element(),
            (true, _) => self.grid.clone().into_any_element(),
        }
    }
}
