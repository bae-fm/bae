use bae_gpui_bae_kit_views::focus::{self, RadioOption};
use gpui::prelude::*;
use gpui::{div, px, FocusHandle, TestAppContext, Window};

struct Options {
    root: FocusHandle,
    first: FocusHandle,
    last: FocusHandle,
    after: FocusHandle,
    checked: usize,
}

impl Render for Options {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let options = [Some(self.first.clone()), None, Some(self.last.clone())]
            .into_iter()
            .enumerate()
            .map(|(index, focus)| RadioOption {
                element: div().size(px(20.)).id(index),
                focus,
                checked: index == self.checked,
            })
            .collect();
        let view = cx.weak_entity();
        focus::window_root(div().size_full(), &self.root)
            .child(focus::radio_group(div(), options, gpui::blue(), move |index, _, cx| {
                view.update(cx, |this, cx| {
                    this.checked = index;
                    cx.notify();
                })
                .unwrap();
            }))
            .child(focus::control(div().size(px(20.)), &self.after, gpui::blue()).id("after"))
    }
}

#[gpui::test]
fn focus_enters_a_radio_group_once_and_arrows_skip_disabled_options(cx: &mut TestAppContext) {
    cx.update(focus::bind_keys);
    let handle = cx.add_window(|window, cx| {
        let root = cx.focus_handle();
        window.focus(&root, cx);
        Options {
            root,
            first: cx.focus_handle(),
            last: cx.focus_handle(),
            after: cx.focus_handle().tab_stop(true),
            checked: 0,
        }
    });
    cx.simulate_keystrokes(handle.into(), "tab");
    handle.update(cx, |view, window, _| assert!(view.first.is_focused(window))).unwrap();
    cx.simulate_keystrokes(handle.into(), "right");
    handle
        .update(cx, |view, window, _| {
            assert!(view.last.is_focused(window));
            assert_eq!(view.checked, 2);
        })
        .unwrap();
    cx.simulate_keystrokes(handle.into(), "tab");
    handle.update(cx, |view, window, _| assert!(view.after.is_focused(window))).unwrap();
    cx.simulate_keystrokes(handle.into(), "shift-tab left");
    handle
        .update(cx, |view, window, _| {
            assert!(view.first.is_focused(window));
            assert_eq!(view.checked, 0);
        })
        .unwrap();
}
