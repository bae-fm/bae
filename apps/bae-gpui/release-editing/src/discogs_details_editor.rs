//! What Discogs says about the pressing that no other field holds: each detail removable on its
//! own, and a menu adding one more.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_discogs_detail_label,
    bridge_words::BridgeText,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeDiscogsDetail, BridgePressingFactEdit,
};
use bae_gpui_bae_kit_views::{shot_elements::shot_text, GpuiMenuItem, MenuEntry};
use gpui::{div, App, IntoElement, ParentElement, RenderOnce, Styled, Window};

use crate::{
    fact_button::{FactAction, FactButton, FactFace, FactPickerSetup},
    remove_entry_button::GpuiRemoveEntryButton,
};

#[derive(IntoElement)]
pub(crate) struct GpuiDiscogsDetailsEditor {
    pub details: Vec<BridgeDiscogsDetail>,
    /// The pressing holds no detail, as core says, so the control that adds one stands alone.
    pub is_empty: bool,
    /// The details the pressing does not hold yet, as core offers them.
    pub offered: Vec<BridgeDiscogsDetail>,
    pub setup: FactPickerSetup,
}

impl RenderOnce for GpuiDiscogsDetailsEditor {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { details, is_empty, offered, setup } = self;
        let strings = setup.strings.clone();
        let theme = setup.theme;
        let mut rows = Vec::new();
        for (index, detail) in details.into_iter().enumerate() {
            let name = bridge_discogs_detail_label(detail).text(&strings);
            let write = setup.write.clone();
            rows.push(
                div()
                    .flex()
                    .items_center()
                    .gap(ThemeSpace::INLINE)
                    .child(div().child(shot_text(name.clone(), cx)))
                    .child(GpuiRemoveEntryButton {
                        id: ("remove-detail", index).into(),
                        what: name,
                        enabled: setup.enabled,
                        remove: Rc::new(move |window, cx| {
                            write(
                                BridgePressingFactEdit::RemoveDiscogsDetail { detail },
                                window,
                                cx,
                            )
                        }),
                        strings: strings.clone(),
                        theme,
                    }),
            );
        }
        let words = if is_empty {
            text!(&strings, Localizable, "Add detail")
        } else {
            text!(&strings, Localizable, "Add")
        };
        let write = setup.write.clone();
        let menu_strings = strings.clone();
        let lines = Rc::new(move |_: &mut App| {
            offered
                .iter()
                .map(|&detail| {
                    let title = bridge_discogs_detail_label(detail).text(&menu_strings);
                    let write = write.clone();
                    MenuEntry::Item(GpuiMenuItem::new(title, move |window, cx| {
                        write(BridgePressingFactEdit::AddDiscogsDetail { detail }, window, cx)
                    }))
                })
                .collect()
        });
        let add = FactButton {
            id: "add-detail".into(),
            label: text!(&strings, Localizable, "Add detail").into_owned(),
            face: FactFace::Add(words.into_owned().into()),
            action: FactAction::Menu { lines, stack: setup.stack.clone() },
        };
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(ThemeSpace::RELATED + ThemeSpace::LINE)
            .gap_y(ThemeSpace::COMPACT)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .children(rows)
            .child(add.element(setup.enabled, theme, window, cx))
    }
}
