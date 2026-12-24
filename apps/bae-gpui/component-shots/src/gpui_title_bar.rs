//! The title bar and its avatar button, over a library's stores.

use std::{rc::Rc, sync::Arc};

use bae_gpui::{GpuiAvatarButton, GpuiTitleBar, PersonMenuHandlers, PersonParts, TitleBarParts};
use bae_gpui_bae_kit::{
    BridgeMemberRef, BridgeSyncIndicator, BridgeSyncStatusSnapshot, BridgeSyncTone,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    ImageContent, Library, LibraryProjectionStore, PreparedLibrary, SyncStatusStore,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_components::{GpuiWindow, WindowFrame};
use bae_gpui_fake_core::{fake_alone, sync_shown, FakeBridgeHost, FakeImages, FakeLibrary};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    ui_store::{MainSection, UiStore},
};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use gpui::{
    div, px, AnyElement, AnyWindowHandle, App, AppContext, Entity, HeadlessAppContext, IntoElement,
    Keystroke, ParentElement, Styled, Tiling, Window,
};

use crate::{
    gpui_activity::Shown,
    gpui_cover_tile::Pictures,
    gpui_presentations::stack,
    gpui_transfer_queue_rate::pauses,
    scenes::{component, preview, ComponentDraw},
};

/// The picture the boards give the person who has one.
const PICTURE: &str = "Ines Hart";

/// The side the avatar button draws its picture at.
const PICTURE_SIDE: f32 = 22.;

pub(super) const SCENES: [Scene<ComponentDraw>; 8] = [
    component("gpui.component.title-bar.library", |w, cx| draw(Row::default(), w, cx)),
    component("gpui.component.title-bar.import", |w, cx| {
        draw(Row { section: MainSection::Importing, ..Row::default() }, w, cx)
    }),
    component("gpui.component.title-bar.searching", |w, cx| {
        draw(Row { searching: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.title-bar.moving", |w, cx| {
        draw(Row { moving: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.title-bar.attention", |w, cx| {
        draw(Row { attention: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.title-bar.paused", |w, cx| {
        draw(Row { held: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.title-bar.picture", |w, cx| {
        draw(Row { picture: true, ..Row::default() }, w, cx)
    }),
    component("gpui.component.title-bar.inactive", |w, cx| {
        draw(Row { inactive: true, ..Row::default() }, w, cx)
    }),
];

pub(super) const AVATAR_SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.avatar-button.initials", |w, cx| draw_avatar(false, w, cx)),
    component("gpui.component.avatar-button.picture", |w, cx| draw_avatar(true, w, cx)),
];

#[derive(Clone, Copy)]
struct Row {
    section: MainSection,
    /// The field has the keyboard and the words the settling types.
    searching: bool,
    moving: bool,
    held: bool,
    attention: bool,
    picture: bool,
    inactive: bool,
}

impl Default for Row {
    fn default() -> Self {
        Self {
            section: MainSection::Library,
            searching: false,
            moving: false,
            held: false,
            attention: false,
            picture: false,
            inactive: false,
        }
    }
}

/// The person the boards show, Ana, with a cloud home and a picture where `picture`.
fn person(picture: bool, window: &mut Window, cx: &mut App) -> PersonParts<FakeImages> {
    let pictures = Pictures::install(cx);
    let avatar_version = picture.then(|| "1".to_owned());
    if let Some(version) = &avatar_version {
        let content = ImageContent::Avatar { member: "member-1".into(), version: version.clone() };
        pictures.answer(&content, PICTURE, px(PICTURE_SIDE), window);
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
        has_cloud_home: true,
        undone_setup: None,
    };
    sync_status.apply(snapshot, cx);
    let handlers = PersonMenuHandlers {
        set_up_cloud_home: Rc::new(|_, _| {}),
        add_device: Rc::new(|_, _| {}),
        invite: Rc::new(|_, _| {}),
        settings: Rc::new(|_, _| {}),
    };
    let people = cx.new(|_| Some(people));
    let self_is_admin = cx.new(|_| true);
    PersonParts::new(people, self_is_admin, sync_status, pictures.images(), handlers)
}

struct Stage {
    bar: GpuiTitleBar<FakeImages>,
    buttons: GpuiWindow,
}

fn draw(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let staged: Entity<Stage> = window.use_keyed_state("title-bar", cx, |window, cx| {
        let shown = Shown::new(|_, _| {}, &[], cx);
        let indicator = BridgeSyncIndicator {
            moving: row.moving,
            held: row.held,
            failure: row.attention.then(|| {
                bae_gpui_bae_kit::BridgeError::diagnostic(
                    bae_gpui_bae_kit::BridgeErrorCategory::Internal,
                    "dns error",
                )
            }),
        };
        shown.activity.apply_indicator(indicator, cx);
        let alert = cx.new(AppErrorAlert::new);
        let ui = cx.new(|cx| UiStore::new(alert, cx));
        ui.update(cx, |ui, cx| ui.switch_section(row.section, cx));
        let projections = cx.new(|cx| {
            let strings = Rc::new(BaeShotLook::COMPONENT.strings());
            LibraryProjectionStore::new(
                UnansweredCount::default(),
                strings,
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
                Rc::new(Library::new(library, Arc::new(RecordingBugReporter::default()))),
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
        Stage { bar, buttons: GpuiWindow::new(cx) }
    });
    let stage = staged.read(cx);
    let frame = WindowFrame::Client {
        maximized: false,
        tiling: Tiling::default(),
        resizable: true,
        minimizable: true,
    };
    let bar = stage.bar.element(&stage.buttons, frame, row.inactive, window, cx);
    preview(div().w_full().child(bar))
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

fn draw_avatar(picture: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let button: Entity<Entity<GpuiAvatarButton<FakeImages>>> =
        window.use_keyed_state("avatar-button", cx, |window, cx| {
            let look = BaeShotLook::COMPONENT;
            let theme = bae_gpui_bae_kit::theme::GpuiWindowTheme::fixed(look.theme(), cx);
            let strings = cx.new(|_| look.strings());
            let alert = cx.new(AppErrorAlert::new);
            let ui = cx.new(|cx| UiStore::new(alert, cx));
            let person = person(picture, window, cx);
            let stack = stack(window, cx);
            cx.new(|cx| GpuiAvatarButton::new(person, ui, stack, theme, strings, cx))
        });
    preview(button.read(cx).clone()).into_any_element()
}
