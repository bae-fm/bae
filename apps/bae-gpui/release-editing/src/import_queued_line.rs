//! The line that says a release waits in the queue to import.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon},
};
use bae_gpui_bae_kit_views::{control::symbol, shot_elements::shown_text, GpuiItem};
use gpui::{div, AnyElement, App, IntoElement, ParentElement, Styled};

pub struct GpuiImportQueuedLine {
    pub theme: GpuiTheme,
}

impl GpuiImportQueuedLine {
    pub fn element(self, strings: &Strings, cx: &App) -> AnyElement {
        let secondary = self.theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let words = text!(strings, Localizable, "Queued to import").into_owned();
        let mut item = GpuiItem::new(
            div().text_color(secondary).child(shown_text(words, cx)).into_any_element(),
        );
        item.lead = Some(
            symbol("schedule.svg", GpuiThemeIcon::MEDIUM.circle_symbol_size(), secondary)
                .into_any_element(),
        );
        item.center_lead = true;
        item.element(self.theme, TextDirection::translated(strings)).into_any_element()
    }
}
