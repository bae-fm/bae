use bae_gpui_bae_kit_views::focus::{self, CloseWindow, ConfirmPresentation, FocusLibrarySearch};
use gpui::prelude::*;
use gpui::{
    div, point, px, FocusHandle, Modifiers, Role, TestAppContext, VisualTestContext, Window,
};

mod list;
mod radio;

struct Sheet {
    focus: FocusHandle,
    first: FocusHandle,
    last: FocusHandle,
    restore: focus::PresentationFocus,
}

struct Menu {
    focus: FocusHandle,
    restore: focus::PresentationFocus,
}

struct Controls {
    root: FocusHandle,
    editor: FocusHandle,
    button: FocusHandle,
    sheet: Option<Sheet>,
    menu: Option<Menu>,
    clicked: bool,
    searching: bool,
    typed: String,
}

impl Controls {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let root = cx.focus_handle();
        window.focus(&root, cx);
        Self {
            root,
            editor: cx.focus_handle().tab_stop(true),
            button: cx.focus_handle().tab_stop(true),
            sheet: None,
            menu: None,
            clicked: false,
            searching: false,
            typed: String::new(),
        }
    }

    fn open_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let focus = cx.focus_handle();
        self.sheet = Some(Sheet {
            restore: focus::PresentationFocus::enter(&self.button, &focus, window, cx),
            first: cx.focus_handle().tab_stop(true),
            last: cx.focus_handle().tab_stop(true),
            focus,
        });
        cx.notify();
    }

    fn open_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let sheet = self.sheet.as_ref().unwrap();
        let focus = cx.focus_handle();
        self.menu = Some(Menu {
            restore: focus::PresentationFocus::enter(&sheet.last, &focus, window, cx),
            focus,
        });
        cx.notify();
    }

    fn dismiss_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let sheet = self.sheet.as_ref().unwrap();
        let menu = self.menu.take().unwrap();
        menu.restore.restore(&sheet.focus, window, cx);
        cx.notify();
    }

    fn dismiss_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sheet.take().unwrap().restore.restore(&self.root, window, cx);
        cx.notify();
    }
}

impl Render for Controls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let uncovered = self.sheet.is_none();
        let editor = self.editor.clone().tab_stop(uncovered);
        let button = self.button.clone().tab_stop(uncovered);
        focus::window_root(div().relative().size_full(), &self.root)
            .key_context("BaeWindow BaeLibrary")
            .on_action(cx.listener(|this, _: &FocusLibrarySearch, window, cx| {
                this.searching = true;
                window.focus(&this.editor, cx);
                cx.notify();
            }))
            .child(
                focus::control(div().w(px(80.)).h(px(30.)), &editor, gpui::blue())
                    .key_context(focus::EDITOR)
                    .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, _| {
                        if let Some(text) = &event.keystroke.key_char {
                            this.typed.push_str(text);
                        }
                    }))
                    .id("editor")
                    .role(Role::TextInput),
            )
            .child(
                focus::control(div().w(px(80.)).h(px(30.)), &button, gpui::blue())
                    .id("button")
                    .when(uncovered, |button| {
                        button
                            .role(Role::Button)
                            .aria_label("Open sheet")
                            .on_click(cx.listener(|this, _, _, _| this.clicked = true))
                    }),
            )
            .when(self.searching, |root| {
                root.child(focus::dismiss_search_on_click_out(
                    div().absolute().left(px(90.)).top_0().size(px(80.)),
                    cx.listener(|this, _, window, cx| {
                        this.searching = false;
                        window.focus(&this.root, cx);
                        cx.notify();
                    }),
                ))
            })
            .when_some(self.sheet.as_ref(), |root, sheet| {
                let stops = self.menu.is_none();
                root.child(
                    focus::sheet(
                        div().absolute().inset_0(),
                        &sheet.focus,
                        cx.listener(|this, _, window, cx| this.dismiss_sheet(window, cx)),
                    )
                    .child(
                        focus::control(
                            div().size(px(30.)),
                            &sheet.first.clone().tab_stop(stops),
                            gpui::blue(),
                        )
                        .id("first"),
                    )
                    .child(
                        focus::control(
                            div().size(px(30.)),
                            &sheet.last.clone().tab_stop(stops),
                            gpui::blue(),
                        )
                        .id("last"),
                    ),
                )
            })
            .when_some(self.menu.as_ref(), |root, menu| {
                let view = cx.weak_entity();
                root.child(focus::menu(
                    div().absolute().left(px(90.)).top(px(90.)).size(px(80.)),
                    &menu.focus,
                    move |window, cx| {
                        view.update(cx, |this, cx| this.dismiss_menu(window, cx)).unwrap();
                    },
                ))
            })
    }
}

