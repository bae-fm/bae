//! What a shot lists of the elements it draws.

use bae_gpui_bae_kit::theme::{GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace};
use bae_gpui_bae_kit_views::{
    control::Control, modal_overlay, ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton,
};
use bae_gpui_components::{GpuiSheet, GpuiSheetFooter, SheetHeading, SheetLayout};
use bae_gpui_form_fields::{BoxedField, EditorOptions, InputKind};
use bae_gpui_shots_harness::{BaeShotLook, BoardSize, Scene, ShotRenderer};
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, Styled, Window};
use serde_json::Value;

use crate::{
    capture_component,
    gpui_sheet::preview_window,
    registry,
    scenes::{preview, ComponentDraw},
};

const WINDOW: BoardSize = BoardSize { width: 690., height: 600. };

fn list(scene: Scene<ComponentDraw>) -> Value {
    let renderer = ShotRenderer::new().expect("the box has the software renderer");
    let shot = capture_component(&renderer, scene, WINDOW).expect("the scene draws");
    serde_json::from_slice(&shot.json).expect("a shot lists its elements as JSON")
}

fn catalog(name: &str) -> Value {
    let scene = registry().find(|scene| scene.name == name);
    list(scene.unwrap_or_else(|| panic!("no component scene {name}")))
}

fn elements(list: &Value) -> &[Value] {
    list["elements"].as_array().expect("the list has elements")
}

fn element<'a>(list: &'a Value, role: &str, label: &str) -> &'a Value {
    elements(list)
        .iter()
        .find(|element| element["role"] == role && element["label"] == label)
        .unwrap_or_else(|| panic!("no {role} labelled {label}: {list:#}"))
}

fn bound(element: &Value, side: &str) -> f64 {
    element["bounds"][side].as_f64().expect("an element has bounds")
}

#[test]
fn lists_an_alerts_words_and_buttons() {
    let list = catalog("gpui.component.alert.two-buttons");

    // The alert keeps the title's last two words on one line.
    let title = element(&list, "text", "Remove Home music from this\u{a0}computer?");
    let message =
        element(&list, "text", "The library will remain in the cloud and on your other devices.");
    let strong = GpuiThemeTextStyle::STRONG.font().weight.0;
    assert_eq!(title["text"]["weight"], strong.round() as u64, "{list:#}");
    let cancel = element(&list, "button", "Cancel");
    let remove = element(&list, "button", "Remove");
    // The buttons sit side by side below the message.
    assert_eq!(bound(cancel, "y"), bound(remove, "y"), "{list:#}");
    assert!(bound(cancel, "x") < bound(remove, "x"), "{list:#}");
    assert!(bound(cancel, "y") > bound(message, "y"), "{list:#}");
}

#[test]
fn lists_a_spinner_as_progress() {
    let list = catalog("gpui.component.spinner.alone");

    element(&list, "progress", "Loading");
}

fn secret_fields(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let mut field = |id: &'static str, label: &'static str, input, value: &str| {
        let options =
            EditorOptions { id: id.into(), label: label.into(), placeholder: "".into(), input };
        let window_theme = GpuiWindowTheme::fixed(theme, cx);
        let editor = BoxedField::editor(
            options,
            value.to_owned(),
            crate::gpui_presentations::strings(window, cx),
            window_theme,
            window,
            cx,
        );
        editor.update(cx, |editor, _| editor.freeze_caret());
        editor
    };
    let key = field("key", "Access key ID", InputKind::Text, "");
    let empty = field("empty", "Secret access key", InputKind::Secret, "");
    let filled = field("filled", "Passphrase", InputKind::Secret, "sample");
    preview(div().w(px(300.)).flex().flex_col().child(key).child(empty).child(filled))
}

#[test]
fn lists_secure_fields_by_whether_they_are_filled() {
    let list = list(Scene { name: "gpui.element-list.secure-fields", draw: secret_fields });

    let empty = element(&list, "field", "Secret access key");
    assert_eq!((&empty["native"], &empty["value"]), (&"PasswordInput".into(), &"".into()));
    let filled = element(&list, "field", "Passphrase");
    assert_eq!((&filled["native"], &filled["value"]), (&"PasswordInput".into(), &"••••••".into()));
    assert_eq!(element(&list, "field", "Access key ID")["native"], "TextInput");
}

