use super::tests::counted;
use bae_gpui_bae_kit::{
    strings::{LocalePreferences, MessageBugs, Strings},
    theme::{GpuiTheme, GpuiWindowTheme},
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_form_fields::{
    BoxedField, ChipValue, EditorOptions, FieldPiece, InputKind, TextEditor,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    actions, div, px, size, AppContext, ClipboardItem, Context, Entity, EntityInputHandler,
    Focusable, InteractiveElement, IntoElement, KeyBinding, ParentElement, Render, Styled,
    TestAppContext, VisualTestContext, Window, WindowAppearance, WindowHandle,
};

actions!(input_test, [Playback]);

struct InputWindow {
    editor: Entity<TextEditor>,
    playback: usize,
}

impl Render for InputWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = div()
            .p_4()
            .key_context("Player")
            .on_action(cx.listener(|view, _: &Playback, _, _| view.playback += 1))
            .child(self.editor.clone());
        ViewWorkCounter::root(root, cx)
    }
}

/// The app's English strings.
fn english(cx: &mut gpui::App) -> Entity<Strings> {
    let locales = LocalePreferences { languages: vec!["en-US".into()], ..Default::default() };
    cx.new(|_| Strings::new(locales.resolve(), MessageBugs::new(|message| panic!("{message}"))))
}

fn keys(
    cx: &mut TestAppContext,
    counter: &ViewWorkCounter,
    window: impl Into<gpui::AnyWindowHandle>,
    keys: &str,
) {
    let window = window.into();
    let budget = WorkBudget::discrete("Press a key in a field");
    let mut typing = cx.clone();
    counted(cx, counter, budget, || typing.simulate_keystrokes(window, keys));
}

fn open(
    cx: &mut TestAppContext,
    kind: InputKind,
    text: &str,
) -> (WindowHandle<InputWindow>, ViewWorkCounter) {
    let counter = cx.update(ViewWorkCounter::install);
    cx.update(|cx| {
        cx.bind_keys([KeyBinding::new("space", Playback, Some("Player && !BaeTextEditor"))])
    });
    let handle = cx.open_window(size(px(320.), px(160.)), |window, cx| {
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        let theme = GpuiWindowTheme::fixed(theme, cx);
        let editor = BoxedField::editor(
            EditorOptions {
                id: "input".into(),
                label: "Text".into(),
                placeholder: "".into(),
                input: kind,
            },
            text.to_owned(),
            english(cx),
            theme,
            window,
            cx,
        );
        editor.update(cx, |editor, cx| {
            editor.freeze_caret();
            editor.focus_handle(cx).focus(window, cx);
        });
        InputWindow { editor, playback: 0 }
    });
    handle.update(cx, |_, window, _| window.activate_window()).unwrap();
    cx.run_until_parked();
    (handle, counter)
}

