use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use gpui::{Modifiers, TestAppContext, VisualTestContext};

use super::*;

#[test]
fn desktop_duration_uses_the_time_locale() {
    let preferences = LocalePreferences {
        languages: vec!["en-US".into()],
        numbers: Some("en-US".into()),
        time: Some("fa".into()),
        ..Default::default()
    };
    let strings = Strings::new(preferences.resolve(), MessageBugs::new(|error| panic!("{error}")));
    let duration = bae_gpui_bae_kit::BridgeDurationClock::of_length(187_000);
    assert_eq!(strings.desktop_duration(duration), "۳:۰۷");
}

#[test]
fn desktop_duration_preserves_bridge_clock_fields() {
    use bae_gpui_bae_kit::{bridge_clock, bridge_seek_bar};

    let strings = Strings::new(
        LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }.resolve(),
        MessageBugs::new(|error| panic!("{error}")),
    );
    assert!(bridge_clock(None).is_none());
    assert!(bridge_clock(Some(-1)).is_none());
    assert_eq!(strings.desktop_duration(bridge_clock(Some(187_000)).unwrap()), "3:07");
    assert_eq!(strings.desktop_duration(bridge_clock(Some(3_599_999)).unwrap()), "59:59");
    assert_eq!(strings.desktop_duration(bridge_clock(Some(3_600_000)).unwrap()), "1:00:00");
    assert_eq!(strings.desktop_duration(bridge_clock(Some(90_000_000)).unwrap()), "25:00:00");
    let pregap = bridge_seek_bar(-1, Some(180_000), false);
    assert_eq!(strings.desktop_duration(pregap.leading), "-0:01");
    let end = bridge_seek_bar(180_000, Some(180_000), true);
    assert_eq!(strings.desktop_duration(end.leading), "-0:00");
    let unknown = bridge_seek_bar(187_000, None, true);
    assert_eq!(strings.desktop_duration(unknown.leading), "3:07");
    assert!(unknown.trailing.is_none());
}

#[test]
fn desktop_duration_retains_the_clock_within_a_second() {
    use bae_gpui_bae_kit::{bridge_clock, bridge_words::ShownText};

    let strings = Strings::new(
        LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }.resolve(),
        MessageBugs::new(|error| panic!("{error}")),
    );
    let renderings = Cell::new(0);
    let mut shown = ShownText::default();
    for ms in [60_000, 60_250, 60_999, 61_000] {
        shown.text(bridge_clock(Some(ms)), &strings, |clock, strings| {
            renderings.set(renderings.get() + 1);
            strings.desktop_duration(*clock)
        });
    }
    assert_eq!(renderings.get(), 2);
}

#[test]
fn desktop_session_locale_replaces_the_offset_snapshot() {
    use bae_gpui_bae_kit::{strings::DesktopTimeZone, BridgeLocalTimeZone};
    use bae_gpui_bae_kit_services::DeviceTimeZone;

    let january = 1_767_225_600_000;
    let july = 1_782_864_000_000;
    let zone = DeviceTimeZone::default();
    let callback = zone.clone();
    assert_eq!(callback.utc_offset_seconds(january), i32::MAX);
    zone.set(Some(DesktopTimeZone::get("America/New_York").unwrap()));
    assert_eq!(callback.utc_offset_seconds(january), -18_000);
    assert_eq!(callback.utc_offset_seconds(july), -14_400);
    zone.set(Some(DesktopTimeZone::UTC));
    assert_eq!(callback.utc_offset_seconds(july), 0);
    zone.set(None);
    assert_eq!(callback.utc_offset_seconds(july), i32::MAX);
}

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
async fn startup_locale_failure_escape_keeps_details(cx: &mut TestAppContext) {
    let (mut visual, counter) = startup_failure_window(cx).await;
    click(&mut visual, "startup-details");
    assert!(visual.debug_bounds("alert").is_some());

    // Escape presses an alert's Cancel button, and these details have OK alone. GPUI redraws
    // for keyboard focus styling.
    assert_render_budget(cx, &counter, 2, || visual.simulate_keystrokes("escape"));
    assert!(visual.debug_bounds("alert").is_some());

    click(&mut visual, "alert-answer-0");
    visual.run_until_parked();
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
    assert_render_budget(cx, &counter, 3, || click(&mut visual, "alert-answer-0"));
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
        assert!(tree.contains("\"label\": \"Copy details\""), "{tree}");
        assert!(tree.contains("\"role\": \"AlertDialog\""), "{tree}");
    });
}
