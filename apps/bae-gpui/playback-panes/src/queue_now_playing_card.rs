//! The card of the playing track at the head of the queue: its cover, title and people, Play or
//! Pause, and the strip along the track's line.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    line_clock::LineNow,
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSize, ThemeSpace},
    BridgePlaybackValueState,
};
use bae_gpui_bae_kit_services::{
    ImageCore, ImageStore, LibraryCalls, LibrarySessionHandle, NowPlaying, PlaybackStore,
};
use bae_gpui_bae_kit_views::{css_shadow, view_work_counter::ViewWorkCounter, WindowAction};
use bae_gpui_library_kit::ListedTrackActions;
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, prelude::FluentBuilder, px, AnyView, AppContext, Context, Entity, InteractiveElement,
    IntoElement, ParentElement, Pixels, Render, StyleRefinement, Styled, Window,
};

use crate::{
    queue_card_play_button::QueueCardPlayButton,
    queue_card_track::{artist_line, QueueCardTrack},
    GpuiProgressStrip,
};

/// The width of the card's outline.
const BORDER: Pixels = px(1.);

/// How tall the words of the playing track are with the strip under them; `None` while nothing
/// plays, which shows no card.
fn words_height(playing: &impl NowPlaying, strings: &Strings) -> Option<Pixels> {
    let track = playing.current_track()?;
    let line = |style: GpuiThemeTextStyle| {
        style.line_height.expect("each of the card's text roles sets its line height")
    };
    let artist = artist_line(track.display, strings);
    let artist =
        artist.map_or(Pixels::ZERO, |_| ThemeSpace::LINE + line(GpuiThemeTextStyle::DETAIL));
    Some(
        line(GpuiThemeTextStyle::EYEBROW)
            + ThemeSpace::LINE
            + line(GpuiThemeTextStyle::ROW_TITLE)
            + artist
            + ThemeSpace::LINE
            + ThemeSpace::COMPACT
            + GpuiProgressStrip::HEIGHT,
    )
}

/// The card draws nothing while nothing plays. It is a frame around three views, each of which
/// renders when what it shows changes: the track, the strip, and Play or Pause. A cached card
/// would render each of them when one changes.
pub struct GpuiQueueNowPlayingCard<
    H: LibrarySessionHandle,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
> {
    actions: ListedTrackActions<H, C, E>,
    track: Entity<QueueCardTrack<H, C, E, I>>,
    strip: Entity<GpuiProgressStrip>,
    play: Entity<QueueCardPlayButton<H, C, E>>,
    playing: Entity<BridgePlaybackValueState>,
    words_height: Option<Pixels>,
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore>
    GpuiQueueNowPlayingCard<H, C, E, I>
{
    pub fn new(
        store: &Entity<PlaybackStore>,
        actions: ListedTrackActions<H, C, E>,
        images: ImageStore<I>,
        now: LineNow,
        report_bug: Rc<dyn Fn(&str)>,
        go_to_now_playing: WindowAction,
        cx: &mut Context<Self>,
    ) -> Self {
        let (strings, theme) = (actions.strings().clone(), actions.theme().clone());
        let playing = store.read(cx).now_playing().clone();
        cx.observe(&strings, |card, strings, cx| {
            let words_height = words_height(card.playing.read(cx), strings.read(cx));
            card.follow(words_height, cx);
        })
        .detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&playing, |card, playing, cx| {
            let strings = card.actions.strings().read(cx);
            let words_height = words_height(playing.read(cx), strings);
            card.follow(words_height, cx);
        })
        .detach();
        let track =
            cx.new(|cx| QueueCardTrack::new(store, actions.clone(), images, go_to_now_playing, cx));
        let play = cx.new(|cx| QueueCardPlayButton::new(store, actions.clone(), cx));
        let strip = cx.new(|cx| GpuiProgressStrip::new(store, now, strings, theme, report_bug, cx));
        let words_height = words_height(playing.read(cx), actions.strings().read(cx));
        Self { actions, track, strip, play, playing, words_height }
    }

    fn follow(&mut self, words_height: Option<Pixels>, cx: &mut Context<Self>) {
        if self.words_height != words_height {
            self.words_height = words_height;
            cx.notify();
        }
    }
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore> Render
    for GpuiQueueNowPlayingCard<H, C, E, I>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let Some(words_height) = self.words_height else { return div() };
        let theme = self.actions.theme().read(cx).theme();
        let direction = TextDirection::translated(self.actions.strings().read(cx));
        let track_style = StyleRefinement::default().absolute().inset_0();
        let play_style =
            StyleRefinement::default().w(ThemeSize::HIT_TARGET).h(ThemeSize::HIT_TARGET);
        // Over the track, where the track leaves room for the strip and the button. It has no
        // id and no listener, so it takes no input from the button under it.
        let over = direction
            .row(div())
            .absolute()
            .inset_0()
            .items_start()
            .gap(ThemeSpace::GROUP)
            .p(ThemeSpace::GROUP)
            .child(div().flex_none().w(ThemeSize::BAR_ARTWORK))
            // The button is placed by itself at the card's end, so that screen readers read it
            // before the strip, after the words it is beside. A press on it is not a press on
            // the card under it.
            .child(
                div()
                    .absolute()
                    .top(ThemeSpace::GROUP)
                    .map(|button| match direction {
                        TextDirection::LeftToRight => button.right(ThemeSpace::GROUP),
                        TextDirection::RightToLeft => button.left(ThemeSpace::GROUP),
                    })
                    .occlude()
                    .child(AnyView::from(self.play.clone()).cached(play_style)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .pt(words_height - GpuiProgressStrip::HEIGHT)
                    .child(GpuiProgressStrip::cached(&self.strip)),
            )
            .child(div().flex_none().w(ThemeSize::HIT_TARGET));
        let columns = words_height.max(ThemeSize::BAR_ARTWORK).max(ThemeSize::HIT_TARGET);
        let shadow = css_shadow(theme.color(GpuiThemeColor::SHADOW), px(6.), px(12.), px(0.));
        // Drawn over the card's edge, so that the hairline takes no room from the card's
        // padding.
        let hairline = div()
            .absolute()
            .inset_0()
            .rounded(ThemeRadius::CARD)
            .border(BORDER)
            .border_color(theme.color(GpuiThemeColor::HAIRLINE));
        div().w_full().flex_none().px(ThemeSpace::GROUP).pb(ThemeSpace::COMPACT).child(
            div()
                .relative()
                .h(columns + ThemeSpace::GROUP * 2.)
                .rounded(ThemeRadius::CARD)
                .bg(theme.surfaces().elevated)
                .shadow(vec![shadow])
                .child(hairline)
                .child(AnyView::from(self.track.clone()).cached(track_style))
                .child(over),
        )
    }
}
