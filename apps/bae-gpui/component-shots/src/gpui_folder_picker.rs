use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeDropboxLocation, BridgeError, BridgeErrorCategory,
    BridgeStorageFailure, BridgeStorageFolder, BridgeStorageLocation,
};
use bae_gpui_bae_kit_services::{
    StorageFolderBrowser, StorageFolderListing, StorageFolderOperations, StorageFolderProvider,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_settings_window::GpuiFolderPicker;
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use gpui::{
    div, AnyElement, AnyWindowHandle, App, AppContext, Entity, HeadlessAppContext, Keystroke,
    ParentElement, Styled, Subscription, Window,
};

use crate::scenes::{component, preview, ComponentDraw};

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Naming,
    List,
    NameTaken,
    Made,
    NotEmpty,
    Empty,
    OneDrive,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 7] = [
    component("gpui.component.folder-picker.naming", |w, cx| draw(State::Naming, w, cx)),
    component("gpui.component.folder-picker.list", |w, cx| draw(State::List, w, cx)),
    component("gpui.component.folder-picker.name-taken", |w, cx| draw(State::NameTaken, w, cx)),
    component("gpui.component.folder-picker.made", |w, cx| draw(State::Made, w, cx)),
    component("gpui.component.folder-picker.not-empty", |w, cx| draw(State::NotEmpty, w, cx)),
    component("gpui.component.folder-picker.empty", |w, cx| draw(State::Empty, w, cx)),
    component("gpui.component.folder-picker.onedrive", |w, cx| draw(State::OneDrive, w, cx)),
];

/// The keys the person presses in the name field, for the scenes that show it.
pub(super) fn settle(
    name: &str,
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
) -> gpui::Result<()> {
    component_settle(cx, window)?;
    // The taken name keeps the caret after it, and the typed one is selected.
    let keys: &[&str] = match name {
        "gpui.component.folder-picker.naming" => &["b", "a", "e", "ctrl-a"],
        "gpui.component.folder-picker.name-taken" => &["M", "u", "s", "i", "c", "enter"],
        "gpui.component.folder-picker.made" => &["b", "a", "e", "enter"],
        _ => &[],
    };
    for key in keys {
        let key = Keystroke::parse(key)?.with_simulated_ime();
        cx.update_window(window, |_, window, cx| window.dispatch_keystroke(key, cx))?;
    }
    component_settle(cx, window)
}

/// The picker, its browser and what takes the browser to the scene's state.
struct Staged {
    picker: Entity<GpuiFolderPicker>,
    _step: Subscription,
}

fn draw(state: State, window: &mut Window, cx: &mut App) -> AnyElement {
    let stack = crate::gpui_presentations::stack(window, cx);
    let staged = window.use_keyed_state("folder-picker", cx, |window, cx| {
        let look = BaeShotLook::COMPONENT;
        let browser = cx.new(|_| browser(state));
        let theme = GpuiWindowTheme::fixed(look.theme(), cx);
        let strings = cx.new(|_| look.strings());
        let picker = cx.new(|cx| {
            let mut picker =
                GpuiFolderPicker::new(browser.clone(), stack, theme, strings, window, cx);
            if matches!(state, State::Naming | State::NameTaken | State::Made) {
                picker.start_naming(window, cx);
            }
            picker
        });
        let mut step = Some(state);
        let _step = cx.observe(&browser, move |_, browser, cx| {
            let listed =
                browser.read(cx).working().is_none() && browser.read(cx).listing().is_some();
            if let Some(state) = listed.then(|| step.take()).flatten() {
                browser.update(cx, |browser, cx| choose(state, browser, cx));
            }
        });
        browser.update(cx, |browser, cx| browser.sign_in(cx));
        Staged { picker, _step }
    });
    preview(div().w_full().child(staged.read(cx).picker.clone()))
}

/// What the person chose in the scene, once the folders show.
fn choose(
    state: State,
    browser: &mut StorageFolderBrowser,
    cx: &mut gpui::Context<StorageFolderBrowser>,
) {
    let chosen = match state {
        State::List | State::NotEmpty => dropbox("Music"),
        State::OneDrive => one_drive("Albums"),
        State::Naming | State::NameTaken | State::Made | State::Empty => return,
    };
    browser.select(chosen, cx);
    if state == State::NotEmpty {
        let failure = BridgeStorageFailure::OwnLocationRequired;
        browser.place(&refusal(failure), cx);
    }
}

fn browser(state: State) -> StorageFolderBrowser {
    let provider = if state == State::OneDrive {
        StorageFolderProvider::OneDrive {
            children: std::rc::Rc::new(|_| Box::pin(async { Ok(Vec::new()) })),
        }
    } else {
        StorageFolderProvider::Dropbox
    };
    let operations = StorageFolderOperations {
        provider,
        sign_in: Box::new(|_| Box::pin(async { Ok(()) })),
        top: Box::new(move || {
            let (path, folders) = match state {
                State::OneDrive => (
                    vec![one_drive("OneDrive"), one_drive("Music")],
                    ["Live", "Albums", "Mixes"].map(one_drive).to_vec(),
                ),
                State::Empty => (Vec::new(), Vec::new()),
                _ => (Vec::new(), ["Family", "Music", "Photos"].map(dropbox).to_vec()),
            };
            Box::pin(async move { Ok(StorageFolderListing { path, folders }) })
        }),
        make: Box::new(|_, name| {
            Box::pin(async move {
                if name == "Music" {
                    Err(refusal(BridgeStorageFailure::AlreadyExists))
                } else {
                    Ok(dropbox(&name))
                }
            })
        }),
    };
    StorageFolderBrowser::new(operations, UnansweredCount::default())
}

fn refusal(failure: BridgeStorageFailure) -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Storage { failure }, "The fixture refused")
}

fn dropbox(name: &str) -> BridgeStorageFolder {
    BridgeStorageFolder {
        name: name.into(),
        location: BridgeStorageLocation::Dropbox {
            location: BridgeDropboxLocation::SharedFolder { namespace_id: name.into() },
            account_label: None,
            folder_label: None,
        },
    }
}

fn one_drive(name: &str) -> BridgeStorageFolder {
    BridgeStorageFolder {
        name: name.into(),
        location: BridgeStorageLocation::OneDrive {
            drive_id: "shot-drive".into(),
            folder_id: name.into(),
            account_label: None,
            folder_label: None,
        },
    }
}
