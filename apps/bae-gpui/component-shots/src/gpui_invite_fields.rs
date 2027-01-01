use std::rc::Rc;

use bae_gpui_bae_kit::theme::GpuiWindowTheme;
use bae_gpui_bae_kit_services::InviteStorage;
use bae_gpui_form_fields::TextEditor;
use bae_gpui_settings_window::{GpuiInviteFields, InviteAccessFields};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, AppContext, Entity, ParentElement, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    S3TheirKey,
    S3MyKey,
    Dropbox,
    OneDrive,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.invite-fields.s3-their-key", |w, cx| draw(State::S3TheirKey, w, cx)),
    component("gpui.component.invite-fields.s3-my-key", |w, cx| draw(State::S3MyKey, w, cx)),
    component("gpui.component.invite-fields.dropbox", |w, cx| draw(State::Dropbox, w, cx)),
    component("gpui.component.invite-fields.onedrive", |w, cx| draw(State::OneDrive, w, cx)),
];

fn draw(state: State, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = BaeShotLook::theme();
    let strings = BaeShotLook::strings();
    let fields = window.use_keyed_state("invite-fields", cx, |window, cx| {
        let storage = match state {
            State::S3TheirKey | State::S3MyKey => InviteStorage::S3,
            State::Dropbox => InviteStorage::Dropbox,
            State::OneDrive => InviteStorage::OneDrive,
        };
        let mut fields = GpuiInviteFields::new(
            storage,
            &cx.new(|_| BaeShotLook::strings()),
            GpuiWindowTheme::fixed(theme, cx),
            window,
            cx,
        );
        match &mut fields.access {
            InviteAccessFields::Dropbox(email) | InviteAccessFields::OneDrive(email) => {
                type_in(email, "dan@example.com", window, cx);
            }
            InviteAccessFields::S3 { keys, uses_own_key } => {
                *uses_own_key = state == State::S3MyKey;
                type_in(&keys.access_key, "AKIAEXAMPLEKEY", window, cx);
                type_in(&keys.secret_key, "abcdefghijkl", window, cx);
            }
            // A computer that keeps the library asks for nothing typed.
            InviteAccessFields::OwnComputer => {}
        }
        Rc::new(fields)
    });
    let fields = fields.read(cx).clone();
    let element = fields.element(None, Rc::new(|_, _, _| {}), &strings, theme, window, cx);
    preview(div().w_full().child(element))
}

/// The field as the board shows it: filled, with a caret that holds still.
fn type_in(editor: &Entity<TextEditor>, text: &str, window: &mut Window, cx: &mut App) {
    editor.update(cx, |editor, cx| {
        editor.set_text(text.to_owned(), window, cx);
        editor.freeze_caret();
    });
}
