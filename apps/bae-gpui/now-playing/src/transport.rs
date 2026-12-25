//! The now-playing bar's transport.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_next_repeat_mode,
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeIcon, ThemeSize, ThemeSpace},
    BridgeRepeatMode,
};
use bae_gpui_bae_kit_views::{control::Control, ButtonAction, WindowAction};
use bae_gpui_components::{GpuiIconButton, IconButtonLook};
use bae_gpui_playback_panes::{GpuiShuffleButton, SetShuffle};
use gpui::{
    div, App, Entity, FocusHandle, IntoElement, LayoutDirection, ParentElement, RenderOnce,
    SharedString, Styled, Window,
};

use crate::play_pause::GpuiPlayPause;

/// Plays or pauses: whether the press asks to play.
pub type SetPlaying = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Sets the repeat mode.
pub type SetRepeatMode = Rc<dyn Fn(BridgeRepeatMode, &mut Window, &mut App)>;

/// Shuffle, previous, play or pause, next and repeat. While core has not said the repeat mode,
/// repeat's place stays empty.
#[derive(IntoElement)]
pub struct GpuiTransport {
    pub is_playing: bool,
    /// Whether the loading track waits on storage.
    pub waits_on_storage: bool,
    /// Whether shuffle is on, with or without a playing context.
    pub shuffled: bool,
    /// The repeat mode; `None` until core says it.
    pub repeat_mode: Option<BridgeRepeatMode>,
    pub on_set_playing: SetPlaying,
    pub on_next: WindowAction,
    pub on_previous: WindowAction,
    pub on_set_shuffle: SetShuffle,
    /// Takes the mode the repeat button steps to.
    pub on_set_repeat_mode: SetRepeatMode,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiTransport {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let [shuffle, previous, play_pause, next, repeat] = window
            .use_keyed_state("transport-focus", cx, |_, cx| {
                std::array::from_fn::<FocusHandle, 5, _>(|_| cx.focus_handle())
            })
            .read(cx)
            .clone();
        let theme = self.theme;
        let strings = self.strings.read(cx);
        let skip = |id: &'static str,
                    icon: &'static str,
                    name: SharedString,
                    focus: &FocusHandle,
                    press: WindowAction| {
            GpuiIconButton {
                control: Control::new(id, name, focus),
                icon,
                icon_size: GpuiThemeIcon::LARGE,
                help: None,
                value: None,
                look: IconButtonLook::Hover { active: false, faint: false },
                theme,
            }
            .element(ButtonAction::Press, move |window, cx| press(window, cx), cx)
        };
        let (on_set_playing, on_set_shuffle) = (self.on_set_playing, self.on_set_shuffle);
        div()
            .flex()
            // Playback controls keep their order in each language.
            .layout_direction(LayoutDirection::LeftToRight)
            .items_center()
            .gap(ThemeSpace::SECTION)
            .child(
                GpuiShuffleButton {
                    focus: &shuffle,
                    on: self.shuffled,
                    icon_size: GpuiThemeIcon::LARGE,
                    theme,
                }
                .element(
                    strings,
                    move |on, window, cx| on_set_shuffle(on, window, cx),
                    cx,
                ),
            )
            .child(skip(
                "previous",
                "skip_previous.svg",
                text!(strings, Localizable, "Previous").into(),
                &previous,
                self.on_previous,
            ))
            .child(
                GpuiPlayPause {
                    focus: &play_pause,
                    is_playing: self.is_playing,
                    waits_on_storage: self.waits_on_storage,
                    theme,
                }
                .element(
                    strings,
                    move |playing, window, cx| on_set_playing(playing, window, cx),
                    cx,
                ),
            )
            .child(skip(
                "next",
                "skip_next.svg",
                text!(strings, Localizable, "Next").into(),
                &next,
                self.on_next,
            ))
            .child(match self.repeat_mode {
                Some(mode) => {
                    repeat_button(mode, &repeat, self.on_set_repeat_mode, theme, strings, cx)
                }
                None => div().flex_none().size(ThemeSize::HIT_TARGET).into_any_element(),
            })
    }
}

/// The repeat button, which names its mode in its tooltip and in the value a screen reader reads.
fn repeat_button(
    mode: BridgeRepeatMode,
    focus: &FocusHandle,
    set: SetRepeatMode,
    theme: GpuiTheme,
    strings: &Strings,
    cx: &App,
) -> gpui::AnyElement {
    // One whole string per mode, so each language orders its own words.
    let (help, value): (SharedString, SharedString) = match mode {
        BridgeRepeatMode::Off => (
            text!(strings, Localizable, "Repeat: off").into(),
            text!(strings, Localizable, "Off").into(),
        ),
        BridgeRepeatMode::Context => (
            text!(strings, Localizable, "Repeat: all").into(),
            text!(strings, Localizable, "All").into(),
        ),
        BridgeRepeatMode::Track => (
            text!(strings, Localizable, "Repeat: one").into(),
            text!(strings, Localizable, "One").into(),
        ),
    };
    GpuiIconButton {
        control: Control::new("repeat", text!(strings, Localizable, "Repeat"), focus),
        icon: if mode == BridgeRepeatMode::Track { "repeat_one.svg" } else { "repeat.svg" },
        icon_size: GpuiThemeIcon::LARGE,
        help: Some(help),
        value: Some(value),
        look: IconButtonLook::Hover { active: mode != BridgeRepeatMode::Off, faint: false },
        theme,
    }
    .element(
        ButtonAction::Press,
        move |window, cx| set(bridge_next_repeat_mode(mode.clone()), window, cx),
        cx,
    )
}
