//! The plain button of the release's fields: a chosen fact that opens its choices, or the
//! words that add an entry to a list.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle},
    BridgePressingFactEdit,
};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    focus::kept_focus,
    shot_elements::{shot_button, shown_text, Role as ShotRole, Semantics},
    GpuiButton, GpuiMenuItem, MenuEntry, MenuKind, MenuLines, MenuOpener, MenuPlacement,
    MenuRequest, Presentations, WindowAction,
};
use bae_gpui_form_fields::AddEntryLabel;
use gpui::{
    div, prelude::FluentBuilder, App, ElementId, Entity, IntoElement, ParentElement, RenderOnce,
    Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

/// The form's mark for a field with no value. A symbol, so it is the same in every language.
pub(crate) const EMPTY_MARK: &str = "\u{2014}";

/// Sends one change of a pressing fact.
pub(crate) type PressingFactWrite = Rc<dyn Fn(BridgePressingFactEdit, &mut Window, &mut App)>;

/// What the editors and pickers of the pressing's facts share.
#[derive(Clone)]
pub(crate) struct FactPickerSetup {
    pub write: PressingFactWrite,
    pub enabled: bool,
    pub stack: Entity<Presentations>,
    pub strings: Entity<Strings>,
    pub theme: GpuiTheme,
}

impl FactPickerSetup {
    /// A picker's button: the chosen value, which opens `lines`.
    pub(crate) fn button(
        &self,
        id: ElementId,
        name: String,
        value: Option<SharedString>,
        lines: MenuLines,
        window: &mut Window,
        cx: &mut App,
    ) -> GpuiFactButton {
        FactButton {
            id,
            label: name,
            face: FactFace::Value(value),
            action: FactAction::Menu { lines, stack: self.stack.clone() },
        }
        .element(self.enabled, self.theme, window, cx)
    }

    /// The button that adds one more value of a fact, chosen from a menu of `choices`, each a
    /// title with the edit that adds it. `words` name the button. It shows them whole while it
    /// stands `alone`, and says Add after the values it follows.
    pub(crate) fn add_button(
        &self,
        id: &'static str,
        words: String,
        alone: bool,
        choices: Vec<(String, BridgePressingFactEdit)>,
        window: &mut Window,
        cx: &mut App,
    ) -> GpuiFactButton {
        let face = if alone {
            words.clone()
        } else {
            text!(self.strings.read(cx), Localizable, "Add").into_owned()
        };
        let write = self.write.clone();
        let lines: MenuLines = Rc::new(move |_: &mut App| {
            choices
                .iter()
                .map(|(title, edit)| {
                    let (write, edit) = (write.clone(), edit.clone());
                    MenuEntry::Item(GpuiMenuItem::new(title.clone(), move |window, cx| {
                        write(edit.clone(), window, cx)
                    }))
                })
                .collect()
        });
        FactButton {
            id: id.into(),
            label: words,
            face: FactFace::Add(face.into()),
            action: FactAction::Menu { lines, stack: self.stack.clone() },
        }
        .element(self.enabled, self.theme, window, cx)
    }
}

/// A [`GpuiFactButton`] before it has its focus.
pub(crate) struct FactButton {
    pub id: ElementId,
    /// What a screen reader calls the button.
    pub label: String,
    pub face: FactFace,
    pub action: FactAction,
}

impl FactButton {
    pub(crate) fn element(
        self,
        enabled: bool,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> GpuiFactButton {
        let focus = kept_focus(self.id.clone(), window, cx);
        let control = Control::new(self.id, self.label, &focus).enabled(enabled);
        GpuiFactButton { control, face: self.face, action: self.action, theme }
    }
}

pub(crate) enum FactFace {
    /// The chosen value, or the empty mark while there is none.
    Value(Option<SharedString>),
    /// + and the words, in the accent.
    Add(SharedString),
}

/// What pressing a button does.
pub(crate) enum FactAction {
    Press(WindowAction),
    /// Opens these lines under the button.
    Menu {
        lines: MenuLines,
        stack: Entity<Presentations>,
    },
}

#[derive(IntoElement)]
pub(crate) struct GpuiFactButton {
    /// Its label is what a screen reader calls the button.
    pub control: Control,
    pub face: FactFace,
    pub action: FactAction,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiFactButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { control, face, action, theme } = self;
        let (face, value) = match face {
            FactFace::Value(value) => {
                let color = if value.is_some() {
                    GpuiThemeColor::TEXT_PRIMARY
                } else {
                    GpuiThemeColor::TEXT_TERTIARY
                };
                let shown = value.unwrap_or_else(|| EMPTY_MARK.into());
                let face = GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .text_color(theme.color(color))
                    .child(shown_text(shown.clone(), cx))
                    .into_any_element();
                (face, Some(shown))
            }
            FactFace::Add(words) => {
                (AddEntryLabel::element(words, theme, cx).into_any_element(), None)
            }
        };
        let (press, expanded, record) = match action {
            FactAction::Press(press) => (press, None, None),
            FactAction::Menu { lines, stack } => {
                let opener = MenuOpener::of(&control.id, &stack, window, cx);
                let expanded = opener.is_open(cx);
                let record = opener.anchor().record();
                let press: WindowAction = Rc::new(move |window, cx| {
                    let lines = lines.clone();
                    opener.press(
                        |button, cx| MenuRequest {
                            entries: lines(cx),
                            kind: MenuKind::Menu,
                            placement: MenuPlacement::Below(button),
                            highlighted: None,
                        },
                        window,
                        cx,
                    );
                });
                (press, Some(expanded), Some(record))
            }
        };
        let role = if value.is_some() { Role::ComboBox } else { Role::Button };
        let view = div().flex().child(face);
        let view = view.when(!control.enabled, |view| view.opacity(GpuiButton::disabled_opacity()));
        let view = control
            .element(view, role, theme)
            .when_some(value.clone(), |view, value| view.aria_value(value))
            .when_some(expanded, |view, expanded| view.aria_expanded(expanded));
        let role = match (&value, expanded) {
            (Some(_), _) => (ShotRole::Popup, "combobox"),
            (None, Some(_)) => (ShotRole::Popup, "Button"),
            (None, None) => (ShotRole::Button, "Button"),
        };
        let mut semantics = Semantics::new(role.0, role.1);
        semantics.label = Some(control.label.to_string());
        semantics.value = value.map(Into::into);
        semantics.enabled = control.enabled;
        let button = control.action(view, OnReturn::PassOn, move |window, cx| press(window, cx));
        div()
            .relative()
            .flex()
            .child(shot_button(button.menu(expanded.is_some()), semantics, &control.focus, cx))
            .children(record)
    }
}
