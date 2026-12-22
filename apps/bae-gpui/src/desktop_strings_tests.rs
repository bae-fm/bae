use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use gpui::{Modifiers, TestAppContext, VisualTestContext};

use super::*;

#[gpui::test]
async fn startup_locale_failure_refreshes_the_notice_on_activation(cx: &mut TestAppContext) {
    tests::install_test_appearance(cx);
    let preference = Rc::new(Cell::new(None));
    let source = preference.clone();
    let window = cx
        .update(|cx| {
            open_window_with_locales(
                cx,
                move || {
                    source.get().map_or_else(locale_failure, |language: &str| {
                        Ok(LocalePreferences {
                            languages: vec![language.into()],
                            ..Default::default()
                        })
                    })
                },
                MessageBugs::new(|detail| panic!("{detail}")),
            )
        })
        .await
        .expect("the window opens to show the launch failure");

    let mut visual = VisualTestContext::from_window(window.into(), cx);
    let root = window.root(&mut visual).unwrap();
    let failure = visual.update(|_, cx| {
        let AppScreen::StartupFailure(failure) = &root.read(cx).screen else {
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
}

#[gpui::test]
async fn startup_locale_failure_opens_details(cx: &mut TestAppContext) {
    let (mut visual, counter) = startup_failure_window(cx).await;
    assert!(visual.debug_bounds("alert").is_none());

    // GPUI redraws on mouse down, on mouse up, and when the alert icon finishes decoding.
    assert_render_budget(cx, &counter, 3, || click(&mut visual, "startup-details"));

    assert!(visual.debug_bounds("alert").is_some());
}

#[gpui::test]
async fn startup_locale_failure_copies_details(cx: &mut TestAppContext) {
    let (mut visual, counter) = startup_failure_window(cx).await;
    click(&mut visual, "startup-details");

    assert_render_budget(cx, &counter, 2, || click(&mut visual, "alert-copy"));

    assert!(visual.debug_bounds("alert").is_some());
    assert_eq!(
        visual.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some("GetUserPreferredUILanguages failed\nlocale query failed")
    );
}

#[gpui::test]
async fn startup_locale_failure_escape_closes_details(cx: &mut TestAppContext) {
    let (mut visual, counter) = startup_failure_window(cx).await;
    click(&mut visual, "startup-details");
    assert!(visual.debug_bounds("alert").is_some());

    // GPUI redraws for keyboard focus styling before Escape dismisses the alert.
    assert_render_budget(cx, &counter, 2, || visual.simulate_keystrokes("escape"));

    assert!(visual.debug_bounds("alert").is_none());
    assert!(visual.debug_bounds("startup-details").is_some());
}

#[gpui::test]
async fn startup_locale_failure_closes_the_window(cx: &mut TestAppContext) {
    let (mut visual, counter) = startup_failure_window(cx).await;
    assert!(visual.debug_bounds("startup-details").is_some());

    // GPUI applies keyboard focus styling before dispatching the close action.
    assert_render_budget(cx, &counter, 1, || visual.simulate_keystrokes("ctrl-w"));

    assert!(cx.windows().is_empty());
}

fn locale_failure() -> Result<LocalePreferences, LocaleReadError> {
    Err(LocaleReadError::new(
        "GetUserPreferredUILanguages",
        std::io::Error::other("locale query failed"),
    ))
}

async fn startup_failure_window(cx: &mut TestAppContext) -> (VisualTestContext, ViewWorkCounter) {
    tests::install_test_appearance(cx);
    let counter = cx.update(ViewWorkCounter::install);
    let window = cx
        .update(|cx| {
            open_window_with_locales(
                cx,
                locale_failure,
                MessageBugs::new(|detail| panic!("{detail}")),
            )
        })
        .await
        .expect("the window opens to show the launch failure");
    let visual = VisualTestContext::from_window(window.into(), cx);
    visual.run_until_parked();
    (visual, counter)
}

fn assert_render_budget(
    cx: &TestAppContext,
    counter: &ViewWorkCounter,
    budget: usize,
    interaction: impl FnOnce(),
) {
    counter.take();
    interaction();
    cx.run_until_parked();
    let windows = counter.take();
    for work in windows.values() {
        assert!(work.draws <= budget, "{work:?}, draw limit {budget}");
        assert!(work.repeated_renders.is_empty(), "{work:?}");
        for instances in work.renders.values() {
            assert!(
                instances.values().all(|&count| count <= budget),
                "{work:?}, render limit {budget}"
            );
        }
    }
}

fn click(visual: &mut VisualTestContext, selector: &'static str) {
    let bounds = visual.debug_bounds(selector).expect("the window shows the button");
    visual.simulate_click(bounds.center(), Modifiers::none());
}

#[gpui::test]
async fn the_window_opens_with_the_root_view_and_the_title_bae(cx: &mut TestAppContext) {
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

#[gpui::test]
async fn reader_actions_follow_identity(cx: &mut TestAppContext) {
    let (mut visual, counter) = startup_failure_window(cx).await;
    assert_render_budget(cx, &counter, 2, || click(&mut visual, "startup-details"));
    assert_render_budget(cx, &counter, 2, || visual.simulate_keystrokes("escape"));
    visual.simulate_accessibility_activation();
    visual.update(|window, _| {
        let tree = window.debug_a11y_tree_json().unwrap();
        assert!(tree.contains("\"label\": \"Details\""), "{tree}");
        assert!(tree.contains("\"Click\""), "{tree}");
    });
    assert!(visual.debug_bounds("startup-details").is_some());
    assert_render_budget(cx, &counter, 2, || click(&mut visual, "startup-details"));
    let copy = visual.debug_bounds("alert-copy").unwrap();
    let alert = visual.debug_bounds("alert").unwrap();
    assert!(alert.contains(&copy.center()));
    visual.update(|window, _| {
        let tree = window.debug_a11y_tree_json().unwrap();
        assert!(tree.contains("\"label\": \"Copy\""), "{tree}");
        assert!(tree.contains("\"role\": \"AlertDialog\""), "{tree}");
    });
}
