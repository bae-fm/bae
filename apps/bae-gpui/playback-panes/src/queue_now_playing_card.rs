//! The card of the playing track at the head of the queue: its cover, title and people, Play or
//! Pause, and the strip along the track's line.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::BridgeText,
    line_clock::LineNow,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeRadius, ThemeSize,
        ThemeSpace,
    },
    BridgeCoverImageSource, BridgeListedTrack, BridgeNowPlayingDisplay, ImageTurn,
};
use bae_gpui_bae_kit_services::{
    ImageCore, ImageStore, LibraryCalls, LibrarySessionHandle, NowPlaying, PlaybackStore,
};
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control},
    css_shadow,
    shot_elements::shot_text,
    view_work_counter::ViewWorkCounter,
    AnchorBounds, PlayPauseControl, PlayPauseLook,
};
use bae_gpui_components::{Artwork, ArtworkMask, ArtworkShadow};
use bae_gpui_library_kit::{ListedTrackActions, ListedTrackRow};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, AnyView, App, AppContext, Context, Div, Entity,
    FocusHandle, InteractiveElement, IntoElement, ParentElement, Pixels, Render, Role,
    SharedString, StatefulInteractiveElement, StyleRefinement, Styled, ViewElement, Window,
};

use crate::GpuiProgressStrip;

/// The width of the card's outline.
const BORDER: Pixels = px(1.);

/// The people of the track the card shows, when it names any.
fn artist_line(display: &BridgeNowPlayingDisplay, strings: &Strings) -> Option<String> {
    match display {
        BridgeNowPlayingDisplay::Library { track } => {
            Some(track.display.artist_line.text(strings)).filter(|line| !line.is_empty())
        }
        BridgeNowPlayingDisplay::Removed => None,
    }
}

/// Goes to where the playing track is.
pub type GoToNowPlaying = Rc<dyn Fn(&BridgeListedTrack, &mut Window, &mut App)>;

/// What the card shows of playback: the track and whether it plays.
#[derive(PartialEq)]
struct Shown {
    display: BridgeNowPlayingDisplay,
    is_playing: bool,
}

impl Shown {
    /// `None` while nothing plays, which shows no card.
    fn of(playing: &impl NowPlaying) -> Option<Self> {
        let track = playing.current_track()?;
        Some(Self { display: track.display.clone(), is_playing: playing.is_playing() })
    }
}

/// The card draws nothing while nothing plays. A press on it goes to the playing track, unless
/// the library no longer holds the track, and a right click opens the track's menu.
pub struct GpuiQueueNowPlayingCard<
    H: LibrarySessionHandle,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
