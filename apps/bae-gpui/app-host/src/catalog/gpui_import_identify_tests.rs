use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::theme::AccentChoice;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter};
use bae_gpui_release_editing::FindOnlineDiscogsBar;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    settings_navigation::{SettingsNavigation, SettingsPage},
    ui_store::UiStore,
};
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window,
};

use crate::{
    component_window::{dark_theme, ComponentWindow},
    test_strings::english,
};

struct BarWindow {
    root: FocusHandle,
    navigation: Entity<SettingsNavigation>,
    ui: Entity<UiStore>,
    open_focus: FocusHandle,
    dismiss_focus: FocusHandle,
    shown_on: Rc<Cell<Option<SettingsPage>>>,
}

impl Render for BarWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let navigation = self.navigation.clone();
        let shown_on = self.shown_on.clone();
        let strings = english();
        let bar = FindOnlineDiscogsBar {
            open_focus: &self.open_focus,
            dismiss_focus: &self.dismiss_focus,
        }
        .element(
            self.navigation.clone(),
            self.ui.clone(),
            dark_theme(AccentChoice::Mint),
            &strings,
            Rc::new(move |_, cx| shown_on.set(Some(navigation.read(cx).selected_page()))),
            cx,
        );
        ViewWorkCounter::root(focus::window_root(div().size_full(), &self.root).child(bar), cx)
    }
}

#[gpui::test]
async fn opening_the_discogs_key_selects_the_import_pane_before_presentation(
    _cx: &mut TestAppContext,
) {
    let mut fixture = ComponentWindow::open(|window, cx| {
        let root = cx.focus_handle();
        root.focus(window, cx);
        let alert = cx.new(AppErrorAlert::new);
        BarWindow {
            root,
            navigation: cx.new(|_| SettingsNavigation::default()),
            ui: cx.new(|cx| UiStore::new(alert, cx)),
            open_focus: cx.focus_handle(),
            dismiss_focus: cx.focus_handle(),
            shown_on: Rc::default(),
        }
    })
    .await;

    fixture.input("Open the settings", |window| window.click("open-discogs-settings"));

    let shown_on = fixture.app.cx.read(|cx| fixture.window.read(cx).unwrap().shown_on.get());
    assert_eq!(shown_on, Some(SettingsPage::Import));
    fixture.finish();
}
