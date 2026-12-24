//! A fact of the pressing chosen from a menu of the vocabulary's values, or left not stated: the
//! release's status, or what it is sold in.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_packagings, bridge_release_statuses, bridge_words::BridgeText, text, BridgePackaging,
    BridgePressingFactEdit, BridgeReleaseStatus,
};
use bae_gpui_bae_kit_views::{GpuiMenuItem, MenuEntry};
use gpui::{ElementId, IntoElement, RenderOnce};

use crate::fact_button::FactPickerSetup;

#[derive(IntoElement)]
pub(crate) struct GpuiOptionalFactPicker<Value: BridgeText + Clone + PartialEq + 'static> {
    pub id: ElementId,
    /// What a screen reader calls the picker.
    pub name: String,
    pub value: Option<Value>,
    /// The vocabulary's values, in the order the menu lists them.
    pub options: fn() -> Vec<Value>,
    /// The edit that sets the fact to a value, or to not stated.
    pub edit: fn(Option<Value>) -> BridgePressingFactEdit,
    pub setup: FactPickerSetup,
}

impl GpuiOptionalFactPicker<BridgeReleaseStatus> {
    /// How official the release is.
    pub(crate) fn status(
        value: Option<BridgeReleaseStatus>,
        name: String,
        setup: FactPickerSetup,
    ) -> Self {
        Self {
            id: "status".into(),
            name,
            value,
            options: bridge_release_statuses,
            edit: |status| BridgePressingFactEdit::Status { status },
            setup,
        }
    }
}

impl GpuiOptionalFactPicker<BridgePackaging> {
    /// What the release is sold in.
    pub(crate) fn packaging(
        value: Option<BridgePackaging>,
        name: String,
        setup: FactPickerSetup,
    ) -> Self {
        Self {
            id: "packaging".into(),
            name,
            value,
            options: bridge_packagings,
            edit: |packaging| BridgePressingFactEdit::Packaging { packaging },
            setup,
        }
    }
}

impl<Value: BridgeText + Clone + PartialEq + 'static> RenderOnce for GpuiOptionalFactPicker<Value> {
    fn render(self, window: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        let Self { id, name, value, options, edit, setup } = self;
        let strings = setup.strings.clone();
        let shown = value.as_ref().map(|value| value.text(strings.read(cx)).into());
        let write = setup.write.clone();
        let lines = Rc::new(move |cx: &mut gpui::App| {
            let strings = strings.read(cx);
            let line = |title: String, choice: Option<Value>| {
                let checked = choice == value;
                let write = write.clone();
                MenuEntry::Item(
                    GpuiMenuItem::new(title, move |window, cx| {
                        write(edit(choice.clone()), window, cx)
                    })
                    .checked(checked),
                )
            };
            let none = line(text!(strings, Localizable, "Not stated").into_owned(), None);
            let rest = options().into_iter().map(|value| line(value.text(strings), Some(value)));
            std::iter::once(none).chain(rest).collect()
        });
        setup.button(id, name, shown, lines, window, cx)
    }
}
