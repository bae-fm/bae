//! The title bar over a library's stores, and the person its avatar button shows.

use std::{rc::Rc, sync::Arc};

use bae_gpui::{GpuiAvatarButton, GpuiTitleBar, PersonMenuHandlers, PersonParts, TitleBarParts};
use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeActivityLine, BridgeActivityRing, BridgeCloudHome,
    BridgeMemberRef, BridgeRingLine, BridgeSyncIndicator, BridgeSyncStatusSnapshot, BridgeSyncTone,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    ImageContent, Library, LibraryProjectionStore, PreparedLibrary, SyncStatusStore,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_components::{GpuiWindow, WindowFrame};
use bae_gpui_fake_core::{fake_alone, sync_shown, FakeBridgeHost, FakeImages, FakeLibrary};
use bae_gpui_fixtures::settings::sync_page::dropbox_location;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    ui_store::{MainSection, UiStore},
};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use bae_gpui_test_support::panicking_bug_reports;
use gpui::{
    div, AnyElement, AnyWindowHandle, App, AppContext, Entity, HeadlessAppContext, IntoElement,
    Keystroke, ParentElement, Styled, Tiling, Window,
};

use crate::{
    gpui_activity::Shown,
    gpui_cover_tile::Pictures,
    gpui_transfer_queue_rate::pauses,
    scenes::{component, preview, ComponentDraw},
};

/// The picture the boards give the person who has one.
const PICTURE: &str = "Ines Hart";

pub(super) const SCENES: [Scene<ComponentDraw>; 8] = [
    component("gpui.component.title-bar.library", |w, cx| draw(LIBRARY, w, cx)),
    component("gpui.component.title-bar.import", |w, cx| {
        draw(Row { section: MainSection::Importing, ..LIBRARY }, w, cx)
    }),
    component("gpui.component.title-bar.searching", |w, cx| {
        draw(Row { searching: true, ..LIBRARY }, w, cx)
    }),
    component("gpui.component.title-bar.moving", |w, cx| {
        draw(Row { moving: true, ..LIBRARY }, w, cx)
    }),
    component("gpui.component.title-bar.attention", |w, cx| {
        draw(Row { attention: true, ..LIBRARY }, w, cx)
    }),
    component("gpui.component.title-bar.paused", |w, cx| {
        draw(Row { held: true, ..LIBRARY }, w, cx)
    }),
    component("gpui.component.title-bar.picture", |w, cx| {
        draw(Row { picture: true, ..LIBRARY }, w, cx)
    }),
    component("gpui.component.title-bar.inactive", |w, cx| {
        draw(Row { inactive: true, ..LIBRARY }, w, cx)
    }),
];

#[derive(Clone, Copy)]
pub(super) struct Row {
    pub section: MainSection,
    /// The field has the keyboard and, in the title bar's own scene, the words the settling
    /// types.
    pub searching: bool,
    pub moving: bool,
    pub held: bool,
    pub attention: bool,
    pub picture: bool,
    pub inactive: bool,
}

/// The bar over the library, with nothing to tell.
pub(super) const LIBRARY: Row = Row {
    section: MainSection::Library,
    searching: false,
    moving: false,
    held: false,
    attention: false,
    picture: false,
    inactive: false,
};

