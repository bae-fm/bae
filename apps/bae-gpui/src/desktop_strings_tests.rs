use std::{cell::Cell, rc::Rc};

use gpui::{TestAppContext, VisualTestContext};

use super::*;

#[gpui::test]
async fn startup_locale_failure_keeps_the_window_open(cx: &mut TestAppContext) {
    tests::install_test_appearance(cx);
    let window = cx
        .update(|cx| {
            open_window_with_locales(
                cx,
                || {
                    Err(LocaleReadError::new(
                        "GetUserPreferredUILanguages",
                        std::io::Error::other("locale query failed"),
                    ))
                },
                MessageBugs::new(|detail| panic!("{detail}")),
            )
        })
        .await
        .expect("the window opens to show the launch failure");

    cx.update(|cx| {
        let root = window.root(cx).unwrap();
        assert_eq!(root.read(cx).opening_line(cx), "Something went wrong.");
    });
    cx.simulate_keystrokes(window.into(), "ctrl-w");
    assert!(cx.windows().is_empty());
}

#[gpui::test]
async fn desktop_strings_refreshes_the_opening_view_once_on_activation(cx: &mut TestAppContext) {
    tests::install_test_appearance(cx);
    let preference = Rc::new(Cell::new("en-US"));
    let source = preference.clone();
    let window = cx
        .update(|cx| {
            open_window_with_locales(
                cx,
                move || {
                    Ok(LocalePreferences {
                        languages: vec![source.get().into()],
                        ..Default::default()
                    })
                },
                MessageBugs::new(|detail| panic!("{detail}")),
            )
        })
        .await
        .expect("the test platform opens the window");
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    let root = window.root(&mut cx).expect("the window has its root view");
    assert_eq!(cx.window_title().as_deref(), Some(WINDOW_TITLE));

    let changes = Rc::new(Cell::new(0));
    let seen = changes.clone();
    let _subscription = root.update(&mut cx, |view, cx| {
        cx.observe(&view.strings, move |_, _, _| seen.set(seen.get() + 1))
    });
    cx.update(|_, cx| assert_eq!(root.read(cx).opening_line(cx), "Finding your libraries…"));

    cx.deactivate_window();
    preference.set("pl");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).opening_line(cx), "Wyszukiwanie bibliotek…"));
    assert_eq!(changes.get(), 1);

    cx.deactivate_window();
    preference.set("PL");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    assert_eq!(changes.get(), 1);
}
