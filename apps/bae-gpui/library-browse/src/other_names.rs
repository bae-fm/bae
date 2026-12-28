//! A person's other names in the person editor.

use std::collections::HashMap;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    strings::Strings, text, theme::GpuiWindowTheme, theme::ThemeSpace, BridgeNameChange,
    BridgeOtherName,
};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind, ButtonSize,
    ButtonTone, GpuiButton,
};
use bae_gpui_form_fields::{BoxedField, EditorEvent, EditorOptions, InputKind, TextEditor};
use gpui::{
    div, AnyElement, Context, ElementId, Entity, EventEmitter, FocusHandle, IntoElement,
    ParentElement, Render, SharedString, Styled, Subscription, Window,
};

/// What the person did to the other names.
pub(crate) enum OtherNameChange {
    Renamed {
        key: String,
        name: String,
    },
    Removed {
        key: String,
    },
    /// The names to add, as their fields have them now.
    Added(Vec<String>),
}

/// Which name a row's field is of.
#[derive(Clone, PartialEq, Eq)]
enum RowName {
    /// A name the library has, by its key.
    Kept(String),
    /// A name the person added, by the order it was added in.
    Added(usize),
}

struct NameRow {
    name: RowName,
    editor: Entity<TextEditor>,
    remove: FocusHandle,
    _edits: Subscription,
}

/// Each name the person's credits print as a field with *Remove* after it, then a field that
/// adds a name with *+ Add*, off until the field has one.
pub struct GpuiOtherNames {
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    kept: Vec<NameRow>,
    added: Vec<NameRow>,
    next_added: usize,
    typed: Entity<TextEditor>,
    add: FocusHandle,
}

impl EventEmitter<OtherNameChange> for GpuiOtherNames {}

impl GpuiOtherNames {
    /// `typed` is what the field that adds a name holds at first.
    pub fn new(
        typed: String,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let words = strings.read(cx);
        let placeholder: SharedString =
            text!(words, Localizable, "Another name").into_owned().into();
        let options = EditorOptions {
            id: "person-another-name".into(),
            label: placeholder.clone(),
            placeholder,
            input: InputKind::Text,
        };
        let typed = BoxedField::editor(options, typed, strings.clone(), theme.clone(), window, cx);
        cx.subscribe(&typed, |_, _, event: &EditorEvent, cx| {
            if let EditorEvent::Edited { .. } = event {
                cx.notify();
            }
        })
        .detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        let add = cx.focus_handle();
        Self { theme, strings, kept: Vec::new(), added: Vec::new(), next_added: 0, typed, add }
    }

    /// Show the names the library has, with the person's `changes` to them.
    pub fn follow(
        &mut self,
        names: &[BridgeOtherName],
        changes: &HashMap<String, BridgeNameChange>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut before = std::mem::take(&mut self.kept);
        for name in names {
            let shown = match changes.get(&name.key) {
                Some(BridgeNameChange::Remove) => continue,
                Some(BridgeNameChange::Rename { name }) => name,
                None => &name.name,
            };
            let row = RowName::Kept(name.key.clone());
            let row = match before.iter().position(|before| before.name == row) {
                Some(at) => {
                    let kept = before.remove(at);
                    kept.editor.update(cx, |editor, cx| editor.set_text(shown.clone(), window, cx));
                    kept
                }
                None => self.row(row, shown.clone(), window, cx),
            };
            self.kept.push(row);
        }
        cx.notify();
    }

    fn row(
        &self,
        name: RowName,
        value: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> NameRow {
        let label = text!(self.strings.read(cx), Localizable, "Other name").into_owned();
        let id = match &name {
            RowName::Kept(key) => format!("person-other-name-{key}"),
            RowName::Added(number) => format!("person-added-name-{number}"),
        };
        let options = EditorOptions {
            id: id.into(),
            label: label.into(),
            placeholder: SharedString::default(),
            input: InputKind::Text,
        };
        let editor = BoxedField::editor(
            options,
            value,
            self.strings.clone(),
            self.theme.clone(),
            window,
            cx,
        );
        let edited = name.clone();
        let edits = cx.subscribe(&editor, move |names, editor, event: &EditorEvent, cx| {
            let EditorEvent::Edited { .. } = event else { return };
            match &edited {
                RowName::Kept(key) => {
                    let (key, name) = (key.clone(), editor.read(cx).text().to_owned());
                    cx.emit(OtherNameChange::Renamed { key, name });
                }
                RowName::Added(_) => names.added_changed(cx),
            }
        });
        NameRow { name, editor, remove: cx.focus_handle(), _edits: edits }
    }

    fn typed_name(&self, cx: &gpui::App) -> Option<String> {
        let name = self.typed.read(cx).text().trim();
        (!name.is_empty()).then(|| name.to_owned())
    }

    fn add_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.typed_name(cx) else { return };
        let row = self.row(RowName::Added(self.next_added), name, window, cx);
        self.next_added += 1;
        self.added.push(row);
        self.typed.update(cx, |editor, cx| editor.set_text(String::new(), window, cx));
        self.added_changed(cx);
    }

    fn remove(&mut self, name: &RowName, cx: &mut Context<Self>) {
        match name {
            RowName::Kept(key) => {
                self.kept.retain(|row| row.name != *name);
                cx.emit(OtherNameChange::Removed { key: key.clone() });
                cx.notify();
            }
            RowName::Added(_) => {
                self.added.retain(|row| row.name != *name);
                self.added_changed(cx);
            }
        }
    }

    fn added_changed(&mut self, cx: &mut Context<Self>) {
        let names = self.added.iter().map(|row| row.editor.read(cx).text().to_owned()).collect();
        cx.emit(OtherNameChange::Added(names));
        cx.notify();
    }
}

impl Render for GpuiOtherNames {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let remove: SharedString = text!(strings, Localizable, "Remove").into_owned().into();
        let add: SharedString = text!(strings, Localizable, "+ Add").into_owned().into();
        let line = |field: &Entity<TextEditor>, button: AnyElement| {
            div()
                .flex()
                .items_center()
                .gap(ThemeSpace::RELATED)
                .child(div().flex_1().min_w_0().child(field.clone()))
                .child(button)
        };
        let rows: Vec<_> = self
            .kept
            .iter()
            .chain(&self.added)
            .map(|row| {
                let id = ElementId::Name(match &row.name {
                    RowName::Kept(key) => format!("person-other-name-remove-{key}").into(),
                    RowName::Added(number) => format!("person-added-name-remove-{number}").into(),
                });
                let (names, name) = (cx.weak_entity(), row.name.clone());
                let button = GpuiButton::new(
                    ButtonKind::Borderless,
                    ButtonSize::Regular,
                    ButtonTone::Destructive,
                )
                .element(
                    Control::new(id, remove.clone(), &row.remove),
                    theme,
                    ButtonAction::Press,
                    move |_, cx| {
                        // A released list has no row to remove.
                        names.update_unless_released(cx, |names, cx| names.remove(&name, cx));
                    },
                    cx,
                );
                line(&row.editor, button)
            })
            .collect();
        let names = cx.weak_entity();
        let adds =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("person-add-name", add, &self.add)
                        .enabled(self.typed_name(cx).is_some()),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| {
                        // A released list has no field to add from.
                        names.update_unless_released(cx, |names, cx| names.add_typed(window, cx));
                    },
                    cx,
                );
        div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED)
            .children(rows)
            .child(line(&self.typed, adds))
    }
}
