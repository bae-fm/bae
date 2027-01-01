use std::rc::Rc;

use bae_gpui_bae_kit::{theme::GpuiWindowTheme, BridgeImportDestination, LibraryHome};
use bae_gpui_bae_kit_store::RingShare;
use bae_gpui_components::GpuiProgressRing;
use bae_gpui_release_editing::{
    BarWait, GpuiIdentifyBar, GpuiImportDestination, IdentifyBarEnd, ImportAction, ImportCommit,
    ReleaseSave,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    div, px, AnyElement, AnyView, App, AppContext, IntoElement, ParentElement, Styled, Window,
};

use crate::{
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 8] = [
    component("gpui.component.identify-bar.import", |window, cx| {
        bar(import(0, None, false, window, cx), None, window, cx)
    }),
    component("gpui.component.identify-bar.import-to-the-cloud", |window, cx| {
        bar(import(0, Some(BridgeImportDestination::Cloud), false, window, cx), None, window, cx)
    }),
    component("gpui.component.identify-bar.import-unnamed-rows", |window, cx| {
        bar(import(2, None, false, window, cx), None, window, cx)
    }),
    component("gpui.component.identify-bar.retry", |window, cx| {
        bar(import(0, None, true, window, cx), None, window, cx)
    }),
    component("gpui.component.identify-bar.nothing-to-import", |window, cx| {
        let end = IdentifyBarEnd::Import(ImportCommit {
            untitled_tracks: 0,
            destination: None,
            action: None,
        });
        bar(end, None, window, cx)
    }),
    component("gpui.component.identify-bar.save", |window, cx| bar(save(false), None, window, cx)),
    component("gpui.component.identify-bar.save-changed", |window, cx| {
        bar(save(true), None, window, cx)
    }),
    component("gpui.component.identify-bar.save-reading", |window, cx| {
        bar(save(true), Some("Reading Low Tide Hours (2019 rip).flac…"), window, cx)
    }),
];

fn import(
    untitled_tracks: u32,
    destination: Option<BridgeImportDestination>,
    retry: bool,
    window: &mut Window,
    cx: &mut App,
) -> IdentifyBarEnd {
    let strings = BaeShotLook::strings();
    IdentifyBarEnd::Import(ImportCommit {
        untitled_tracks,
        destination: destination.map(|destination| GpuiImportDestination {
            control: GpuiImportDestination::control("import-to", &cx.focus_handle(), &strings),
            home: LibraryHome::Cloud,
            destination,
            stack: stack(window, cx),
            select: Rc::new(|_, _, _| {}),
        }),
        action: Some(ImportAction { retry, enabled: true, import: Rc::new(|_, _| {}) }),
    })
}

fn save(changed: bool) -> IdentifyBarEnd {
    let save = ReleaseSave { changed, cancel: Rc::new(|_, _| {}), save: Rc::new(|_, _| {}) };
    IdentifyBarEnd::Save { save, enabled: true }
}

/// The ring of a save that has measured 40% of the release's audio.
fn measured_ring(window: &mut Window, cx: &mut App) -> AnyView {
    let ring = window.use_keyed_state("identify-bar-ring", cx, |_, cx| {
        let theme = GpuiWindowTheme::fixed(BaeShotLook::theme(), cx);
        cx.new(|cx| {
            let mut ring = GpuiProgressRing::new(theme, cx);
            ring.show(RingShare::Fixed(0.4), cx);
            ring
        })
    });
    ring.read(cx).clone().into()
}

/// The bar in the board's 640 px box. A file being read turns the identify controls off.
fn bar(
    end: IdentifyBarEnd,
    reading: Option<&'static str>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let wait = reading
        .map(|reading| BarWait { ring: measured_ring(window, cx), words: Some(reading.into()) });
    let bar = GpuiIdentifyBar {
        id: "identify-bar".into(),
        identify_enabled: wait.is_none(),
        wait,
        automatic: Rc::new(|_, _| {}),
        search: Rc::new(|_, _| {}),
        metadata: Rc::new(|_, _, _| {}),
        stack: stack(window, cx),
        end,
        theme: BaeShotLook::theme(),
    }
    .element(&BaeShotLook::strings(), window, cx);
    preview(div().w(px(640.)).child(bar)).into_any_element()
}