#[test]
fn every_box_lies_in_the_shot_and_every_parent_comes_first() {
    for name in [
        "gpui.component.alert.two-buttons",
        "gpui.component.alert.details",
        "gpui.component.sheet.nested",
        "gpui.component.text-field.label-column",
    ] {
        let list = catalog(name);
        for (index, element) in elements(&list).iter().enumerate() {
            assert!(bound(element, "x") >= -1., "{list:#}");
            assert!(bound(element, "y") >= -1., "{list:#}");
            let right = bound(element, "x") + bound(element, "width");
            assert!(right <= f64::from(WINDOW.width) + 1., "{list:#}");
            let bottom = bound(element, "y") + bound(element, "height");
            assert!(bottom <= f64::from(WINDOW.height) + 1., "{list:#}");
            if let Some(parent) = element["parent"].as_u64() {
                assert!(parent < index as u64, "{list:#}");
            }
            assert!(element["role"] != "button" || element["label"].is_string(), "{list:#}");
        }
    }
}

const SHEET_WIDTH: f32 = 400.;

fn code_sheet(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let button = |id: &'static str, label: &'static str, enabled: bool, cx: &App| {
        GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited).element(
            Control::new(id, label, &cx.focus_handle()).enabled(enabled),
            theme,
            ButtonAction::Press,
            |_, _| {},
            cx,
        )
    };
    let options = EditorOptions {
        id: "code".into(),
        label: "Code".into(),
        placeholder: "Restore code or invite".into(),
        input: InputKind::Text,
    };
    let window_theme = GpuiWindowTheme::fixed(theme, cx);
    let field = BoxedField::editor(
        options,
        String::new(),
        crate::gpui_presentations::strings(window, cx),
        window_theme,
        window,
        cx,
    );
    field.update(cx, |field, _| field.freeze_caret());
    let footer = GpuiSheetFooter {
        leading: Vec::new(),
        trailing: vec![
            button("cancel", "Cancel", true, cx),
            button("continue", "Continue", false, cx),
        ],
    };
    let sheet = GpuiSheet {
        width: px(SHEET_WIDTH),
        layout: SheetLayout::Content(Some(SheetHeading {
            title: "Enter code".into(),
            message: Some("Enter your restore code, or an invite to a library.".into()),
        })),
        content: div().child(field).into_any_element(),
        footer: Some(footer.into_any_element()),
        theme,
        dimmed: false,
    };
    preview_window(cx).child(modal_overlay(sheet, theme, true, window)).into_any_element()
}

#[test]
fn lists_the_sheets_words_field_and_buttons() {
    let name = "gpui.element-list.code-sheet";
    let list = list(Scene { name, draw: code_sheet });

    assert_eq!(list["board"], name);
    assert_eq!(list["platform"], "gpui");
    assert_eq!(list["size"]["width"], 690.);
    assert_eq!(list["size"]["height"], 600.);
    assert_eq!(list["scale"], 2.);
    let sheet = elements(&list)
        .iter()
        .find(|element| element["native"] == "dialog")
        .unwrap_or_else(|| panic!("no sheet: {list:#}"));
    assert_eq!(bound(sheet, "width"), f64::from(SHEET_WIDTH), "{list:#}");
    let left = f64::from((WINDOW.width - SHEET_WIDTH) / 2.);
    assert!((bound(sheet, "x") - left).abs() <= 1., "{list:#}");

    let strong = GpuiThemeTextStyle::STRONG;
    let title = element(&list, "text", "Enter code");
    assert_eq!(title["text"]["size"], f64::from(f32::from(strong.size)), "{list:#}");
    assert_eq!(title["text"]["weight"], strong.font().weight.0.round() as u64, "{list:#}");
    assert!(title["text"]["color"].as_str().unwrap().starts_with("#F2F2F4"), "{list:#}");
    let edge = f64::from(f32::from(ThemeSpace::EDGE));
    let near = |length: f64, expected: f64| (length - expected).abs() <= 1.;
    assert!(near(bound(title, "x"), bound(sheet, "x") + edge), "{list:#}");
    let top = bound(sheet, "y") + f64::from(f32::from(ThemeSpace::EDGE + ThemeSpace::LINE));
    assert!(near(bound(title, "y"), top), "{list:#}");
    let message = element(&list, "text", "Enter your restore code, or an invite to a library.");
    assert_eq!(message["text"]["weight"], 400, "{list:#}");
    // The field fills the sheet between its insets.
    let field = element(&list, "field", "Code");
    assert_eq!(field["native"], "TextInput", "{list:#}");
    assert_eq!(field["placeholder"], "Restore code or invite", "{list:#}");
    assert!(near(bound(field, "x"), bound(sheet, "x") + edge), "{list:#}");
    assert!(near(bound(field, "width"), bound(sheet, "width") - 2. * edge), "{list:#}");

    assert_eq!(element(&list, "button", "Cancel")["enabled"], true);
    assert_eq!(element(&list, "button", "Continue")["enabled"], false);
}
