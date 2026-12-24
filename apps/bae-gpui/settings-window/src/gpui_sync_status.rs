//! The top of the Sync page: the state sync is in, why, what to do and when it last finished.

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{shot_elements::labelled_text, GpuiRow, RowText, RowValue};
use bae_gpui_components::{BoxRow, GpuiBox};
use gpui::{div, AnyElement, App, IntoElement, ParentElement, SharedString, Styled, Window};

/// The state in words and its color, then its cause with any countdown under it, its fix and when
/// sync last finished, each only when there is one.
pub struct GpuiSyncStatus {
    pub status: SharedString,
    pub tone: Option<StatusTone>,
    pub cause: Option<SharedString>,
    /// The line under the cause that counts down to when sync goes on.
    pub countdown: Option<AnyElement>,
    /// The fix's button, with what its press runs, and the steps or failure of a sign-in.
    pub fix: Option<AnyElement>,
    pub last_synced: Option<SharedString>,
}

impl GpuiSyncStatus {
    pub fn element(
        self,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let mut status = GpuiRow::new(text!(strings, Localizable, "Status").into_owned());
        status.value = Some(RowValue::Line(RowText { text: self.status, tone: self.tone }));
        status.explained = self.cause.is_some() || self.fix.is_some();
        let mut rows = vec![BoxRow::Row(Box::new(status))];
        let countdown = self.countdown;
        let cause = self.cause.map(|cause| {
            let line =
                labelled_text("sync-cause", cause, GpuiThemeTextStyle::DETAIL.styled_div(true), cx);
            div()
                .flex()
                .flex_col()
                .gap(ThemeSpace::INLINE)
                .child(line)
                .children(countdown)
                .into_any_element()
        });
        let parts: Vec<_> = [cause, self.fix].into_iter().flatten().collect();
        if !parts.is_empty() {
            let explanation = div()
                .w_full()
                .flex()
                .flex_col()
                .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
                .px(ThemeSpace::GROUP)
                .pb(ThemeSpace::RELATED + ThemeSpace::LINE)
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .children(parts);
            rows.push(BoxRow::Explanation(explanation.into_any_element()));
        }
        if let Some(last_synced) = self.last_synced {
            let mut row = GpuiRow::new(text!(strings, Localizable, "Last synced").into_owned());
            row.value = Some(last_synced.into());
            rows.push(BoxRow::Row(Box::new(row)));
        }
        GpuiBox { rows, empty: None }.element(theme, strings, window, cx).into_any_element()
    }
}
