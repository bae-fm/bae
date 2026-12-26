use std::{cell::Cell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{diagnostics::BugReports, BridgeHost};
use bae_gpui_bae_kit::{
    restore_preference::GpuiRestorePreference,
    strings::{LocalePreferences, MessageBugs, Strings},
    theme::{GpuiTheme, GpuiWindowTheme},
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{LibraryHost, WelcomeListings};
use bae_gpui_bae_kit_views::{focus, Presentations};
use bae_gpui_services::app_error_alert::AppErrorAlert;
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render,
    TestAppContext, VisualTestContext, Window,
};

use super::{GpuiMenuBarContainer, MenuBarParts};
use crate::{
    library_session_tests::settings_directory, menu_command::MenuCommand,
    menu_handlers::MenuHandlers, open_library_menu::OpenLibraryMenu,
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

/// Opens a window with no title that holds a menu bar with `handlers` and no open library.
fn open_bar(
    cx: &mut TestAppContext,
    handlers: MenuHandlers,
    bugs: Arc<RecordingBugReporter>,
) -> VisualTestContext {
    cx.update(focus::bind_keys);
    let restore = GpuiRestorePreference::open(settings_directory().path());
    let window = cx.add_window(|window, cx| {
        let theme =
            GpuiWindowTheme::fixed(GpuiTheme::resolve(Default::default(), window.appearance()), cx);
        let preferences =
            LocalePreferences { languages: vec!["en-US".into()], ..Default::default() };
        let strings =
            Strings::new(preferences.resolve(), MessageBugs::new(|detail| panic!("{detail}")))
                .into_entity(cx);
        let focus = cx.focus_handle();
        let presentations = cx.new(|cx| {
            Presentations::new(focus.clone(), theme.clone(), strings.clone(), true, window, cx)
        });
        let parts = MenuBarParts {
            library: None,
            handlers,
            libraries: OpenLibraryMenu::new(cx.new(|_| WelcomeListings::default())),
            restore: cx.new(|_| restore),
            alert: cx.new(AppErrorAlert::new),
            refresh_libraries: Rc::new(|_| {}),
            presentations: presentations.clone(),
            strings,
            theme,
            bugs: BugReports::new(bugs),
        };
        let bar = GpuiMenuBarContainer::new(parts, window, cx);
        window.focus(&focus, cx);
        Bar { bar, presentations, focus }
    });
    let mut window = VisualTestContext::from_window(window.into(), cx);
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    window
}

#[gpui::test]
fn menu_and_key_use_same_target(cx: &mut TestAppContext) {
    let runs = Rc::new(Cell::new(0));
    let counted = runs.clone();
    let handlers = MenuHandlers::default()
        .on(MenuCommand::Settings, move |_, _| counted.set(counted.get() + 1));
    let mut window = open_bar(cx, handlers, Arc::default());

    // F10 opens the *bae* menu on *Settings*.
    window.simulate_keystrokes("f10");
    window.simulate_keystrokes("enter");
    window.run_until_parked();
    assert_eq!(runs.get(), 1);

    window.simulate_keystrokes("ctrl-,");
    window.run_until_parked();
    assert_eq!(runs.get(), 2);
}

#[gpui::test]
fn an_open_window_without_a_title_is_reported(cx: &mut TestAppContext) {
    let bugs = Arc::new(RecordingBugReporter::default());
    let mut window = open_bar(cx, MenuHandlers::default(), bugs.clone());

    // F10 opens the *bae* menu, and Left goes round to *Help* and then to *Window*.
    window.simulate_keystrokes("f10 left left");
    window.run_until_parked();
    let operation = "List the app's windows".to_owned();
    let detail = "An open window has no title, so the Window menu leaves it out".to_owned();
    assert_eq!(bugs.reports(), [(operation, detail)]);
}
