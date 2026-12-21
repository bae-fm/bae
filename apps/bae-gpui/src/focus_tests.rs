use bae_gpui_bae_kit::strings::{LocalePreferences, MessageBugs};
use bae_gpui_bae_kit_views::focus::{self, CloseWindow};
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
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        focus::window_root(div().size_full(), &self.root)
            .child(div().track_focus(&self.first))
            .child(div().track_focus(&self.skipped))
            .child(div().track_focus(&self.last))
    }
}

#[gpui::test]
fn tab_and_shift_tab_traverse_registered_stops(cx: &mut TestAppContext) {
    cx.update(focus::bind_keys);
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

    cx.simulate_keystrokes(handle.into(), "shift-tab");
    handle.update(cx, |view, window, _| assert!(view.last.is_focused(window))).unwrap();

    cx.simulate_keystrokes(handle.into(), "shift-tab");
    handle.update(cx, |view, window, _| assert!(view.first.is_focused(window))).unwrap();

    cx.simulate_keystrokes(handle.into(), "tab");
    handle.update(cx, |view, window, _| assert!(view.last.is_focused(window))).unwrap();
}

#[gpui::test]
async fn focus_window_close_uses_the_shared_action(cx: &mut TestAppContext) {
    let handle = cx
        .update(|cx| {
            super::open_window_with_locales(
                cx,
                || LocalePreferences {
                    languages: vec!["en-US".into()],
                    ..Default::default()
                },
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
    cx.simulate_keystrokes(handle.into(), "ctrl-w");
    assert!(cx.windows().is_empty());
}