#[gpui::test]
fn composition_precedes_shortcuts(_cx: &mut TestAppContext) {
    use std::sync::Arc;

    use bae_gpui_bae_kit::fonts::{load_bundled_fonts, TEXT_FAMILY};
    use gpui::TestDispatcher;
    use gpui_renderer_wgpu::CosmicTextSystem;

    let platform = Arc::new(CosmicTextSystem::new_without_system_fonts(TEXT_FAMILY));
    load_bundled_fonts(platform.as_ref()).unwrap();
    let cx = &mut TestAppContext::build_with_text_system(TestDispatcher::new(0), None, platform);
    let prefix = "abcdef ".repeat(24);
    let original = format!("{prefix}😀e\u{301}z");
    let start = prefix.len();
    let (window, counter) = open(cx, InputKind::Text, &original);
    let mut input = VisualTestContext::from_window(window.into(), cx);
    input.simulate_scale_factor_change(1.25);
    window
        .update(cx, |view, window, cx| {
            view.editor.update(cx, |editor, cx| {
                editor.set_selected_text_range(start..start + 4, window, cx);
                editor.replace_and_mark_text_in_range(None, "かな", Some(1..1), window, cx);
                assert_eq!(editor.marked_text_range(window, cx), Some(start..start + 2));
                assert_eq!(
                    editor.selected_text_range(false, window, cx).unwrap().range,
                    start + 1..start + 1
                );
                assert_eq!(editor.text(), original);
            });
        })
        .unwrap();
    cx.run_until_parked();
    let bounds = input.debug_bounds("input").unwrap();
    window
        .update(cx, |view, window, cx| {
            view.editor.update(cx, |editor, cx| {
                let caret =
                    editor.bounds_for_range(start + 1..start + 1, bounds, window, cx).unwrap();
                assert!(bounds.contains(&caret.center()));
                assert!(caret.center().x > bounds.center().x);
                assert_eq!(
                    editor.character_index_for_point(caret.center(), window, cx),
                    Some(start + 1)
                );
            });
        })
        .unwrap();

    keys(cx, &counter, window, "enter");
    keys(cx, &counter, window, "escape");
    window
        .update(cx, |view, window, cx| {
            assert_eq!(view.playback, 0);
            view.editor.update(cx, |editor, cx| {
                assert!(editor.marked_text_range(window, cx).is_none());
                assert_eq!(
                    editor.selected_text_range(false, window, cx).unwrap().range,
                    start..start + 4
                );
                editor.replace_and_mark_text_in_range(None, "かな", None, window, cx);
                editor.replace_text_in_range(None, "仮名", window, cx);
                assert_eq!(editor.text(), format!("{prefix}仮名z"));
            });
        })
        .unwrap();

    keys(cx, &counter, window, "ctrl-z");
    window
        .update(cx, |view, window, cx| {
            view.editor.update(cx, |editor, cx| {
                assert_eq!(editor.text(), original);
                editor.replace_and_mark_text_in_range(None, "かな", None, window, cx);
            });
            window.blur(cx);
        })
        .unwrap();
    cx.run_until_parked();
    window
        .update(cx, |view, window, cx| {
            view.editor.update(cx, |editor, cx| {
                assert!(editor.marked_text_range(window, cx).is_none());
                assert_eq!(editor.text(), original);
            });
            assert_eq!(view.playback, 0);
        })
        .unwrap();
}

#[gpui::test]
fn clipboard_preserves_one_token_as_plain_text_in_a_text_field(cx: &mut TestAppContext) {
    let (window, counter) = open(cx, InputKind::Text, "");
    cx.update(|cx| {
        cx.write_to_clipboard(ClipboardItem::new_string_with_json_metadata(
            "Catalog number".into(),
            ("file-name-token", 1),
        ))
    });
    keys(cx, &counter, window, "ctrl-v");
    cx.read(|cx| assert_eq!(window.read(cx).unwrap().editor.read(cx).text(), "Catalog number"));
}

#[gpui::test]
fn clipboard_preserves_one_token_as_a_chip_in_a_name_field(cx: &mut TestAppContext) {
    let (window, counter) = open(cx, InputKind::Text, "");
    let values = vec![ChipValue { kind: "title", name: "Title".into() }];
    window
        .update(cx, |view, window, cx| {
            view.editor.update(cx, |editor, cx| {
                editor.set_chips(values, cx);
                editor.set_pieces(&[FieldPiece::Chip(0)], window, cx);
            })
        })
        .unwrap();
    for chord in ["ctrl-a", "ctrl-c", "ctrl-v", "ctrl-v"] {
        keys(cx, &counter, window, chord);
    }
    cx.read(|cx| {
        let item = cx.read_from_clipboard().expect("the chip is on the clipboard");
        assert_eq!(item.text().as_deref(), Some("Title"));
        let pieces = window.read(cx).unwrap().editor.read(cx).pieces();
        assert_eq!(pieces, [FieldPiece::Chip(0), FieldPiece::Chip(0)]);
    });
}

#[gpui::test]
fn clipboard_preserves_one_token_grouped_paste_and_undo(cx: &mut TestAppContext) {
    let (window, counter) = open(cx, InputKind::GroupedCode, "");
    cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string("ABCD\r\n1234 xyz".into())));
    keys(cx, &counter, window, "ctrl-v");
    cx.read(|cx| assert_eq!(window.read(cx).unwrap().editor.read(cx).text(), "ABCD 1234 xyz"));
    keys(cx, &counter, window, "ctrl-z");
    cx.read(|cx| assert!(window.read(cx).unwrap().editor.read(cx).text().is_empty()));
}

#[gpui::test]
fn clipboard_preserves_one_token_password_copy_and_cut_are_disabled(cx: &mut TestAppContext) {
    let (window, counter) = open(cx, InputKind::Secret, "sample password");
    cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string("existing clipboard".into())));
    for chord in ["ctrl-a", "ctrl-c", "ctrl-x"] {
        keys(cx, &counter, window, chord);
    }
    window
        .update(cx, |view, _, cx| {
            assert_eq!(view.editor.read(cx).text(), "sample password");
            assert_eq!(
                cx.read_from_clipboard().unwrap().text().as_deref(),
                Some("existing clipboard")
            );
        })
        .unwrap();
}

