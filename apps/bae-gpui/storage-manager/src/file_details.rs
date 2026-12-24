use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, ShownFileSize},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    BridgeFile,
};
use bae_gpui_bae_kit_views::{shot_elements::shot_text, GpuiDivider, WindowAction};
use bae_gpui_components::{GpuiFact, GpuiFactsGrid, LineCut, WindowFrame};
use gpui::{div, prelude::FluentBuilder, App, Div, FocusHandle, ParentElement, Styled, Window};

use crate::QueueRow;

/// The details of the file selected in the storage inspector: its name, the folder it is in, what
/// kind of file it is, its audio format and its size, with the button that closes them.
pub struct GpuiFileDetails {
    pub file: BridgeFile,
    pub close_focus: FocusHandle,
    pub on_close: WindowAction,
}

impl GpuiFileDetails {
    pub fn element(self, theme: GpuiTheme, strings: &Strings, window: &Window, cx: &App) -> Div {
        let direction = TextDirection::translated(strings);
        let file = self.file;
        let close = QueueRow::cancel_button(
            "storage-file-close",
            text!(strings, Localizable, "Close file details").into_owned().into(),
            &self.close_focus,
            theme,
            self.on_close,
            cx,
        );
        let name = GpuiThemeTextStyle::HEADING
            .styled_div(true)
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_overflow(LineCut::FileName.overflow())
            .child(shot_text(file.name.clone(), cx));
        let fact =
            |id: &'static str, label: std::borrow::Cow<'static, str>, value: String| GpuiFact {
                id: id.into(),
                label: label.into_owned().into(),
                value: value.into(),
                numeric: false,
            };
        let folder = file.folder.clone().map(|folder| {
            fact("storage-file-folder", text!(strings, Localizable, "Folder"), folder)
        });
        let kind =
            fact("storage-file-kind", text!(strings, Localizable, "Kind"), file.kind.text(strings));
        let format = file.audio_format.as_ref().map(|format| {
            fact("storage-file-format", text!(strings, Localizable, "Format"), format.text(strings))
        });
        let size = GpuiFact {
            numeric: true,
            ..fact(
                "storage-file-size",
                text!(strings, Localizable, "Size"),
                ShownFileSize::new(file.file_size).text(strings),
            )
        };
        let facts = folder.into_iter().chain([kind]).chain(format).chain([size]).collect();
        // The panel reaches the window's bottom corner on its trailing side, which a frame that
        // bae draws rounds while the window is not maximized.
        let rounded =
            matches!(WindowFrame::for_window(window), WindowFrame::Client { maximized: false, .. });
        let body = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::GROUP)
            .px(ThemeSpace::EDGE)
            .pt(ThemeSpace::GROUP + ThemeSpace::LINE)
            .pb(ThemeSpace::EDGE)
            .bg(theme.surfaces().elevated)
            .when(rounded, |body| match direction.is_rtl() {
                true => body.rounded_bl(ThemeRadius::WINDOW),
                false => body.rounded_br(ThemeRadius::WINDOW),
            })
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(
                direction
                    .row(div())
                    .items_center()
                    .gap(ThemeSpace::RELATED)
                    .child(name)
                    .child(close),
            )
            .child(GpuiFactsGrid { facts, wide: false }.element(theme, direction, cx));
        div().w_full().child(GpuiDivider::horizontal().element(theme, window)).child(body)
    }
}
