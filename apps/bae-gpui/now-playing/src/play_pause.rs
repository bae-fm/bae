//! The now-playing bar's play and pause.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeIcon},
};
use bae_gpui_bae_kit_views::{PlayPauseControl, PlayPauseLook};
use gpui::{
    div, prelude::FluentBuilder, px, App, FocusHandle, IntoElement, ParentElement, Pixels, Styled,
    Window,
};

use crate::storage_wait_arc::StorageWaitArc;

const SIDE: Pixels = px(48.);

/// The 48-point circle on the tile colour that plays and pauses; while the track arrives from
/// storage an accent arc turns round it.
pub struct GpuiPlayPause<'a> {
    pub focus: &'a FocusHandle,
    pub is_playing: bool,
    /// Whether the loading track waits on storage.
    pub waits_on_storage: bool,
    pub theme: GpuiTheme,
}

impl GpuiPlayPause<'_> {
    /// `set` takes whether a press asks to play or to pause.
    pub fn element(
        self,
        strings: &Strings,
        set: impl Fn(bool, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> impl IntoElement {
        let Self { focus, is_playing, waits_on_storage, theme } = self;
        let control = PlayPauseControl {
            focus,
            is_playing,
            icon_size: GpuiThemeIcon::LARGE,
            side: SIDE,
            look: PlayPauseLook::Bare,
            theme,
        }
        .element(strings, set, cx);
        div()
            .relative()
            .flex_none()
            .size(SIDE)
            .rounded(px(999.))
            .bg(theme.surfaces().tile)
            // A screen reader reads the arc before the button it turns round.
            .when(waits_on_storage, |circle| {
                let label = text!(strings, Localizable, "Downloading the track…").into();
                circle.child(div().absolute().inset_0().child(StorageWaitArc { label, theme }))
            })
            .child(control)
    }
}
