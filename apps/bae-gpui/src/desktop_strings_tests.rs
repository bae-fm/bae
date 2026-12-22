use std::{cell::Cell, rc::Rc};

use gpui::{KeyUpEvent, Keystroke, TestAppContext, VisualTestContext};

use super::*;

#[gpui::test]
async fn startup_locale_failure_keeps_the_window_open(cx: &mut TestAppContext) {
    tests::install_test_appearance(cx);
    let preference = Rc::new(Cell::new(None));
    let source = preference.clone();
    let window = cx
        .update(|cx| {
            open_window_with_locales(
                cx,
                move || {
                    source.get().map_or_else(
                        || {
                            Err(LocaleReadError::new(
                                "GetUserPreferredUILanguages",
                                std::io::Error::other("locale query failed"),
                            ))
                        },
                        |language: &str| {
                            Ok(LocalePreferences {
                                languages: vec![language.into()],
                                ..Default::default()
                            })
                        },
                    )
                },
                MessageBugs::new(|detail| panic!("{detail}")),
            )
        })
        .await
        .expect("the window opens to show the launch failure");

    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let root = window.root(&mut visual).unwrap();
    let failure = visual.update(|_, cx| {
        let Opening::Failed(failure) = &root.read(cx).opening else {
            panic!("the window should show the startup notice");
        };
        assert_eq!(failure.read(cx).title(cx), "bae could not start");
        failure.clone()
    });

    visual.deactivate_window();
    preference.set(Some("pl"));
    visual.update(|window, _| window.activate_window());
    visual.run_until_parked();
    visual.update(|_, cx| {
        assert_eq!(failure.read(cx).title(cx), "Nie udało się uruchomić bae");
    });

    let enter = KeyUpEvent { keystroke: Keystroke::parse("enter").unwrap() };
    visual.simulate_keystrokes("tab enter");
    visual.simulate_event(enter.clone());
    visual.update(|window, cx| window.draw(cx).clear(cx));
    visual.simulate_keystrokes("tab enter");
    visual.simulate_event(enter);
    assert_eq!(
        visual.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("GetUserPreferredUILanguages failed: locale query failed")
    );
    visual.simulate_keystrokes("escape ctrl-w");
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
    cx.update(|_, cx| {
        assert_eq!(root.read(cx).finding_libraries_line(cx), "Finding your libraries…")
    });

    cx.deactivate_window();
    preference.set("pl");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert_eq!(root.read(cx).finding_libraries_line(cx), "Wyszukiwanie bibliotek…")
    });
    assert_eq!(changes.get(), 1);

    cx.deactivate_window();
    preference.set("PL");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    assert_eq!(changes.get(), 1);
}
