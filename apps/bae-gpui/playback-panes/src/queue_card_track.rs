//! What the queue's card shows of the playing track: its cover, title and
//! people, over the button that goes to it.

use bae_gpui_bae_kit::{
    bridge_words::BridgeText,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSize, ThemeSpace},
    BridgeCoverImageSource, BridgeNowPlayingDisplay, ImageTurn, LibraryTrack,
};
use bae_gpui_bae_kit_services::{
    ImageCore, ImageStore, LibraryCalls, LibrarySessionHandle, NowPlaying, PlaybackStore,
};
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control},
    shot_elements::shot_text,
    view_work_counter::ViewWorkCounter,
    AnchorBounds,
};
use bae_gpui_components::{Artwork, ArtworkMask, ArtworkShadow};
use bae_gpui_library_kit::{ListedTrackActions, ListedTrackRow};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, Context, Div, Entity, FocusHandle, IntoElement,
    ParentElement, Render, Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::GoToNowPlaying;

/// The people of the track the card shows, when it names any.
pub(crate) fn artist_line(display: &BridgeNowPlayingDisplay, strings: &Strings) -> Option<String> {
    let line = display.library_track()?.display.artist_line.text(strings);
    Some(line).filter(|line| !line.is_empty())
}

/// The playing track on the card. A press on it goes to the track, unless the
/// library no longer holds it, and a right click opens the track's menu.
pub(crate) struct QueueCardTrack<
    H: LibrarySessionHandle,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
> {
    actions: ListedTrackActions<H, C, E>,
    images: ImageStore<I>,
    go_to_now_playing: GoToNowPlaying,
    /// The playing track; `None` while nothing plays.
    display: Option<BridgeNowPlayingDisplay>,
    focus: FocusHandle,
    anchor: AnchorBounds,
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore>
    QueueCardTrack<H, C, E, I>
{
    pub(crate) fn new(
        store: &Entity<PlaybackStore>,
        actions: ListedTrackActions<H, C, E>,
        images: ImageStore<I>,
        go_to_now_playing: GoToNowPlaying,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(actions.strings(), |_, _, cx| cx.notify()).detach();
        cx.observe(actions.theme(), |_, _, cx| cx.notify()).detach();
        let playing = store.read(cx).now_playing().clone();
        cx.observe(&playing, |card, playing, cx| {
            let display = display_of(playing.read(cx));
            if card.display != display {
                card.display = display;
                cx.notify();
            }
        })
        .detach();
        Self {
            display: display_of(playing.read(cx)),
            actions,
            images,
            go_to_now_playing,
            focus: cx.focus_handle(),
            anchor: AnchorBounds::default(),
        }
    }

    /// The button under the card's content, as wide and tall as the card. It is off once the
    /// library no longer holds the track.
    fn go_button(
        &self,
        display: &BridgeNowPlayingDisplay,
        strings: &Strings,
        theme: GpuiTheme,
        cx: &App,
    ) -> Div {
        let listed = display.library_track().cloned();
        let name: SharedString = text!(strings, Localizable, "Go to now playing").into();
        let control =
            Control::new("go-to-now-playing", name.clone(), &self.focus).enabled(listed.is_some());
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
        let image = display.library_track().and_then(|track| track.display.cover_image.clone());
        let artwork = Artwork {
            mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
            shadow: Some(ArtworkShadow::Bar),
            ..Artwork::square(ThemeSize::BAR_ARTWORK, theme)
        };
        let source = image.map(|image| BridgeCoverImageSource::Library { image }.into());
        let turn = ImageTurn::Visible;
        artwork.load("now-playing-cover", source, turn, &self.images, strings, window, cx)
    }

    /// The label, the title and the people.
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
    }
}

/// The track that plays.
fn display_of(playing: &impl NowPlaying) -> Option<BridgeNowPlayingDisplay> {
    playing.current_track().map(|track| track.display.clone())
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore> Render
    for QueueCardTrack<H, C, E, I>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let Some(display) = &self.display else { return div() };
        let strings_entity = self.actions.strings().clone();
        let theme = self.actions.theme().read(cx).theme();
        let cover = strings_entity
            .update(cx, |strings, cx| self.cover(display, strings, theme, window, cx));
        let strings = strings_entity.read(cx);
        let content = TextDirection::translated(strings)
            .row(div())
            .relative()
            .items_start()
            .gap(ThemeSpace::GROUP)
            .p(ThemeSpace::GROUP)
            .child(cover)
            .child(self.words(display, strings, theme, cx))
            // The card's Play or Pause is here, over this view.
            .child(div().flex_none().w(ThemeSize::HIT_TARGET));
        div()
            .relative()
            .size_full()
            .child(self.go_button(display, strings, theme, cx))
            .child(content)
    }
}
