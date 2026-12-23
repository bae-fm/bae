use bae_gpui_bae_kit::strings::{LocalePreferences, MessageBugs};
use bae_gpui_bae_kit_views::{
    focus::{self, CloseWindow},
    view_work_counter::ViewWorkCounter,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, Context, FocusHandle, InteractiveElement, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window,
};

struct TabStops {
    root: FocusHandle,
    first: FocusHandle,
    skipped: FocusHandle,
    last: FocusHandle,
}

impl Render for TabStops {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let root = focus::window_root(div().size_full(), &self.root)
            .child(div().track_focus(&self.first))
            .child(div().track_focus(&self.skipped))
            .child(div().track_focus(&self.last));
        ViewWorkCounter::root(root, cx)
    }
}

#[gpui::test]
fn tab_and_shift_tab_traverse_registered_stops(cx: &mut TestAppContext) {
    cx.update(focus::bind_keys);
    let counter = cx.update(ViewWorkCounter::install);
    let handle = cx.add_window(|window, cx| {
        let root = cx.focus_handle();
        window.focus(&root, cx);
        TabStops {
            root,
            first: cx.focus_handle().tab_stop(true),
            skipped: cx.focus_handle(),
            last: cx.focus_handle().tab_stop(true),
        }
    });

    let traverse = |cx: &mut TestAppContext, keys: &str| {
        cx.run_until_parked();
        counter.take();
        cx.simulate_keystrokes(handle.into(), keys);
        WorkBudget::discrete("Move to the next tab stop").check(&counter.take()).unwrap();
    };
    traverse(cx, "shift-tab");
    handle.update(cx, |view, window, _| assert!(view.last.is_focused(window))).unwrap();

    traverse(cx, "shift-tab");
    handle.update(cx, |view, window, _| assert!(view.first.is_focused(window))).unwrap();

    traverse(cx, "tab");
    handle.update(cx, |view, window, _| assert!(view.last.is_focused(window))).unwrap();
}

#[gpui::test]
async fn focus_window_close_uses_the_shared_action(cx: &mut TestAppContext) {
    super::tests::install_test_appearance(cx);
    let counter = cx.update(ViewWorkCounter::install);
    let handle = cx
        .update(|cx| {
            super::open_window_with_locales(
                cx,
                || Ok(LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }),
                MessageBugs::new(|detail| panic!("{detail}")),
            )
        })
        .await
        .unwrap();
    handle
        .update(cx, |view, window, cx| {
            assert!(view.focus.is_focused(window));
            assert!(window.is_action_available(&CloseWindow, cx));
        })
        .unwrap();
    cx.run_until_parked();
    counter.take();
    cx.simulate_keystrokes(handle.into(), "ctrl-w");
    WorkBudget::discrete("Close the window").check(&counter.take()).unwrap();
    assert!(cx.windows().is_empty());
}
