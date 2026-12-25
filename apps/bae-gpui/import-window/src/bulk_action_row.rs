//! One action of the pane for several folders.

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeOpacity, ThemeSpace},
    BridgeCandidateAction,
};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    shot_elements::shown_text,
    StatusChip,
};
use bae_gpui_release_editing::GpuiImportDestination;
use bae_gpui_services::{
    candidate_action_label::CandidateActionLabel,
    import_candidate_action_offer::ImportCandidateActionOffer,
};
use gpui::{
    div, AnyElement, App, FocusHandle, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, Window,
};

use crate::PerformOffer;

/// The control id of `action`'s row.
fn row_id(action: BridgeCandidateAction) -> &'static str {
    match action {
        BridgeCandidateAction::Import => "bulk-import",
        BridgeCandidateAction::Identify => "bulk-identify",
        BridgeCandidateAction::CancelIdentification => "bulk-cancel-identification",
        BridgeCandidateAction::CancelImport => "bulk-cancel-import",
        BridgeCandidateAction::RetryIdentification => "bulk-retry-identification",
        BridgeCandidateAction::ResetToFileMetadata => "bulk-reset-to-file-metadata",
        BridgeCandidateAction::ClearMetadata => "bulk-clear-metadata",
        BridgeCandidateAction::Combine => "bulk-combine",
        BridgeCandidateAction::Separate => "bulk-separate",
        BridgeCandidateAction::Skip => "bulk-skip",
        BridgeCandidateAction::Restore => "bulk-restore",
        BridgeCandidateAction::RevealFolder => "bulk-reveal-folder",
    }
}

/// An action's name and how many of the selected folders it fits. The row of *Import* also shows
/// where the import goes, before the count.
pub struct GpuiBulkActionRow {
    pub offer: ImportCandidateActionOffer,
    /// Where an import goes, on the *Import* row of a library that syncs.
    pub destination: Option<GpuiImportDestination>,
    /// The focus of the row's button.
    pub focus: FocusHandle,
    /// An action runs over the selection, so a press of the row runs nothing. The row looks as
    /// it did.
    pub running: bool,
    pub perform: PerformOffer,
}

impl GpuiBulkActionRow {
    pub fn element(self, theme: GpuiTheme, strings: &Strings, cx: &App) -> AnyElement {
        let Self { offer, destination, focus, running, perform } = self;
        // *Import* and *Combine* get folders into the library.
        let strong =
            matches!(offer.action, BridgeCandidateAction::Import | BridgeCandidateAction::Combine);
        let label = offer.action.label(strings);
        let count = strings.integer(offer.applicable.into());
        let (style, color, tone) = if strong {
            (GpuiThemeTextStyle::STRONG, GpuiThemeColor::TEXT_PRIMARY, StatusTone::Accent)
        } else {
            (GpuiThemeTextStyle::BODY, GpuiThemeColor::TEXT_SECONDARY, StatusTone::Neutral)
        };
        let name = style
            .styled_div(true)
            .min_w_0()
            .text_color(theme.color(color))
            .child(shown_text(label.clone(), cx));
        let chip = StatusChip { label: count.clone().into(), tone, icon: None, solid: false }
            .element(theme, strings, cx);
        let surface = div()
            .w_full()
            .flex()
            .items_center()
            .gap(ThemeSpace::GROUP)
            .px(ThemeSpace::GROUP)
            .py(ThemeSpace::RELATED);
        let surface = if offer.enabled { surface } else { surface.opacity(ThemeOpacity::OFF) };
        let id = row_id(offer.action);
        let enabled = offer.enabled;
        let press = {
            let offer = offer.clone();
            move |window: &mut Window, cx: &mut App| perform(offer.clone(), window, cx)
        };
        match destination {
            None => {
                let spoken = text!(strings, Localizable, "Bulk action %@ %@", label, count);
                let control =
                    Control::new(id, spoken.into_owned(), &focus).enabled(enabled).held(running);
                let mut surface = surface.child(name.flex_1()).child(chip);
                if enabled {
                    surface = surface.hover(|style| style.bg(theme.color(GpuiThemeColor::HOVER)));
                }
                let view = control.element(surface, Role::Button, theme);
                let view = if enabled {
                    view.active(|style| style.bg(theme.color(GpuiThemeColor::PRESSED)))
                } else {
                    view
                };
                control.pressed_button(view, OnReturn::PassOn, press, cx)
            }
            // The button holds the name alone, so that the destination is a control of its own
            // and a press on it starts no import.
            Some(destination) => {
                let value = destination.value(strings);
                let spoken =
                    text!(strings, Localizable, "Bulk action %@ %@ %@", label, value, count);
                let control =
                    Control::new(id, spoken.into_owned(), &focus).enabled(enabled).held(running);
                let button = control.element(div().flex().child(name), Role::Button, theme);
                let mut surface = surface
                    .child(control.pressed_button(button, OnReturn::PassOn, press, cx))
                    .child(div().flex_1())
                    .child(destination.element(theme, strings))
                    .child(chip);
                if enabled {
                    surface = surface.hover(|style| style.bg(theme.color(GpuiThemeColor::HOVER)));
                }
                surface.into_any_element()
            }
        }
    }
}
