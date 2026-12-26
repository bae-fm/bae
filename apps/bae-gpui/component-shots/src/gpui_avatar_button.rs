//! The title bar's avatar button.

use bae_gpui::GpuiAvatarButton;
use bae_gpui_fake_core::FakeImages;
use bae_gpui_services::{app_error_alert::AppErrorAlert, ui_store::UiStore};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, AppContext, Entity, IntoElement, Window};

use crate::{
    gpui_presentations::stack,
    gpui_title_bar::person,
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.avatar-button.initials", |w, cx| draw_avatar(false, w, cx)),
    component("gpui.component.avatar-button.picture", |w, cx| draw_avatar(true, w, cx)),
];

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
