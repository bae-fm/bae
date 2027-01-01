use std::{path::PathBuf, rc::Rc, time::SystemTime};

use bae_gpui_app_test_support::WindowStep;
use bae_gpui_bae_kit::strings::DesktopTimeZone;
use bae_gpui_bae_kit_services::{DeviceTimeZone, LibrarySessionHandle};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{fake_config, FakeReleaseEditor};
use bae_gpui_fixtures::storage::StorageBoard;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert, desktop_services::DesktopServices, output_store::OutputStore,
    outputs::Outputs, settings_navigation::SettingsNavigation, ui_store::UiStore,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_storage_manager::{
    ChooseFolder, GpuiStorageWindow, StorageWindowApp, StorageWindowLibrary,
};
use bae_gpui_test_support::panicking_bug_reports;
use gpui::{
    div, px, AnyElement, AnyWindowHandle, App, AppContext, Context, Decorations,
    HeadlessAppContext, IntoElement, ParentElement, Render, Styled, Tiling, Window,
};

use crate::{
    scenes::{component, ComponentDraw},
    storage_preview::{library_settling, preview_library, settle_library},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 6] = [
    component("gpui.component.storage-window.release-list", |w, cx| {
        draw(Some(StorageBoard::preview), w, cx)
    }),
    component("gpui.component.storage-window.inspector-open", |w, cx| {
        draw(Some(StorageBoard::preview), w, cx)
    }),
    component("gpui.component.storage-window.filtered", |w, cx| {
        draw(Some(StorageBoard::preview_filtered), w, cx)
    }),
    component("gpui.component.storage-window.no-matches", |w, cx| {
        draw(Some(StorageBoard::preview_empty), w, cx)
    }),
    component("gpui.component.storage-window.no-releases", |w, cx| {
        draw(Some(StorageBoard::preview_empty), w, cx)
    }),
    component("gpui.component.storage-window.no-library", |w, cx| draw(None, w, cx)),
];

/// The root of a window scene, which draws the window: the window marks its own frames.
pub(super) struct OwnFrame(pub(super) ComponentDraw);

impl Render for OwnFrame {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        (self.0)(window, cx)
    }
}

/// What a person does in the window before the picture of `scene`.
fn steps(scene: &str) -> &'static [WindowStep] {
    match scene.strip_prefix("gpui.component.storage-window.") {
        Some("inspector-open") => &[WindowStep::DoublePress("Glass Harbor")],
        Some("filtered") => &[
            WindowStep::Click("Cloud"),
            WindowStep::Click("Filter"),
            WindowStep::Type("harbor"),
            WindowStep::Key("escape"),
        ],
        Some("no-matches") => {
            &[WindowStep::Click("Filter"), WindowStep::Type("zzz"), WindowStep::Key("escape")]
        }
        Some("no-releases") => &[WindowStep::Click("Cloud")],
        _ => &[],
    }
}

/// Settle the window of `scene`, which draws its own caption as on a desktop with client
/// decorations, after its steps.
pub(super) fn settle(
    scene: &str,
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
) -> gpui::Result<()> {
    cx.simulate_window_decorations_change(
        window,
        Decorations::Client { tiling: Tiling::default() },
    );
    let settling = library_settling(cx);
    settle_library(&settling, cx, window)?;
    for step in steps(scene) {
        cx.update_window(window, |_, window, cx| step.perform(window, cx))?;
        settle_library(&settling, cx, window)?;
    }
    Ok(())
}

/// The window over the library of `board`'s releases, or with no library open.
fn draw(board: Option<fn() -> StorageBoard>, window: &mut Window, cx: &mut App) -> AnyElement {
    let library = board.map(|board| preview_library(board, window, cx));
    let shown = window.use_keyed_state("storage-window", cx, |window, cx| {
        let (strings, theme) = match &library {
            Some(library) => (library.chips.strings.clone(), library.chips.theme.clone()),
            None => (
                cx.new(|_| BaeShotLook::strings()),
                bae_gpui_bae_kit::theme::GpuiWindowTheme::fixed(BaeShotLook::theme(), cx),
            ),
        };
        let alert = cx.new(AppErrorAlert::new);
        let app = StorageWindowApp {
            strings,
            theme,
            bundled_fonts: true,
            alert: alert.clone(),
            report_bug: Rc::new(|bug| panic!("{bug}")),
        };
        let view = cx.new(|cx| GpuiStorageWindow::new(app, window, cx));
        let Some(library) = &library else { return view };
        let handle = library.handle.clone();
        let inspector = handle.clone();
        let seed = library.library.seed.as_ref().expect("the fake library opens with a seed");
        let save_preset = seed.saving.last_save_preset.clone();
        let time_zone = DeviceTimeZone::default();
        time_zone.set(Some(DesktopTimeZone::UTC));
        let time_zone = cx.new(|_| time_zone);
        let choose_folder: ChooseFolder = Rc::new(|_, _, _, _| Some(Ok(())));
        let parts = StorageWindowLibrary {
            inspector_reads: Box::new(move || inspector.storage_reads()),
            release_editor: std::sync::Arc::new(FakeReleaseEditor::new(library.host.line.clone())),
            sync: LibrarySessionHandle::sync(handle.as_ref()),
            downloads: handle.downloads(),
            outputs: cx.new(|_| Outputs::new(handle.outputs(), panicking_bug_reports())),
            home: library.chips.home.clone(),
            config: cx.new(|_| fake_config("storage")),
            last_save_preset: cx.new(|_| save_preset),
            time_zone,
            outbox: library.chips.outbox.clone(),
            download_store: library.chips.downloads.clone(),
            output_store: cx.new(|_| OutputStore::default()),
            ui: cx.new(|cx| UiStore::new(alert, cx)),
            settings: cx.new(|_| SettingsNavigation::default()),
            open_settings: Rc::new(|_, _| {}),
            choose_folder,
            show_in_file_manager: Rc::new(|_, _, _| panic!("a shot shows no file")),
            preferences: PathBuf::from("no-saved-columns"),
            clock: Rc::new(|| SystemTime::UNIX_EPOCH),
        };
        let images = library.images();
        let (manager, unanswered) = (library.manager(), library.unanswered());
        view.update(cx, |view, cx| {
            view.open_library(manager, images, unanswered, parts, window, cx)
        });
        view
    });
    div().w(px(1100.)).h(px(452.)).child(shown.read(cx).clone()).into_any_element()
}
