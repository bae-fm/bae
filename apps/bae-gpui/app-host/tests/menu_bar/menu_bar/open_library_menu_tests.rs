//! *File ▸ Open Library* lists the libraries as it opens, and keeps them while it is open.

use bae_gpui_bae_kit::{bridge_words::LocalizedFailure, BridgeError, BridgeErrorCategory};
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::{handlers, open_menu_bar, Handled, MenuWindow};
use crate::{test_strings::english, FakeApp};

/// Open *File ▸ Open Library*.
fn open_submenu(app: &mut FakeApp, menu: &mut MenuWindow) {
    app.counted(WorkBudget::discrete("Open a menu of the bar"), |_| {
        menu.input.click("menu-title-1")
    });
    menu.input.type_text("open");
    app.settle().unwrap();
    app.counted(WorkBudget::discrete("Open a submenu"), |_| menu.input.shortcut("right"));
}

fn shows(menu: &mut MenuWindow, words: &str) -> bool {
    menu.input.painted_words().iter().any(|painted| painted == words)
}

mod open_library_follows_the_libraries {
    use super::*;

    #[gpui::test]
    async fn two_libraries(_cx: &mut TestAppContext) {
        let handled = Handled::default();
        let mut host = FakeBridgeHost::empty_device();
        for (id, name, active) in [("library-1", "Home", true), ("library-2", "Work", false)] {
            let mut library = FakeLibrary::new(id);
            library.library.name = Some(name.into());
            library.library.is_active = active;
            host.libraries.push(library.into());
        }
        let mut app = FakeApp::open(host).await;
        app.settle().unwrap();
        let mut menu = open_menu_bar(&mut app, handlers(&handled)).await;

        app.counted(WorkBudget::discrete("Open a library by its key"), |_| {
            menu.input.shortcut("ctrl-shift-2")
        });
        assert_eq!(handled.borrow_mut().drain(..).collect::<Vec<_>>(), ["open library-2"]);

        // The window coming to the front reads the listing again, and the answer arrives while the
        // menu that opened before it is open.
        app.host.removals.remove_elsewhere("library-2");
        menu.input.visual.deactivate_window();
        menu.input.visual.update(|window, _| window.activate_window());
        menu.input.visual.run_until_parked();
        menu.input.click("menu-title-1");
        menu.input.type_text("open");
        menu.input.shortcut("right");
        app.settle().unwrap();
        for words in ["Home", "Work", "Ctrl+Shift+1", "Ctrl+Shift+2"] {
            assert!(shows(&mut menu, words), "{words}");
        }
        // The line of the library that isn't open is not checked.
        menu.input.activate_accessibility();
        app.settle().unwrap();
        let work = menu.input.accessible_node("MenuItemRadio", "Work");
        assert_eq!(work["aria"]["toggled"], "False", "{work}");
        menu.input.shortcut("down");
        app.settle().unwrap();
        app.counted(WorkBudget::discrete("Choose a command in a menu"), |_| {
            menu.input.shortcut("enter")
        });
        // The open answers for a library that has gone.
        assert_eq!(handled.borrow_mut().drain(..).collect::<Vec<_>>(), ["open library-2"]);

        open_submenu(&mut app, &mut menu);
        assert!(shows(&mut menu, "Home"));
        assert!(!shows(&mut menu, "Work"));
        // The open library's line is checked.
        let home = menu.input.accessible_node("MenuItemRadio", "Home");
        assert_eq!(home["aria"]["toggled"], "True", "{home}");
        menu.input.shortcut("escape");
        menu.input.shortcut("escape");
        app.settle().unwrap();
        app.finish();
    }

    #[gpui::test]
    async fn no_library(_cx: &mut TestAppContext) {
        let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        app.settle().unwrap();
        let mut menu = open_menu_bar(&mut app, handlers(&Handled::default())).await;
        open_submenu(&mut app, &mut menu);
        assert!(shows(&mut menu, "No libraries"));
        app.finish();
    }
}

#[gpui::test]
async fn open_library_keeps_the_list_when_reading_it_again_fails(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.library.name = Some("Home".into());
    let mut app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
    app.settle().unwrap();
    let mut menu = open_menu_bar(&mut app, handlers(&Handled::default())).await;
    menu.input.visual.deactivate_window();
    app.settle().unwrap();
    let reads = |app: &FakeApp| app.host.line.call_count("list_libraries");
    let before = reads(&app);

    app.host.lose_discovery(BridgeError::diagnostic(BridgeErrorCategory::Database, "no list"));
    let budget = WorkBudget::discrete("Come back to the window with a library open")
        .allow_draws(1, "The bar shows that the window is active");
    app.counted(budget, |_| menu.input.visual.update(|window, _| window.activate_window()));

    assert_eq!(reads(&app), before + 1);
    open_submenu(&mut app, &mut menu);
    assert!(shows(&mut menu, "Home"));
    menu.input.shortcut("escape");
    menu.input.shortcut("escape");
    app.settle().unwrap();
    app.finish();
}

#[gpui::test]
async fn open_library_says_why_the_list_cannot_be_read(_cx: &mut TestAppContext) {
    let mut host = FakeBridgeHost::empty_device();
    host.discovery = Err(BridgeError::diagnostic(BridgeErrorCategory::DatabaseDamaged, "x"));
    let mut app = FakeApp::open(host).await;
    app.settle().unwrap();
    let mut menu = open_menu_bar(&mut app, handlers(&Handled::default())).await;
    open_submenu(&mut app, &mut menu);
    assert!(!shows(&mut menu, "No libraries"));
    let failure = BridgeError::diagnostic(BridgeErrorCategory::DatabaseDamaged, "x");
    let line = failure.display_error(&english()).expect("a failed read has words").line;
    assert!(shows(&mut menu, &line), "{line}");
    app.finish();
}
