//! The album grid over the preview's albums. With the pointer on it, the grid holds more albums
//! than fit, so its scroll thumb shows.

use std::{rc::Rc, sync::Arc};

use bae_gpui::MainWindowLayoutState;
use bae_gpui_album_grid::{AlbumGridHost, AlbumGridLook, AlbumGridStores, GpuiAlbumGrid};
use bae_gpui_bae_kit::{
    diagnostics::BugReports, theme::GpuiWindowTheme, BridgeCoverImageSource, BridgeSortField,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{AlbumGrouping, ImageStore, Library, PreparedLibrary};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{FakeAppHandle, FakeBridgeHost, FakeImages};
use bae_gpui_fixtures::library::{self as fixture, Listing};
use bae_gpui_services::{
    album_grid_selection::AlbumGridSelection, app_error_alert::AppErrorAlert,
    browse_list_slot::BrowseListSlot, drag_payload::DragSession, ui_store::UiStore,
    user_defaults_codable::BrowseSortPreferences,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    div, point, px, AnyElement, AnyWindowHandle, App, AppContext, Context, Empty, Entity,
    FocusHandle, HeadlessAppContext, IntoElement, ParentElement, Render, Styled, Window,
};

use crate::{
    gpui_picture_sections,
    scenes::{board_picture_bytes, component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.album-grid.default", |w, cx| draw(4, w, cx)),
    component("gpui.component.album-grid.pointer-over", |w, cx| draw(8, w, cx)),
];

struct Sheet {
    grid: Entity<GpuiAlbumGrid<FakeImages>>,
    stack: Entity<Presentations>,
    focus: FocusHandle,
}

impl Render for Sheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content =
            div().size_full().relative().child(self.grid.clone()).child(self.stack.clone());
        focus::window_root(content, &self.focus)
    }
}

fn draw(albums: usize, window: &mut Window, cx: &mut App) -> AnyElement {
    let sheet =
        window.use_keyed_state("album-grid-sheet", cx, |window, cx| sheet(albums, window, cx));
    preview(div().size_full().child(sheet))
}

/// The grid over the first `shown` of the boards' albums.
fn sheet(shown: usize, window: &mut Window, cx: &mut Context<Sheet>) -> Sheet {
    let look = BaeShotLook::COMPONENT;
    let mut albums = fixture::albums();
    albums.truncate(shown);
    // The preview's Copper Sky has no year.
    albums[3].album.year = None;
    let host = FakeBridgeHost::empty_device();
    let line = host.line.clone();
    let images = Arc::new(FakeImages::new(line.clone()));
    for image in albums.iter().filter_map(|row| row.album.cover.as_ref()) {
        let source = BridgeCoverImageSource::Library { image: image.clone() };
        images.answer_picture_at_every_size(&source, Ok(Some(board_picture_bytes(&image.id))));
    }
    let images = ImageStore::new(images, cx.background_executor().clone());
    gpui_picture_sections::stage(line, images.clone(), cx);

    let library = fixture::listing(Listing { albums, ..Listing::default() });
    let handle = host.prepared(Arc::new(library)).open(false).expect("the fake library opens");
    let reporter = BugReports::new(Arc::new(RecordingBugReporter::default()));
    let library: Rc<Library<FakeAppHandle>> = Rc::new(Library::new(handle, reporter));
    let unanswered = UnansweredCount::default();
    let settings = std::env::temp_dir().join("bae-gpui-album-grid-shot");
    let preferences = BrowseSortPreferences::new(&settings);
    let sort = preferences.read::<BridgeSortField>().expect("the sort preferences read");
    let reads = library.clone();
    let (slot, list) = BrowseListSlot::new(
        preferences,
        sort,
        move |sort| reads.album_list(sort, AlbumGrouping { by_artist: false }),
        unanswered.clone(),
        |error| panic!("{error}"),
        cx,
    );
    slot.update(cx, |slot, cx| slot.show(cx));

    let theme = GpuiWindowTheme::fixed(look.theme(), cx);
    let strings = cx.new(|_| look.strings());
    let focus_handle = cx.focus_handle();
    let stack = cx.new(|cx| {
        Presentations::new(focus_handle.clone(), theme.clone(), strings.clone(), true, window, cx)
    });
    let alert = cx.new(AppErrorAlert::new);
    let ui = cx.new(|cx| UiStore::new(alert, cx));
    let selection = cx.new(|_| AlbumGridSelection::default());
    let side_pane = MainWindowLayoutState::new(false).side_pane();
    let stores = AlbumGridStores::new(
        list,
        slot,
        selection,
        ui,
        Rc::new(DragSession::default()),
        stack.clone(),
        side_pane,
    );
    let grid_look = AlbumGridLook::new(images, strings, theme);
    let host = AlbumGridHost::new(
        |_, _, _| unreachable!("a shot runs no command"),
        |_, _, _, cx: &mut App| cx.new(|_| Empty),
        |error| panic!("{error}"),
    );
    let grid =
        cx.new(|cx| GpuiAlbumGrid::new(stores, grid_look, library, unanswered, host, window, cx));
    Sheet { grid, stack, focus: focus_handle }
}

/// Settle the grid, then put the pointer on the space at its leading edge, over no card. Settling
/// moves the pointer off the window, so the pointer moves after it.
pub(super) fn settle_pointer_over(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
) -> gpui::Result<()> {
    gpui_picture_sections::settle(cx, window)?;
    cx.update_window(window, |_, window, cx| {
        window.simulate_mouse_move(point(px(4.), window.viewport_size().height / 2.), cx);
    })
}
