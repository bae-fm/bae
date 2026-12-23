//! What the pressing is made of: each carrier by name with its count shown and stepped, a
//! control removing it, and a menu adding one more carrier.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_medium_label,
    bridge_words::BridgeText,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeMediaCount, BridgeMedium, BridgePressingFactEdit,
};
use bae_gpui_bae_kit_views::{control::Control, shot_elements::shot_text, GpuiMenuItem, MenuEntry};
use bae_gpui_components::GpuiStepper;
use gpui::{div, App, ElementId, IntoElement, ParentElement, RenderOnce, Styled, Window};

use crate::{
    fact_button::{FactAction, FactButton, FactFace, FactPickerSetup},
    remove_entry_button::GpuiRemoveEntryButton,
};

#[derive(IntoElement)]
pub(crate) struct GpuiMediaCountsEditor {
    pub media: Vec<BridgeMediaCount>,
    /// The pressing names no medium, as core says, so the control that adds one stands alone.
    pub is_empty: bool,
    /// The media the pressing does not hold yet, as core offers them.
    pub offered: Vec<BridgeMedium>,
    pub setup: FactPickerSetup,
}

impl RenderOnce for GpuiMediaCountsEditor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { media, is_empty, offered, setup } = self;
        let strings = setup.strings.clone();
        let theme = setup.theme;
        let write = setup.write.clone();
        // Sends one medium's new count, with zero removing it, for core to apply to the media
        // it holds.
        let count = move |medium, count, window: &mut Window, cx: &mut App| {
            let media_count = BridgeMediaCount { medium, count };
            write(BridgePressingFactEdit::MediumCount { media_count }, window, cx)
        };
        let mut rows = Vec::new();
        for (index, counted) in media.into_iter().enumerate() {
            let medium = counted.medium;
            let name = bridge_medium_label(medium).text(&strings);
            let label = text!(&strings, Localizable, "Number of %@", name).into_owned();
            let id: ElementId = ("medium-count", index).into();
            let focus =
                window.use_keyed_state((id.clone(), "focus"), cx, |_, cx| cx.focus_handle());
            let step = count.clone();
            let stepper = GpuiStepper {
                control: Control::new(id, label, focus.read(cx)).enabled(setup.enabled),
                value: counted.count.min(99) as i32,
                theme,
            }
            .on_change(move |value, window, cx| step(medium, value.unsigned_abs(), window, cx), cx);
            let remove = count.clone();
            rows.push(
                div()
                    .flex()
                    .items_center()
                    .gap(ThemeSpace::COMPACT)
                    .child(div().child(shot_text(name.clone(), cx)))
                    .child(
                        div()
                            .font(GpuiThemeTextStyle::BODY.tabular_font())
                            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                            .child(shot_text(format!("\u{00d7}{}", counted.count), cx)),
                    )
                    .child(stepper)
                    .child(GpuiRemoveEntryButton {
                        id: ("remove-medium", index).into(),
                        what: name,
                        enabled: setup.enabled,
                        remove: Rc::new(move |window, cx| remove(medium, 0, window, cx)),
                        strings: strings.clone(),
                        theme,
                    }),
            );
        }
        let words = if is_empty {
            text!(&strings, Localizable, "Add medium")
        } else {
            text!(&strings, Localizable, "Add")
        };
        let menu_strings = strings.clone();
        let lines = Rc::new(move |_: &mut App| {
            offered
                .iter()
                .map(|&medium| {
                    let title = bridge_medium_label(medium).text(&menu_strings);
                    let count = count.clone();
                    MenuEntry::Item(GpuiMenuItem::new(title, move |window, cx| {
                        count(medium, 1, window, cx)
                    }))
                })
                .collect()
        });
        let add = FactButton {
            id: "add-medium".into(),
            label: text!(&strings, Localizable, "Add medium").into_owned(),
            face: FactFace::Add(words.into_owned().into()),
            action: FactAction::Menu { lines, stack: setup.stack.clone() },
        };
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .flex()
            .flex_wrap()
            .items_center()
            .gap(ThemeSpace::GROUP)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .children(rows)
            .child(add.element(setup.enabled, theme, window, cx))
    }
}
