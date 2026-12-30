//! The catalogs behind the failures no cell of the band shows.

use bae_gpui_bae_kit::{
    bridge_words::{CatalogFailureWords, StatusTone},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace},
    BridgeCatalogFailure,
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shown_text, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    GpuiButton, StatusGlyph,
};
use gpui::{
    div, AnyElement, App, FocusHandle, InteractiveElement, IntoElement, ParentElement, Styled,
    Window,
};

/// Each failure's catalog and reason on a line of its own, with the one Retry after them.
pub(crate) struct FindOnlineFailureLines<'a> {
    pub failures: &'a [BridgeCatalogFailure],
    /// Whether the band and its rule are drawn above the lines.
    pub follows_band: bool,
    pub retry_focus: &'a FocusHandle,
    /// Whether *Retry* takes no press, as while the release imports.
    pub retry_off: bool,
}

impl FindOnlineFailureLines<'_> {
    pub(crate) fn element(
        self,
        theme: GpuiTheme,
        strings: &Strings,
        retry: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let failed = text!(strings, Localizable, "Failed").into_owned();
        let lines = self.failures.iter().map(|failure| {
            let glyph =
                StatusGlyph { tone: StatusTone::Warning, icon: GpuiThemeIcon::SMALL, muted: false };
            div()
                .flex()
                .items_start()
                .gap(ThemeSpace::RELATED)
                .children(glyph.element(Some(failed.clone().into()), theme, cx))
                .child(div().min_w_0().child(shown_text(failure.line(strings), cx)))
        });
        let label = text!(strings, Localizable, "Retry");
        let retry =
            GpuiButton::new(ButtonKind::Borderless, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("find-online-retry-failures", label, self.retry_focus)
                        .enabled(!self.retry_off),
                    theme,
                    ButtonAction::Press,
                    retry,
                    cx,
                );
        let top = if self.follows_band { ThemeSpace::SECTION } else { ThemeSpace::EDGE };
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .debug_selector(|| "find-online-failure-lines".into())
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::COMPACT)
            .px(ThemeSpace::EDGE)
            .pt(top)
            .pb(ThemeSpace::SECTION)
            .children(lines)
            .child(div().flex().child(retry))
            .into_any_element()
    }
}
