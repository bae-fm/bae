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
    div, prelude::FluentBuilder, px, AnyElement, App, Div, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Pixels, Role, SharedString, StatefulInteractiveElement, Styled,
    TextRun, Window,
};

/// What a track's Play and Pause button does.
pub struct TrackLeadActions {
    pub focus: FocusHandle,
    pub on_play: WindowAction,
    pub on_pause: WindowAction,
    pub on_resume: WindowAction,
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
    /// The width of the widest of `numbers` as a row writes them, which a
    /// release's rows give their number column.
    pub fn widest_number<'a>(
        numbers: impl IntoIterator<Item = &'a str>,
        window: &Window,
    ) -> Pixels {
        let style = GpuiThemeTextStyle::DETAIL;
        numbers.into_iter().fold(px(0.), |widest, number| {
            let run =
                TextRun { len: number.len(), font: style.tabular_font(), ..TextRun::default() };
            let text = SharedString::from(number.to_owned());
            let line = window.text_system().shape_line(text, style.size, &[run], None);
            widest.max(line.width().ceil())
        })
    }

    pub fn element(
        self,
        actions: TrackLeadActions,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let Self { number, current, hover, width } = self;
        let direction = TextDirection::translated(strings);
        let side = GpuiThemeIcon::MEDIUM.symbol_size();
        // Every piece stays in the row, lying over the others and ending where
        // the column ends, so the row keeps its size and a glyph wider than the
        // column reaches past its start. A piece that does not show is invisible,
        // which takes no clicks, and has no role, because GPUI gives a screen
        // reader an invisible element that has one.
        let piece = |shows: bool, content: AnyElement| -> Div {
            let piece = div()
                .absolute()
                .top_0()
                .bottom_0()
                .flex()
                .items_center()
                .when(!shows, Styled::invisible)
                .child(content);
            if direction.is_rtl() {
                piece.left_0()
            } else {
                piece.right_0()
            }
        };

        let shows_number = !hover && current.is_none();
        let style = GpuiThemeTextStyle::DETAIL;
        let line = style
            .styled_div(true)
            .font(style.tabular_font())
            .whitespace_nowrap()
            .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY));
        let number = if shows_number {
            words("track-number", number, line, cx).into_any_element()
        } else {
            line.child(number).into_any_element()
        };

        // A track that loads draws as playing, so a row draws the same before and
        // after its track starts.
        let (label, icon, perform) = match current {
            None => (text!(strings, Localizable, "Play"), "play_arrow.svg", actions.on_play),
            Some(BridgeCurrentTrackState::Paused) => {
                (text!(strings, Localizable, "Play"), "play_arrow.svg", actions.on_resume)
            }
            Some(BridgeCurrentTrackState::Playing | BridgeCurrentTrackState::Loading) => {
                (text!(strings, Localizable, "Pause"), "pause.svg", actions.on_pause)
            }
        };
        let glyph = symbol(icon, side, theme.color(GpuiThemeColor::TEXT_PRIMARY));
        let play = if hover {
            let control = Control::new("track-play", label, &actions.focus);
            let view = control
                .element(div().size(side).flex_none(), Role::Button, theme)
                .active(|style| style.opacity(0.5))
                .child(glyph);
            control.pressed_button(view, false, move |window, cx| perform(window, cx), cx)
        } else {
            glyph.into_any_element()
        };

        let shows_speaker = !hover && current.is_some();
        let glyph = symbol("volume_up.svg", GpuiThemeIcon::SMALL.symbol_size(), theme.accent());
        let speaker = if shows_speaker {
            let label = if current == Some(BridgeCurrentTrackState::Paused) {
                text!(strings, Localizable, "Paused")
            } else {
                text!(strings, Localizable, "Now playing")
            };
            labelled_image("track-speaker", label.into(), glyph, cx)
        } else {
            glyph.into_any_element()
        };

        div()
            .relative()
            .flex_none()
            .w(width)
            .h(side)
            .child(piece(shows_number, number))
            .child(piece(hover, play))
            .child(piece(shows_speaker, speaker))
            .into_any_element()
    }
}

/// A div that paints `text` and that a screen reader reads as `text`.
pub(crate) fn words(
    id: &'static str,
    text: SharedString,
    view: Div,
    cx: &App,
) -> gpui::Stateful<Div> {
    view.id(id).role(Role::Label).aria_value(text.clone()).child(shot_text(text, cx))
}
