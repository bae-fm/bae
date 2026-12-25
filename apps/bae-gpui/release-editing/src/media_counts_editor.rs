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
use bae_gpui_bae_kit_views::{control::Control, focus::kept_focus, shot_elements::shown_text};
use bae_gpui_components::GpuiStepper;
use gpui::{div, App, ElementId, IntoElement, ParentElement, RenderOnce, Styled, Window};

use crate::{fact_button::FactPickerSetup, remove_entry_button::GpuiRemoveEntryButton};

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
            let name = bridge_medium_label(medium).text(strings.read(cx));
            let label = text!(strings.read(cx), Localizable, "Number of %@", name).into_owned();
            let id: ElementId = ("medium-count", index).into();
            let focus = kept_focus(id.clone(), window, cx);
            let step = count.clone();
            let stepper = GpuiStepper {
                control: Control::new(id, label, &focus).enabled(setup.enabled),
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
                    .child(div().child(shown_text(name.clone(), cx)))
                    .child(
                        div()
                            .font(GpuiThemeTextStyle::BODY.tabular_font())
                            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                            .child(shown_text(
                                text!(
                                    strings.read(cx),
                                    Localizable,
                                    "×%lld",
                                    i64::from(counted.count)
                                )
                                .into_owned(),
                                cx,
                            )),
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
        let choices = offered
            .into_iter()
            .map(|medium| {
                let title = bridge_medium_label(medium).text(strings.read(cx));
                let media_count = BridgeMediaCount { medium, count: 1 };
                (title, BridgePressingFactEdit::MediumCount { media_count })
            })
            .collect();
        let words = text!(strings.read(cx), Localizable, "Add medium").into_owned();
        let add = setup.add_button("add-medium", words, is_empty, choices, window, cx);
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .flex()
            .flex_wrap()
            .items_center()
            .gap(ThemeSpace::GROUP)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .children(rows)
            .child(add)
    }
}
