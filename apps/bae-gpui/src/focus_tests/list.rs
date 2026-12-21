use std::ops::Range;

use bae_gpui_bae_kit_views::focus::{self, ListFocus};
use gpui::prelude::*;
use gpui::{
    div, px, uniform_list, ScrollStrategy, TestAppContext, UniformListScrollHandle, Window,
};

struct Rows {
    ids: Vec<u64>,
    focus: ListFocus<u64>,
    scroll: UniformListScrollHandle,
}

impl Rows {
    fn replace(&mut self, ids: Vec<u64>, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.update(
            ids.iter().copied(),
            |index| self.scroll.scroll_to_item(index, ScrollStrategy::Nearest),
            window,
            cx,
        );
        self.ids = ids;
        cx.notify();
    }
}

impl Render for Rows {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        focus::window_root(div().size_full(), self.focus.container()).child(
            uniform_list(
                "rows",
                self.ids.len(),
                cx.processor(|this, range: Range<usize>, _, _| {
                    range
                        .map(|index| {
                            focus::control(
                                div().h(px(40.)).id(this.ids[index]),
                                this.focus.row(index),
                                gpui::blue(),
                            )
                        })
                        .collect()
                }),
            )
            .h(px(80.))
            .track_scroll(&self.scroll),
        )
    }
}

#[gpui::test]
fn focus_follows_a_recycled_row_by_identity(cx: &mut TestAppContext) {
    cx.update(focus::bind_keys);
    let handle = cx.add_window(|window, cx| {
        let mut view = Rows {
            ids: Vec::new(),
            focus: ListFocus::new(cx),
            scroll: UniformListScrollHandle::new(),
        };
        window.focus(view.focus.container(), cx);
        view.replace(vec![11, 22, 33, 44, 55, 66], window, cx);
        view
    });
    cx.simulate_keystrokes(handle.into(), "tab tab");
    let focused = handle
        .update(cx, |view, window, cx| {
            let focused = view.focus.row(1).clone();
            assert!(focused.is_focused(window));
            view.replace(vec![11, 33, 44, 55, 22, 66], window, cx);
            focused
        })
        .unwrap();

    handle
        .update(cx, |view, window, cx| {
            assert_eq!(&focused, view.focus.row(4));
            assert!(focused.is_focused(window));
            assert!(focused.is_rendered(window));
            view.replace(vec![11, 33, 44, 55, 66], window, cx);
            assert!(view.focus.row(4).is_focused(window));
        })
        .unwrap();
    handle
        .update(cx, |view, window, cx| {
            view.replace(vec![11, 33, 44, 55], window, cx);
            assert!(view.focus.row(3).is_focused(window));
        })
        .unwrap();
    handle
        .update(cx, |view, window, cx| {
            view.replace(vec![], window, cx);
            assert!(view.focus.container().is_focused(window));
        })
        .unwrap();
}