> {
    actions: ListedTrackActions<H, C, E>,
    images: ImageStore<I>,
    strip: Entity<GpuiProgressStrip>,
    go_to_now_playing: GoToNowPlaying,
    shown: Option<Shown>,
    go_focus: FocusHandle,
    play_focus: FocusHandle,
    anchor: AnchorBounds,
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
        go_to_now_playing: GoToNowPlaying,
        cx: &mut Context<Self>,
    ) -> Self {
        let (strings, theme) = (actions.strings().clone(), actions.theme().clone());
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        let playing = store.read(cx).now_playing().clone();
        cx.observe(&playing, |card, playing, cx| {
            let shown = Shown::of(playing.read(cx));
            if card.shown != shown {
                card.shown = shown;
                cx.notify();
            }
        })
        .detach();
        let strip = cx.new(|cx| GpuiProgressStrip::new(store, now, strings, theme, report_bug, cx));
        Self {
            shown: Shown::of(playing.read(cx)),
            actions,
            images,
            strip,
            go_to_now_playing,
            go_focus: cx.focus_handle(),
            play_focus: cx.focus_handle(),
            anchor: AnchorBounds::default(),
        }
    }

    /// The card as a cached view as tall as what it shows, so that a draw of
    /// the window renders it only when it or a view in it changed.
    pub(crate) fn cached(card: &Entity<Self>, cx: &App) -> ViewElement<AnyView> {
        let style = StyleRefinement::default().w_full().flex_none().h(card.read(cx).height(cx));
        AnyView::from(card.clone()).cached(style)
    }

    /// How tall the card is: nothing while nothing plays, and else the taller of
    /// its columns with the card's padding, border and the space under it.
    fn height(&self, cx: &App) -> Pixels {
        let Some(shown) = &self.shown else { return Pixels::ZERO };
        let line = |style: GpuiThemeTextStyle| {
            style.line_height.expect("each of the card's text roles sets its line height")
        };
        let artist = artist_line(&shown.display, self.actions.strings().read(cx));
        let artist =
            artist.map_or(Pixels::ZERO, |_| ThemeSpace::LINE + line(GpuiThemeTextStyle::DETAIL));
        let words = line(GpuiThemeTextStyle::EYEBROW)
            + ThemeSpace::LINE
            + line(GpuiThemeTextStyle::ROW_TITLE)
            + artist
            + ThemeSpace::LINE
            + ThemeSpace::COMPACT
            + GpuiProgressStrip::HEIGHT;
        let columns = words.max(ThemeSize::BAR_ARTWORK).max(ThemeSize::HIT_TARGET);
        columns + ThemeSpace::GROUP * 2. + BORDER * 2. + ThemeSpace::COMPACT
    }

    /// The button under the card's content, as wide and tall as the card. It is off once the
    /// library no longer holds the track.
    fn go_button(&self, shown: &Shown, strings: &Strings, theme: GpuiTheme, cx: &App) -> Div {
        let listed = match &shown.display {
            BridgeNowPlayingDisplay::Library { track } => Some(track.clone()),
            BridgeNowPlayingDisplay::Removed => None,
        };
        let name: SharedString = text!(strings, Localizable, "Go to now playing").into();
        let control = Control::new("go-to-now-playing", name.clone(), &self.go_focus)
            .enabled(listed.is_some());
        let view = div().size_full().rounded(ThemeRadius::CARD);
        let view = control.element(view, Role::Button, theme);
        let view = self.actions.attach_menu(
            view.when(listed.is_some(), |view| view.tooltip(help_tip(name, theme))),
            ListedTrackRow::Playing(listed.clone()),
            control.focus.clone(),
            self.anchor.clone(),
        );
        let go = self.go_to_now_playing.clone();
        let button = control.pressed_button(
            view,
            false,
            move |window, cx| {
                let track = listed.as_ref().expect("only a button that is on is pressed");
                go(track, window, cx);
            },
            cx,
        );
        div().absolute().inset_0().child(button)
    }

    fn cover(
        &self,
        display: &BridgeNowPlayingDisplay,
        strings: &Strings,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let image = match display {
            BridgeNowPlayingDisplay::Library { track } => track.display.cover_image.clone(),
            BridgeNowPlayingDisplay::Removed => None,
        };
        let artwork = Artwork {
            mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
            shadow: Some(ArtworkShadow::Bar),
            ..Artwork::square(ThemeSize::BAR_ARTWORK, theme)
        };
        let source = image.map(|image| BridgeCoverImageSource::Library { image }.into());
        let turn = ImageTurn::Visible;
        artwork.load("now-playing-cover", source, turn, &self.images, strings, window, cx)
    }

    /// The label, the title, the people and the strip.
    fn words(
        &self,
        display: &BridgeNowPlayingDisplay,
        strings: &Strings,
        theme: GpuiTheme,
        cx: &App,
    ) -> Div {
        let artist = artist_line(display, strings);
        let line = |style: GpuiThemeTextStyle, color: gpui::Rgba, words: String| {
            style
                .styled_div(true)
                .w_full()
                .truncate()
                .when(TextDirection::translated(strings).is_rtl(), Styled::text_right)
                .text_color(color)
                .child(shot_text(SharedString::from(words), cx))
        };
        let label = text!(strings, Localizable, "Now playing").into_owned();
        let primary = theme.color(GpuiThemeColor::TEXT_PRIMARY);
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(ThemeSpace::LINE)
            .child(line(GpuiThemeTextStyle::EYEBROW, theme.accent(), label))
            .child(line(GpuiThemeTextStyle::ROW_TITLE, primary, display.text(strings)))
            .children(artist.map(|artist| {
                let secondary = theme.color(GpuiThemeColor::TEXT_SECONDARY);
                line(GpuiThemeTextStyle::DETAIL, secondary, artist)
            }))
            .child(div().pt(ThemeSpace::COMPACT).child(GpuiProgressStrip::cached(&self.strip)))
    }
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore> Render
    for GpuiQueueNowPlayingCard<H, C, E, I>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let Some(shown) = &self.shown else { return div() };
        let strings_entity = self.actions.strings().clone();
        let theme = self.actions.theme().read(cx).theme();
        let cover = strings_entity
            .update(cx, |strings, cx| self.cover(&shown.display, strings, theme, window, cx));
        let strings = strings_entity.read(cx);
        let direction = TextDirection::translated(strings);
        let actions = self.actions.clone();
        let play = PlayPauseControl {
            focus: &self.play_focus,
            is_playing: shown.is_playing,
            icon_size: GpuiThemeIcon::MEDIUM,
            side: ThemeSize::HIT_TARGET,
            look: PlayPauseLook::Card,
            theme,
        }
        .element(
            strings,
            move |playing, _, _| if playing { actions.resume() } else { actions.pause() },
            cx,
        );
        let content = direction
            .row(div())
            .relative()
            .items_start()
            .gap(ThemeSpace::GROUP)
            .p(ThemeSpace::GROUP)
            .child(cover)
            .child(self.words(&shown.display, strings, theme, cx))
            // A press on the control is not a press on the card under it.
            .child(div().flex_none().occlude().child(play));
        let shadow = css_shadow(theme.color(GpuiThemeColor::SHADOW), px(6.), px(12.), px(0.));
        div().w_full().px(ThemeSpace::GROUP).pb(ThemeSpace::COMPACT).child(
            div()
                .relative()
                .rounded(ThemeRadius::CARD)
                .bg(theme.surfaces().elevated)
                .border(BORDER)
                .border_color(theme.color(GpuiThemeColor::HAIRLINE))
                .shadow(vec![shadow])
                .child(self.go_button(shown, strings, theme, cx))
                .child(content),
        )
    }
}
