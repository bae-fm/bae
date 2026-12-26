use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, theme::GpuiWindowTheme, BridgeAlbumLine, BridgeCreditLine,
    BridgeCreditedName, BridgeDraftAlbum, BridgeListRows,
};
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_release_editing::{AlbumSearchServices, GpuiAlbumPicker};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use gpui::{
    div, point, px, AnyElement, AnyWindowHandle, App, AppContext, Entity, HeadlessAppContext,
    IntoElement, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement,
    Pixels, PlatformInput, Point, Styled, Window,
};

use crate::{
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};

/// The album one row of the preview files under: none yet, or a library album of a title and
/// artist, which the person may have picked.
#[derive(Clone, Copy)]
enum Filed {
    New,
    Library { title: &'static str, artist: &'static str, picked: bool },
}

const LIBRARY: Filed =
    Filed::Library { title: "Low Tide Hours", artist: "Mara Quill", picked: false };
/// How far under the top of the preview the pop-up stands.
const TOP: Pixels = px(6.);

const PICKED: Filed = Filed::Library { title: "Small Hours", artist: "Tomas Brell", picked: true };

pub(super) const SCENES: [Scene<ComponentDraw>; 6] = [
    component("gpui.component.album-picker.new-album", |w, cx| draw(Filed::New, true, w, cx)),
    component("gpui.component.album-picker.library-album", |w, cx| draw(LIBRARY, true, w, cx)),
    component("gpui.component.album-picker.off", |w, cx| draw(Filed::New, false, w, cx)),
    component("gpui.component.album-picker.open-on-a-library-album", |w, cx| {
        draw(LIBRARY, true, w, cx)
    }),
    component("gpui.component.album-picker.open-on-a-new-album", |w, cx| {
        draw(Filed::New, true, w, cx)
    }),
    component("gpui.component.album-picker.open-on-a-picked-album", |w, cx| {
        draw(PICKED, true, w, cx)
    }),
];

/// Press the pop-up, which opens its choices over it, and highlight the album as it stands.
pub(super) fn settle_open(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
) -> gpui::Result<()> {
    component_settle(cx, window)?;
    // Past the *Album* label, on the pop-up's value.
    press_open(cx, window, point(px(80.), TOP + px(12.)))
}

/// Press at `position`, on a settled album pop-up, and highlight the album as it stands.
pub(super) fn press_open(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
    position: Point<Pixels>,
) -> gpui::Result<()> {
    cx.update_window(window, |_, window, cx| {
        let down = MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::none(),
            click_count: 1,
            first_mouse: false,
        };
        window.dispatch_event(PlatformInput::MouseDown(down), cx);
        let up = MouseUpEvent {
            button: MouseButton::Left,
            position,
            modifiers: Modifiers::none(),
            click_count: 1,
        };
        window.dispatch_event(PlatformInput::MouseUp(up), cx);
    })?;
    // Settling takes the pointer off the choices, which leaves none highlighted, so Down
    // highlights the first, as the board draws the menu.
    component_settle(cx, window)?;
    cx.update_window(window, |_, window, cx| {
        let down = Keystroke::parse("down").expect("an arrow key");
        window.dispatch_keystroke(down, cx);
    })?;
    component_settle(cx, window)
}

fn album(filed: Filed) -> BridgeDraftAlbum {
    match filed {
        Filed::New => BridgeDraftAlbum::New,
        Filed::Library { title, artist, picked } => {
            let name = BridgeCreditedName { name: artist.into(), join: None, link: None };
            let line = BridgeAlbumLine::TitleAndPeople {
                title: title.into(),
                artist_line: BridgeCreditLine { names: vec![name] },
            };
            let album_id = "album".into();
            if picked {
                BridgeDraftAlbum::Picked { album_id, line }
            } else {
                BridgeDraftAlbum::Named { album_id, line }
            }
        }
    }
}

/// The picker of a release that files under the library album of the identity's preview.
pub(super) fn library_album_picker(window: &mut Window, cx: &mut App) -> AnyElement {
    let stack = stack(window, cx);
    picker(LIBRARY, true, stack, window, cx).into_any_element()
}

fn picker(
    filed: Filed,
    enabled: bool,
    stack: Entity<Presentations>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<GpuiAlbumPicker> {
    let look = BaeShotLook::COMPONENT;
    let picker = window.use_keyed_state("album-picker", cx, |_, cx| {
        let open = Rc::new(|_| {
            let rows = || async { Ok(BridgeListRows::SearchAlbums { rows: Vec::new() }) };
            let page = PulledValues::new(rows, || async { Ok(()) });
            bae_gpui_bae_kit_services::album_search_rows(page, BugReports::new(Arc::new(NoBugs)))
        });
        let services = AlbumSearchServices::new(
            open,
            GpuiWindowTheme::fixed(look.theme(), cx),
            cx.new(|_| look.strings()),
            UnansweredCount::default(),
            Rc::new(|error| unreachable!("a shot cancelled no read: {error}")),
        );
        cx.new(|cx| {
            let mut picker =
                GpuiAlbumPicker::new(album(filed), services, stack, Rc::new(|_, _, _| ()), cx);
            picker.set_enabled(enabled, cx);
            picker
        })
    });
    picker.read(cx).clone()
}

fn draw(filed: Filed, enabled: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let stack = stack(window, cx);
    let shown_stack = stack.clone();
    let picker = picker(filed, enabled, stack, window, cx);
    preview(
        div().size_full().relative().flex().items_start().pt(TOP).child(picker).child(shown_stack),
    )
}

struct NoBugs;

impl bae_gpui_bae_kit::BugReporter for NoBugs {
    fn report(&self, operation: &str, _: &str, _: &bae_gpui_bae_kit::ErrorFields) {
        unreachable!("a shot reported a bug: {operation}");
    }

    fn report_panic(&self, operation: &str, panic: bae_gpui_bae_kit::PanicDetails<'_>) {
        let fields = &bae_gpui_bae_kit::ErrorFields::default();
        self.report(operation, &panic.upload_description(), fields);
    }
}