#[gpui::test]
fn focus_returns_after_nested_menu(cx: &mut TestAppContext) {
    cx.update(focus::bind_keys);
    let handle = cx.add_window(Controls::new);
    cx.simulate_keystrokes(handle.into(), "shift-tab");
    handle
        .update(cx, |view, window, cx| {
            assert!(view.button.is_focused(window));
            view.open_sheet(window, cx);
        })
        .unwrap();
    cx.simulate_keystrokes(handle.into(), "tab");
    handle
        .update(cx, |view, window, cx| {
            let sheet = view.sheet.as_ref().unwrap();
            assert!(sheet.first.is_focused(window));
            assert!(!window.is_action_available(&ConfirmPresentation, cx));
        })
        .unwrap();
    cx.simulate_keystrokes(handle.into(), "enter shift-tab");
    handle
        .update(cx, |view, window, cx| {
            assert!(view.sheet.as_ref().unwrap().last.is_focused(window));
            view.open_menu(window, cx);
        })
        .unwrap();
    cx.simulate_keystrokes(handle.into(), "escape");
    handle
        .update(cx, |view, window, _| {
            assert!(view.menu.is_none());
            assert!(view.sheet.as_ref().unwrap().last.is_focused(window));
        })
        .unwrap();
    cx.simulate_keystrokes(handle.into(), "escape");
    handle
        .update(cx, |view, window, _| {
            assert!(view.sheet.is_none());
            assert!(view.button.is_focused(window));
        })
        .unwrap();
}

#[gpui::test]
fn focus_search_preserves_editor_input_and_outside_click(cx: &mut TestAppContext) {
    cx.update(focus::bind_keys);
    let handle = cx.add_window(Controls::new);
    let mut visual = VisualTestContext::from_window(handle.into(), cx);
    visual.simulate_keystrokes("/");
    visual.simulate_keystrokes("/->/");
    handle
        .update(&mut visual, |view, window, _| {
            assert!(view.searching);
            assert!(view.editor.is_focused(window));
            assert_eq!(view.typed, "/");
        })
        .unwrap();
    visual.simulate_click(point(px(15.), px(45.)), Modifiers::none());
    handle
        .update(&mut visual, |view, window, _| {
            assert!(!view.searching);
            assert!(view.clicked);
            assert!(view.button.is_focused(window));
        })
        .unwrap();
}

#[gpui::test]
fn focus_sheet_blocks_the_background_control(cx: &mut TestAppContext) {
    cx.update(focus::bind_keys);
    let handle = cx.add_window(Controls::new);
    let mut visual = VisualTestContext::from_window(handle.into(), cx);
    visual.simulate_accessibility_activation();
    let background_is_accessible = |visual: &mut VisualTestContext| {
        visual.update(|window, cx| {
            window.draw(cx).clear(cx);
            window.debug_a11y_tree_json().unwrap().contains("Open sheet")
        })
    };
    assert!(background_is_accessible(&mut visual));
    handle.update(&mut visual, Controls::open_sheet).unwrap();
    assert!(!background_is_accessible(&mut visual));
    visual.simulate_click(point(px(15.), px(45.)), Modifiers::none());
    handle
        .update(&mut visual, |view, window, cx| {
            assert!(!view.clicked);
            assert!(view.sheet.as_ref().unwrap().focus.contains_focused(window, cx));
        })
        .unwrap();
}

#[gpui::test]
async fn focus_window_close_uses_the_shared_action(cx: &mut TestAppContext) {
    let handle = cx.update(super::open_window).await.unwrap();
    handle
        .update(cx, |_, window, cx| {
            assert!(window.is_action_available(&CloseWindow, cx));
        })
        .unwrap();
    cx.simulate_keystrokes(handle.into(), "ctrl-w");
    assert!(cx.windows().is_empty());
}
