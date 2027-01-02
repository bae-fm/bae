//! Mute and the volume slider at the end of the now playing bar.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSize,
        ThemeSpace,
    },
    BridgeError, HeldWhileWriting,
};
use bae_gpui_bae_kit_services::{
    answer_command, CastStore, Playback, PlaybackLevel, PlaybackStore,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shown_text, view_work_counter::ViewWorkCounter, ButtonAction,
};
use bae_gpui_components::{
    GpuiIconButton, GpuiSlimTrack, IconButtonLook, SlimTrackEvent, TrackLevel,
};
use gpui::{
    div, px, AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement,
    LayoutDirection, ParentElement, Pixels, Render, SharedString, Styled, Subscription, Window,
};

const TRACK_WIDTH: Pixels = px(96.);

type VolumeFailed = Rc<dyn Fn(BridgeError, &mut App)>;
type SetMuted = Rc<dyn Fn(bool, &mut App)>;

/// The volume: mute and a slider, or, while playback is on a receiver that takes no volume from
/// bae, the line that says where the volume is set. Until core says the volume, the controls keep
/// their place and show nothing.
pub struct GpuiVolumeSlider<P: Playback> {
    store: Entity<PlaybackStore>,
    cast: CastStore,
    playback: Arc<P>,
    unanswered: UnansweredCount,
    on_error: VolumeFailed,
    /// Mute or unmute: the value the mute button sets.
    on_set_muted: SetMuted,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    /// The store's volume and mute, once core has said them.
    level: Option<(Entity<PlaybackLevel>, Subscription)>,
    /// The dropped level, shown until the write of it returns.
    held: Option<HeldWhileWriting<f32>>,
    track: Entity<GpuiSlimTrack>,
    mute_focus: FocusHandle,
}