#[gpui::test]
fn pin_replace_and_disabled_focus(cx: &mut TestAppContext) {
    let (window, counter) = open(cx, InputKind::Digits(4), "4821");
    window
        .update(cx, |view, window, cx| {
            view.editor.update(cx, |editor, cx| editor.focus_and_select(window, cx));
        })
        .unwrap();
    for digit in ["0", "0", "3", "5"] {
        keys(cx, &counter, window, digit);
    }
    cx.read(|cx| assert_eq!(window.read(cx).unwrap().editor.read(cx).text(), "0035"));
    window
        .update(cx, |view, window, cx| {
            view.editor.update(cx, |editor, cx| {
                editor.set_enabled(false, window, cx);
                editor.focus_and_select(window, cx);
                assert!(!editor.focus_handle(cx).is_focused(window));
            });
        })
        .unwrap();
}

#[gpui::test]
fn port_filters_paste_to_five_ascii_digits(cx: &mut TestAppContext) {
    let (window, counter) = open(cx, InputKind::Digits(5), "");
    cx.update(|cx| cx.write_to_clipboard(ClipboardItem::new_string("０0:12a-34567".into())));
    keys(cx, &counter, window, "ctrl-v");
    cx.read(|cx| assert_eq!(window.read(cx).unwrap().editor.read(cx).text(), "01234"));
}

struct ModalSearch {
    field: Entity<bae_gpui_components::GpuiSearchField>,
    root: gpui::FocusHandle,
    edits: Vec<String>,
    escapes: usize,
    _events: gpui::Subscription,
}

impl Render for ModalSearch {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = bae_gpui_bae_kit_views::focus::window_root(div(), &self.root)
            .child(div().tab_group().key_context("Modal").child(self.field.clone()));
        ViewWorkCounter::root(root, cx)
    }
}

#[gpui::test]
fn composition_precedes_shortcuts_in_modal_search(cx: &mut TestAppContext) {
    use bae_gpui_components::{GpuiSearchField, SearchEvent, SearchFieldKind};
    use gpui::AppContext;

    cx.update(bae_gpui_bae_kit_views::focus::bind_keys);
    let counter = cx.update(ViewWorkCounter::install);
    let window = cx.open_window(size(px(320.), px(160.)), |window, cx| {
        let root = cx.focus_handle();
        root.focus(window, cx);
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        let theme = GpuiWindowTheme::fixed(theme, cx);
        let field = cx.new(|cx| {
            GpuiSearchField::new(
                SearchFieldKind::Search,
                EditorOptions {
                    id: "search".into(),
                    label: "Search".into(),
                    placeholder: "Search".into(),
                    input: InputKind::Text,
                },
                String::new(),
                theme,
                english(cx),
                window,
                cx,
            )
        });
        field.read(cx).editor().clone().update(cx, |editor, _| editor.freeze_caret());
        let events =
            cx.subscribe_in(&field, window, |host: &mut ModalSearch, _, event, _, _| match event {
                SearchEvent::Edited(text) => host.edits.push(text.clone()),
                SearchEvent::Escaped => host.escapes += 1,
            });
        ModalSearch { field, root, edits: Vec::new(), escapes: 0, _events: events }
    });
    window.update(cx, |_, window, _| window.activate_window()).unwrap();
    keys(cx, &counter, window, "tab");
    keys(cx, &counter, window, "shift-a");
    window
        .update(cx, |host, window, cx| {
            assert_eq!(host.edits, ["A"]);
            let editor = host.field.read(cx).editor().clone();
            editor.update(cx, |editor, cx| {
                assert!(editor.focus_handle(cx).is_focused(window));
                editor.replace_and_mark_text_in_range(None, "かな", None, window, cx);
            });
        })
        .unwrap();
    keys(cx, &counter, window, "escape");
    window
        .update(cx, |host, _, _| {
            assert_eq!(host.edits, ["A"]);
            assert_eq!(host.escapes, 0);
        })
        .unwrap();
    keys(cx, &counter, window, "escape");
    window.update(cx, |host, _, _| assert_eq!(host.escapes, 1)).unwrap();
}
