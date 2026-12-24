//! The playing track at the left of the now playing bar, or why it cannot be read.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, LocalizedFailure, SidePauseWords, StatusTone},
    strings::Strings,
    text,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeRadius, ThemeSize,
        ThemeSpace,
    },
    BridgeCoverImageSource, BridgeListedTrack, BridgeNowPlayingDisplay, BridgePlaybackPauseReason,
    BridgePlaybackValueState, ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, ImageStore, NowPlaying, PlaybackStore};
use bae_gpui_bae_kit_views::{
    control::{Control, ControlView},
    shot_elements::shot_text,
    view_work_counter::ViewWorkCounter,
    AnchorBounds, GpuiNotice, NoticeButtons, NoticeDetails, NoticeHeading, NoticeLook, NoticeRow,
    Presentations, WindowAction,
};
use bae_gpui_components::{Artwork, ArtworkMask, ArtworkShadow};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, Context, Entity, FocusHandle, IntoElement,
    ParentElement, Render, Role, SharedString, Styled, Window,
};

/// Adds the playing track's menu to the button; the track is `None` once the library no longer
/// holds it, which has no menu.
pub type PlayingTrackMenu =
    Rc<dyn Fn(ControlView, Option<BridgeListedTrack>, FocusHandle, AnchorBounds) -> ControlView>;

/// The cover, title and second line, which are one button that opens the playing album; nothing
/// while no track plays. After a failed read of playback, a notice says so in their place, since
/// what plays is not known.
pub(crate) struct TrackButton<H: ImageCore> {
    store: Entity<PlaybackStore>,
    images: ImageStore<H>,
    menu: PlayingTrackMenu,
    on_open: WindowAction,
    focus: FocusHandle,
    anchor: AnchorBounds,
    /// The window's stack, which shows a failed read's causes.
    stack: Entity<Presentations>,
    details: FocusHandle,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
}

/// What the button shows of the playing track.
struct Shown {
    title: SharedString,
    second_line: Option<SharedString>,
    listed: Option<BridgeListedTrack>,
}

impl<H: ImageCore> TrackButton<H> {
    pub(crate) fn new(
        store: Entity<PlaybackStore>,
        images: ImageStore<H>,
        menu: PlayingTrackMenu,
        on_open: WindowAction,
        stack: Entity<Presentations>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut Context<Self>,
    ) -> Self {
        let playing = store.read(cx);
        let now_playing = playing.now_playing().clone();
        let failure = playing.values_read_failure().clone();
        cx.observe(&now_playing, |_, _, cx| cx.notify()).detach();
        cx.observe(&failure, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        Self {
            store,
            images,
            menu,
            on_open,
            focus: cx.focus_handle(),
            anchor: AnchorBounds::default(),
            stack,
            details: cx.focus_handle(),
            theme,
            strings,
        }
    }

    /// The notice of the failed read of playback, whose *Details* alert has its causes.
    fn read_failure(&self, theme: GpuiTheme, cx: &App) -> Option<AnyElement> {
        let error = self.store.read(cx).values_read_failure().read(cx).as_ref()?;
        let strings = self.strings.read(cx);
        let title = text!(strings, Core, "ui.gpui.playback.read_failed").into_owned();
        let title = SharedString::from(title);
        let mut notice = GpuiNotice::new(
            "now-playing-read-failed",
            NoticeHeading::Line(title.clone()),
            StatusTone::Danger,
            // The track's place is narrow, so Details sits under the words.
            NoticeLook::Filled(NoticeRow { buttons: NoticeButtons::Below, dismiss: None }),
        );
        notice.details = error.display_error(strings).and_then(|shown| {
            NoticeDetails::alert_titled(
                self.stack.downgrade(),
                self.strings.clone(),
                self.details.clone(),
                &shown,
                title,
            )
        });
        Some(notice.element(theme, strings, cx))
    }

    fn shown(&self, cx: &App) -> Option<Shown> {
        let store = self.store.read(cx);
        let state = store.now_playing().read(cx);
        let display = state.current_track()?.display;
        let strings = self.strings.read(cx);
        let listed = match display {
            BridgeNowPlayingDisplay::Library { track } => Some(track.clone()),
            BridgeNowPlayingDisplay::Removed => None,
        };
        let title = match &listed {
            Some(track) => track.display.title.clone(),
            None => text!(strings, Core, "core.playback.removed_track").into_owned(),
        };
        let artist = listed.as_ref().map(|track| track.display.artist_line.text(strings));
        // The artist while the side-end card is open, which says the side ended; after it
        // closes, the line says why playback is paused.
        let second_line = match state {
            BridgePlaybackValueState::Paused {
                reason: BridgePlaybackPauseReason::SideEnded { prompt },
                ..
            } if store.presented_side_pause_prompt(cx).is_none() => Some(prompt.title(strings)),
            _ => artist,
        };
        Some(Shown { title: title.into(), second_line: second_line.map(Into::into), listed })
    }

    fn words(shown: &Shown, theme: GpuiTheme, cx: &App) -> gpui::Div {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(ThemeSpace::LINE)
            .child(
                GpuiThemeTextStyle::ROW_TITLE
                    .styled_div(true)
                    .truncate()
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(shot_text(shown.title.clone(), cx)),
            )
            .children(shown.second_line.clone().map(|line| {
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .truncate()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shot_text(line, cx))
            }))
            // The board keeps the gap under a title with no line below it.
            .when(shown.second_line.is_none(), |words| words.pb(ThemeSpace::LINE))
    }
}

impl<H: ImageCore> Render for TrackButton<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        if let Some(notice) = self.read_failure(theme, cx) {
            return notice;
        }
        let Some(shown) = self.shown(cx) else { return div().into_any_element() };
        let name = match &shown.second_line {
            Some(line) => {
                let strings = self.strings.read(cx);
                text!(strings, Localizable, "Now playing, %@ by %@", shown.title, line).into_owned()
            }
            None => shown.title.to_string(),
        };
        let cover = shown
            .listed
            .as_ref()
            .and_then(|track| track.display.cover_image.clone())
            .map(|image| ImageContent::Picture(BridgeCoverImageSource::Library { image }));
        let artwork = Artwork {
            mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
            shadow: Some(ArtworkShadow::Bar),
            ..Artwork::square(ThemeSize::BAR_ARTWORK, theme)
        };
        let images = &self.images;
        // The button's name says the track, so a missing cover's tile has no name of its own.
        let art = match cover {
            None => artwork.face(None, None, cx),
            Some(cover) => self.strings.update(cx, |strings, cx| {
                artwork.load(
                    "now-playing-cover",
                    Some(cover),
                    ImageTurn::Visible,
                    images,
                    strings,
                    window,
                    cx,
                )
            }),
        };
        let control = Control::new("now-playing-track", name, &self.focus);
        let row = div()
            .w_full()
            .flex()
            .items_center()
            .gap(ThemeSpace::GROUP)
            .child(art)
            .child(Self::words(&shown, theme, cx));
        let button = control.element(row, Role::Button, theme);
        let button = (self.menu)(button, shown.listed, self.focus.clone(), self.anchor.clone());
        let open = self.on_open.clone();
        control.pressed_button(button, false, move |window, cx| open(window, cx), cx)
    }
}
