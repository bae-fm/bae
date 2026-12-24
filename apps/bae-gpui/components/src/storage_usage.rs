use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, ShownFileSize},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    BridgeStorageKind, StorageUsage,
};
use bae_gpui_bae_kit_views::shot_elements::{labelled_image, shot_text};
use gpui::{div, px, App, Div, ParentElement, SharedString, Styled, Window};

use crate::GpuiUsageKey;

/// How much this computer keeps: the total, one bar split by kind, and a key
/// for each kind with its size.
pub struct GpuiStorageUsage<'a>(pub StorageUsage<'a>);

impl GpuiStorageUsage<'_> {
    pub fn element(self, theme: GpuiTheme, strings: &Strings, window: &Window, cx: &App) -> Div {
        let direction = TextDirection::translated(strings);
        let size = |bytes| SharedString::from(ShownFileSize::new(bytes).text(strings));
        let parts = self
            .0
            .segments()
            .map(|segment| {
                let color = segment.accent().colors().selection;
                let title = kind_title(segment.kind, strings);
                (segment.share, color, title, size(segment.bytes))
            })
            .collect::<Vec<_>>();

        // The words move down to the baseline of the larger total.
        let (figure, detail) = (GpuiThemeTextStyle::FIGURE, GpuiThemeTextStyle::DETAIL);
        let lowered = figure.baseline_below_middle(figure.size, cx)
            - detail.baseline_below_middle(detail.size, cx);
        let total = direction
            .row(div())
            .items_center()
            .gap(ThemeSpace::INLINE)
            .child(
                GpuiThemeTextStyle::FIGURE
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(shot_text(size(self.0.total()), cx)),
            )
            .child(
                div()
                    .relative()
                    .top(lowered)
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shot_text(
                        text!(strings, Core, "ui.gpui.settings.storage.on_this_computer")
                            .into_owned(),
                        cx,
                    )),
            );

        // The bar reads as one image, which names each kind and its size.
        let spoken = parts
            .iter()
            .map(|(_, _, title, size)| format!("{title} {size}"))
            .collect::<Vec<_>>()
            .join(&text!(strings, Core, "core.label.list_separator"));
        let segments = direction.row(div()).w_full().h(px(8.)).gap(ThemeSpace::LINE).children(
            parts.iter().map(|&(share, color, ..)| {
                div()
                    .flex_grow(share as f32)
                    .flex_basis(px(0.))
                    .min_w(px(4.))
                    .h_full()
                    .rounded(ThemeRadius::BAR)
                    .bg(color)
            }),
        );
        let bar = labelled_image("storage-usage-bar", spoken.into(), segments, cx);

        let keys = parts.into_iter().map(|(_, color, title, size)| {
            GpuiUsageKey { color, title, size }.element(theme, window, cx)
        });
        let legend = direction
            .row(div())
            .flex_wrap()
            .gap_x(ThemeSpace::GROUP)
            .gap_y(ThemeSpace::INLINE)
            .children(keys);

        GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED)
            .px(ThemeSpace::GROUP)
            .py(ThemeSpace::RELATED + ThemeSpace::LINE)
            .child(total)
            .child(bar)
            .child(legend)
    }
}

/// The word the legend names `kind` with.
fn kind_title(kind: BridgeStorageKind, strings: &Strings) -> SharedString {
    match kind {
        BridgeStorageKind::Pinned => text!(strings, Storage, "Pinned"),
        BridgeStorageKind::Cache => text!(strings, Storage, "Cache"),
        BridgeStorageKind::Library => text!(strings, Storage, "Library"),
        BridgeStorageKind::BeforeReset => text!(strings, Storage, "From before the reset"),
    }
    .into_owned()
    .into()
}