impl<P: Playback> GpuiVolumeSlider<P> {
    pub fn new(
        store: &Entity<PlaybackStore>,
        cast: CastStore,
        playback: Arc<P>,
        unanswered: UnansweredCount,
        on_error: impl Fn(BridgeError, &mut App) + 'static,
        on_set_muted: impl Fn(bool, &mut App) + 'static,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut Context<Self>,
    ) -> Self {
        let label = volume_label(strings.read(cx));
        let track =
            cx.new(|cx| GpuiSlimTrack::new("volume-slider-track", label, theme.clone(), cx));
        cx.subscribe(&track, |view, _, event, cx| match *event {
            SlimTrackEvent::Dragged(share) => view.playback.set_volume_live(share as f32),
            SlimTrackEvent::Released(share) => view.commit(share as f32, cx),
            SlimTrackEvent::Cancelled => view.playback.cancel_volume_drag(),
        })
        .detach();
        // A slider that closes under a drag gets no release.
        cx.on_release(|view, cx| {
            if view.track.read(cx).is_dragged() {
                view.playback.cancel_volume_drag();
            }
        })
        .detach();
        cx.observe(store, |view, _, cx| view.follow_level(cx)).detach();
        cx.observe(cast.status(), |view, _, cx| view.follow_receiver(cx)).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&strings, |view, strings, cx| {
            let label = volume_label(strings.read(cx));
            view.track.update(cx, |track, cx| track.set_label(label, cx));
            cx.notify();
        })
        .detach();
        let mut view = Self {
            store: store.clone(),
            cast,
            playback,
            unanswered,
            on_error: Rc::new(on_error),
            on_set_muted: Rc::new(on_set_muted),
            strings,
            theme,
            level: None,
            held: None,
            track,
            mute_focus: cx.focus_handle(),
        };
        view.follow_level(cx);
        view.follow_receiver(cx);
        view
    }

    /// On a receiver that takes no volume, a line takes the slider's place, so a drag of the
    /// slider ends there.
    fn follow_receiver(&mut self, cx: &mut Context<Self>) {
        let drawn = self.cast.receiver_without_volume(cx).is_none();
        self.track.update(cx, |track, cx| track.set_enabled(drawn, cx));
        cx.notify();
    }

    /// Observe the level once the store has its controls.
    fn follow_level(&mut self, cx: &mut Context<Self>) {
        if self.level.is_some() {
            return;
        }
        let Some(controls) = self.store.read(cx).controls() else { return };
        let subscription = cx.observe(&controls.level, |view, _, cx| view.show_level(cx));
        self.level = Some((controls.level, subscription));
        self.show_level(cx);
    }

    fn show_level(&mut self, cx: &mut Context<Self>) {
        let Some((level, _)) = &self.level else { return };
        let volume = self.shown_volume(level.read(cx));
        self.track.update(cx, |track, cx| track.set_level(TrackLevel::Stands(volume.into()), cx));
        cx.notify();
    }

    /// The dropped level until its write returns, else core's.
    fn shown_volume(&self, level: &PlaybackLevel) -> f32 {
        self.held.as_ref().map_or_else(|| level.volume(), |held| *held.value())
    }

    /// Store the level a drag or a step ends on.
    fn commit(&mut self, volume: f32, cx: &mut Context<Self>) {
        HeldWhileWriting::start(&mut self.held, volume);
        self.show_level(cx);
        let write = self.playback.clone().set_volume(volume);
        answer_command(&self.unanswered, write, cx, |view, answer, cx| {
            HeldWhileWriting::end(&mut view.held);
            if let Err(error) = answer {
                (view.on_error)(error, cx);
            }
            view.show_level(cx);
        })
        .detach();
    }

    fn mute_button(&self, theme: GpuiTheme, cx: &App) -> Option<AnyElement> {
        let (level, _) = self.level.as_ref()?;
        let level = level.read(cx);
        let volume = self.shown_volume(level);
        let muted = level.is_muted();
        let strings = self.strings.read(cx);
        let label = if muted {
            text!(strings, Localizable, "Unmute")
        } else {
            text!(strings, Localizable, "Mute")
        };
        let icon = if muted || volume == 0. {
            "volume_off.svg"
        } else if volume <= 0.55 {
            "volume_down.svg"
        } else {
            "volume_up.svg"
        };
        let on_set_muted = self.on_set_muted.clone();
        let button = GpuiIconButton {
            control: Control::new("volume-mute", label.into_owned(), &self.mute_focus),
            icon,
            icon_size: GpuiThemeIcon::LARGE,
            help: None,
            value: None,
            look: IconButtonLook::Hover { active: false, faint: false },
            theme,
        };
        Some(button.element(ButtonAction::Press, move |_, cx| on_set_muted(!muted, cx), cx))
    }
}

/// The width of the mute button and the slider beside it.
pub(crate) fn volume_controls_width() -> Pixels {
    ThemeSize::HIT_TARGET + ThemeSpace::GROUP + TRACK_WIDTH
}

fn volume_label(strings: &Strings) -> SharedString {
    text!(strings, Localizable, "Volume").into_owned().into()
}

impl<P: Playback> Render for GpuiVolumeSlider<P> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        // A playback control, which keeps its order in each language.
        let row = div()
            .flex()
            .layout_direction(LayoutDirection::LeftToRight)
            .flex_none()
            .items_center()
            .gap(ThemeSpace::GROUP);
        if let Some(name) = self.cast.receiver_without_volume(cx) {
            let strings = self.strings.read(cx);
            let line = text!(strings, Localizable, "Volume is set on %@", name).into_owned();
            return row.child(
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .whitespace_nowrap()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(line, cx)),
            );
        }
        match self.mute_button(theme, cx) {
            Some(mute) => row
                .child(mute)
                .child(div().w(TRACK_WIDTH).child(GpuiSlimTrack::cached(&self.track))),
            None => {
                row.child(div().size(ThemeSize::HIT_TARGET)).child(div().w(TRACK_WIDTH).h(px(1.)))
            }
        }
    }
}
