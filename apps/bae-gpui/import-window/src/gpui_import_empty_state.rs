//! What the Import screen shows while bae watches no folder.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeConfig,
};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, shot_elements::shown_text, ButtonAction, ButtonKind,
    ButtonSize, ButtonTone, GpuiButton, WindowAction,
};
use bae_gpui_components::AddDiscogsKeyButton;
use gpui::{
    div, App, Entity, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
};

/// What to do, Import folder, and Add Discogs key while Discogs wants a key, in the middle of
/// the space it fills.
#[derive(IntoElement)]
pub struct GpuiImportEmptyState {
    /// Says whether Discogs can be asked.
    pub config: Entity<BridgeConfig>,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
    /// Opens the folder picker.
    pub on_import_folder: WindowAction,
    /// Opens the settings where the person enters a Discogs key.
    pub on_add_discogs_key: WindowAction,
}

impl RenderOnce for GpuiImportEmptyState {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { config, theme, strings, on_import_folder, on_add_discogs_key } = self;
        let folder_focus = kept_focus("import-empty-folder", window, cx);
        let key_focus = kept_focus("import-empty-key", window, cx);
        let strings = strings.read(cx);
        let line = text!(strings, Localizable, "Add a folder to import music from");
        let import =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "import-folder",
                        text!(strings, Localizable, "Import folder…"),
                        &folder_focus,
                    ),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| on_import_folder(window, cx),
                    cx,
                );
        let add_key = AddDiscogsKeyButton { focus: &key_focus }.element(
            config.read(cx).discogs_key_needed,
            theme,
            strings,
            move |window, cx| on_add_discogs_key(window, cx),
            cx,
        );
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .text_center()
            .gap(ThemeSpace::GROUP)
            .p(ThemeSpace::PAGE)
            .child(
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(SharedString::from(line.into_owned()), cx)),
            )
            .child(div().flex().gap(ThemeSpace::RELATED).child(import).children(add_key))
    }
}