/// The person the boards show, Ana, with a cloud home and a picture where `picture`.
pub(super) fn person(picture: bool, window: &mut Window, cx: &mut App) -> PersonParts<FakeImages> {
    let pictures = Pictures::install(cx);
    let avatar_version = picture.then(|| "1".to_owned());
    if let Some(version) = &avatar_version {
        let content = ImageContent::Avatar { member: "member-1".into(), version: version.clone() };
        let art = GpuiAvatarButton::<FakeImages>::artwork(BaeShotLook::theme());
        pictures.answer(&content, PICTURE, art, window);
    }
    let people = fake_alone(BridgeMemberRef {
        member: "member-1".into(),
        name: "Ana".into(),
        initials: "A".into(),
        avatar_version,
    });
    let sync_status = SyncStatusStore::new(cx);
    let snapshot = BridgeSyncStatusSnapshot {
        shown: sync_shown("core.sync.synced", BridgeSyncTone::Success),
        setup_running: false,
        cloud_home: BridgeCloudHome::Recorded { location: dropbox_location() },
        undone_setup: None,
    };
    sync_status.apply(snapshot, cx);
    let handlers = PersonMenuHandlers {
        set_up_cloud_home: Rc::new(|_, _| {}),
        add_device: Rc::new(|_, _| {}),
        invite: Rc::new(|_, _, _| {}),
        settings: Rc::new(|_, _| {}),
    };
    let people = cx.new(|_| Some(people));
    let self_is_admin = cx.new(|_| true);
    PersonParts::new(people, self_is_admin, sync_status, pictures.images(), handlers)
}

struct Stage {
    /// The activity store and its bars' feed.
    _activity: Shown,
    bar: GpuiTitleBar<FakeImages>,
    buttons: GpuiWindow,
}

fn draw(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let bar = bar(row, window, cx);
    preview(div().w_full().child(bar))
}

/// The title bar that says `row`.
pub(super) fn bar(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let staged: Entity<Stage> = window.use_keyed_state("title-bar", cx, |window, cx| {
        let shown = Shown::new(|_, _| {}, &[(BridgeActivityLine::Uploads, 0.49)], cx);
        let indicator = BridgeSyncIndicator {
            ring: row
                .moving
                .then_some(BridgeActivityRing::Fills { line: BridgeRingLine::Uploading }),
            held: row.held,
            metadata_waiting: false,
            failure: row.attention.then(|| {
                bae_gpui_bae_kit::BridgeError::diagnostic(
                    bae_gpui_bae_kit::BridgeErrorCategory::Internal,
                    "dns error",
                )
            }),
            full_disk: None,
        };
        shown.activity.apply_indicator(indicator, cx);
        let alert = cx.new(AppErrorAlert::new);
        let ui = cx.new(|cx| UiStore::new(alert, cx));
        ui.update(cx, |ui, cx| ui.switch_section(row.section, cx));
        let projections = cx.new(|cx| {
            let strings = Rc::new(BaeShotLook::strings());
            LibraryProjectionStore::new(
                UnansweredCount::default(),
                strings,
                panicking_bug_reports(),
                |error| panic!("{error}"),
                cx,
            )
        });
        let host = FakeBridgeHost::empty_device();
        let library = host
            .prepared(Arc::new(FakeLibrary::new("title-bar")))
            .open(false)
            .expect("the fake library opens");
        let activity = shown.parts(window, cx);
        let bar = GpuiTitleBar::new(
            TitleBarParts::new(
                ui,
                projections,
                Rc::new(Library::new(
                    library,
                    BugReports::new(Arc::new(RecordingBugReporter::default())),
                )),
                cx.focus_handle(),
                activity,
                pauses(cx),
                person(row.picture, window, cx),
            ),
            window,
            cx,
        );
        if row.searching {
            bar.focus_search(window, cx);
        }
        Stage { _activity: shown, bar, buttons: GpuiWindow::new(cx) }
    });
    let stage = staged.read(cx);
    let frame = WindowFrame::Client {
        maximized: false,
        tiling: Tiling::default(),
        resizable: true,
        minimizable: true,
    };
    stage.bar.element(&stage.buttons, frame, row.inactive, window, cx).into_any_element()
}

/// Types the words the searching row shows into the focused field, then settles.
pub(super) fn settle_searching(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
) -> gpui::Result<()> {
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        for letter in "harbor".chars() {
            let keystroke = Keystroke {
                key: letter.to_string(),
                key_char: Some(letter.to_string()),
                ..Keystroke::default()
            };
            window.dispatch_keystroke(keystroke, cx);
        }
    })?;
    component_settle(cx, window)
}
