use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::BridgeHost;
use bae_gpui_bae_kit::{
    strings::{LocalePreferences, MessageBugs, Strings},
    theme::{GpuiTheme, GpuiWindowTheme},
};
use bae_gpui_bae_kit_services::{LibraryHost, WelcomeListings};
use bae_gpui_bae_kit_views::{focus, Presentations};
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render,
    TestAppContext, VisualTestContext, Window,
};

use super::{GpuiMenuBarContainer, MenuBarParts};
use crate::{
    menu_command::MenuCommand, menu_handlers::MenuHandlers, open_library_menu::OpenLibraryMenu,
};

type Handle = <BridgeHost as LibraryHost>::Handle;

struct Bar {
    bar: Entity<GpuiMenuBarContainer<Handle>>,
    presentations: Entity<Presentations>,
    focus: FocusHandle,
}

impl Render for Bar {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let body = div().child(self.bar.clone()).child(self.presentations.clone());
        let root = focus::window_root(body, &self.focus);
        GpuiMenuBarContainer::listen(&self.bar, root, window)
    }
}

#[gpui::test]
fn menu_and_key_use_same_target(cx: &mut TestAppContext) {
    let runs = Rc::new(Cell::new(0));
    let counted = runs.clone();
    let handlers = MenuHandlers::default()
        .on(MenuCommand::Settings, move |_, _| counted.set(counted.get() + 1));
    cx.update(focus::bind_keys);
    let window = cx.add_window(|window, cx| {
        let theme =
            GpuiWindowTheme::fixed(GpuiTheme::resolve(Default::default(), window.appearance()), cx);
        let strings = cx.new(|_| {
            let preferences =
                LocalePreferences { languages: vec!["en-US".into()], ..Default::default() };
            Strings::new(preferences.resolve(), MessageBugs::new(|detail| panic!("{detail}")))
        });
        let focus = cx.focus_handle();
        let presentations = cx.new(|cx| {
            Presentations::new(focus.clone(), theme.clone(), strings.clone(), true, window, cx)
        });
        let parts = MenuBarParts {
            library: None,
            handlers,
            libraries: OpenLibraryMenu::new(cx.new(|_| WelcomeListings::default())),
            refresh_libraries: Rc::new(|_| {}),
            presentations: presentations.clone(),
            strings,
            theme,
        };
        let bar = GpuiMenuBarContainer::new(parts, window, cx);
        window.focus(&focus, cx);
        Bar { bar, presentations, focus }
    });
    let mut window = VisualTestContext::from_window(window.into(), cx);
    window.update(|window, _| window.activate_window());
    window.run_until_parked();

    // F10 opens the *bae* menu on *Settings*.
    window.simulate_keystrokes("f10");
    window.simulate_keystrokes("enter");
    window.run_until_parked();
    assert_eq!(runs.get(), 1);

    window.simulate_keystrokes("ctrl-,");
    window.run_until_parked();
    assert_eq!(runs.get(), 2);
}
