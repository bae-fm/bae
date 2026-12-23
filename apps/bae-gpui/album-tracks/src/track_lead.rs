use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle},
    BridgeCurrentTrackState,
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control},
    shot_elements::{labelled_image, shot_text},
    WindowAction,
};
use gpui::{
    div, AnyElement, App, Div, FocusHandle, InteractiveElement, IntoElement, ParentElement, Pixels,
    Role, SharedString, StatefulInteractiveElement, Styled,
};

/// What a track's Play and Pause button does.
pub struct TrackLeadActions {
    pub focus: FocusHandle,
    pub on_play: WindowAction,
    pub on_toggle_play_pause: WindowAction,
}

/// A track row's lead, before the title: the track's number at rest, Play under
/// the pointer (Pause on the current track while it plays), and the speaker, in
/// the accent colour, on the current track, which a screen reader reads as
/// Paused while the track is paused.
pub struct GpuiTrackLead {
    pub number: SharedString,
    /// What playback does with the track, on the current track's row; `None` on
    /// every other row.
    pub current: Option<BridgeCurrentTrackState>,
    /// Whether the pointer is over the row.
    pub hover: bool,
    /// The number column's width, which the track list sets to the widest number.
    pub width: Pixels,
}

impl GpuiTrackLead {
    pub fn element(
        self,
        actions: TrackLeadActions,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let Self { number, current, hover, width } = self;
        let direction = TextDirection::translated(strings);
        // A track that loads draws as playing, so a row draws the same before and
        // after its track starts.
        let playing = matches!(
            current,
            Some(BridgeCurrentTrackState::Playing | BridgeCurrentTrackState::Loading)
        );
        let side = GpuiThemeIcon::MEDIUM.symbol_size();
        // Every piece lies over the others and ends where the column ends, so the
        // row keeps its size whichever shows, and a glyph wider than the column
        // reaches past its start. A piece that does not show has no element, so
        // neither the pointer nor a screen reader finds it.
        let piece = |content: AnyElement| -> Div {
            let piece = div().absolute().top_0().bottom_0().flex().items_center().child(content);
            if direction.is_rtl() {
                piece.left_0()
            } else {
                piece.right_0()
            }
        };

        let shown = if hover {
            let (label, icon, perform) = match current {
                Some(_) => {
                    let (label, icon) = if playing {
                        (text!(strings, Localizable, "Pause"), "pause.svg")
                    } else {
                        (text!(strings, Localizable, "Play"), "play_arrow.svg")
                    };
                    (label, icon, actions.on_toggle_play_pause)
                }
                None => (text!(strings, Localizable, "Play"), "play_arrow.svg", actions.on_play),
            };
            let control = Control::new("track-play", label, &actions.focus);
            let glyph = symbol(icon, side, theme.color(GpuiThemeColor::TEXT_PRIMARY));
            let view = control
                .element(div().size(side).flex_none(), Role::Button, theme)
                .active(|style| style.opacity(0.5))
                .child(glyph);
            control.pressed_button(view, false, move |window, cx| perform(window, cx), cx)
        } else if current.is_some() {
            let label = if current == Some(BridgeCurrentTrackState::Paused) {
                text!(strings, Localizable, "Paused")
            } else {
                text!(strings, Localizable, "Now playing")
            };
            let glyph = symbol("volume_up.svg", GpuiThemeIcon::SMALL.symbol_size(), theme.accent());
            labelled_image("track-speaker", label.into(), glyph, cx)
        } else {
            let style = GpuiThemeTextStyle::DETAIL;
            style
                .styled_div(true)
                .font(style.tabular_font())
                .id("track-number")
                .role(Role::Label)
                .aria_value(number.clone())
                .whitespace_nowrap()
                .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
                .child(shot_text(number, cx))
                .into_any_element()
        };

        div().relative().flex_none().w(width).h(side).child(piece(shown)).into_any_element()
    }
}
