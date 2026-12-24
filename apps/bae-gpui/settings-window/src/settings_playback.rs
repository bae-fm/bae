//! The Playback pane: pausing between sides and restoring on launch, then loudness, then playing on
//! other devices with the receivers bae finds.

use std::{cell::Cell, future::Future, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::{
        side_pause_countdown_enabled, BridgeText, DisplayError, LocalizedFailure,
        SIDE_PAUSE_CHOICES,
    },
    restore_preference::GpuiRestorePreference,
    text,
    text_direction::TextDirection,
    theme::GpuiTheme,
    BridgeBrowsingFor, BridgeCastReceiver, BridgeCastTranscodeFormat, BridgeError, BridgeLoudness,
    BridgeSidePauseCountdown, HeldWhileWriting,
};
use bae_gpui_bae_kit_services::{
    cast_toggle_action, Cast, CastStart, CastStore, CastToggleAction, Library, LibraryCalls,
    LibrarySessionHandle, Playback,
};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, view_work_counter::ViewWorkCounter, AlertAnswer,
    AlertButtonRole, AlertRequest, GpuiRow, GpuiSection, GpuiSpinner, NoticeLook, PopUpChoose,
};
use bae_gpui_components::{BoxRow, GpuiBox, GpuiNote, GpuiRadio};
use bae_gpui_now_playing::{CastRowPlace, GpuiCastRows};
use gpui::{
    App, Context, Entity, FocusHandle, IntoElement, Render, SharedString, Subscription, Window,
};

use crate::{
    failed_read_notice::FailureNotice, pane_column::pane_column, row_pop_up::row_pop_up,
    setting_toggle_row::SettingToggleRow, setting_write::SettingWrite,
    settings_pane_parts::SettingsPaneParts,
};

/// The stores the pane reads beside the settings.
pub(crate) struct PlaybackPaneStores {
    restore: Entity<GpuiRestorePreference>,
    receivers: CastStore,
    cast_start: Entity<CastStart>,
}

impl PlaybackPaneStores {
    pub(crate) fn new(
        restore: Entity<GpuiRestorePreference>,
        receivers: CastStore,
        cast_start: Entity<CastStart>,
    ) -> Self {
        Self { restore, receivers, cast_start }
    }
}

impl Clone for PlaybackPaneStores {
    fn clone(&self) -> Self {
        Self {
            restore: self.restore.clone(),
            receivers: self.receivers.clone(),
            cast_start: self.cast_start.clone(),
        }
    }
}

/// The focus of each control the pane keeps one of.
struct Focuses {
    pause: FocusHandle,
    countdown: FocusHandle,
    restore: FocusHandle,
    off: FocusHandle,
    track: FocusHandle,
    album: FocusHandle,
    cast: FocusHandle,
    format: FocusHandle,
}

pub(crate) struct GpuiSettingsPlayback<H: LibrarySessionHandle> {
    parts: SettingsPaneParts,
    stores: PlaybackPaneStores,
    library: Rc<Library<H>>,
    focuses: Focuses,
    /// The latest choice of each setting, while a write of that setting has not returned.
    chosen_pause: Option<HeldWhileWriting<bool>>,
    chosen_countdown: Option<HeldWhileWriting<BridgeSidePauseCountdown>>,
    chosen_loudness: Option<HeldWhileWriting<BridgeLoudness>>,
    chosen_cast: Option<HeldWhileWriting<bool>>,
    chosen_format: Option<HeldWhileWriting<BridgeCastTranscodeFormat>>,
    /// How many loudness writes this pane has sent, which says whether a later one replaced a
    /// write, also after the pane has closed.
    loudness_writes: Rc<Cell<u64>>,
    _subscriptions: [Subscription; 9],
}

impl<H: LibrarySessionHandle + LibraryCalls> GpuiSettingsPlayback<H> {
    /// The pane, which has bae look for receivers until it is dropped.
    pub(crate) fn new(
        parts: SettingsPaneParts,
        stores: PlaybackPaneStores,
        library: Rc<Library<H>>,
        cx: &mut Context<Self>,
    ) -> Self {
        let receivers = &stores.receivers;
        let subscriptions = [
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            cx.observe(&parts.config, |_, _, cx| cx.notify()),
            cx.observe(&stores.restore, |_, _, cx| cx.notify()),
            cx.observe(receivers.receivers(), |_, _, cx| cx.notify()),
            cx.observe(receivers.lists_nothing(), |_, _, cx| cx.notify()),
            cx.observe(receivers.receivers_read_failure(), |_, _, cx| cx.notify()),
            cx.observe(receivers.lists_nothing_read_failure(), |_, _, cx| cx.notify()),
            cx.observe(&stores.cast_start, |_, _, cx| cx.notify()),
        ];
        // Core looks for receivers only while playing on other devices is on, and follows the
        // setting from there.
        library.cast().start_discovery(BridgeBrowsingFor::SettingsPage);
        cx.on_release(|pane, _| {
            pane.library.cast().stop_discovery(BridgeBrowsingFor::SettingsPage);
        })
        .detach();
        Self {
            parts,
            stores,
            library,
            focuses: Focuses {
                pause: cx.focus_handle(),
                countdown: cx.focus_handle(),
                restore: cx.focus_handle(),
                off: cx.focus_handle(),
                track: cx.focus_handle(),
                album: cx.focus_handle(),
                cast: cx.focus_handle(),
                format: cx.focus_handle(),
            },
            chosen_pause: None,
            chosen_countdown: None,
            chosen_loudness: None,
            chosen_cast: None,
            chosen_format: None,
            loudness_writes: Rc::default(),
            _subscriptions: subscriptions,
        }
    }

    /// Sends one of the settings' writes, whose failure the window shows.
    fn write<V: Copy + PartialEq + 'static>(
        &mut self,
        setting: SettingWrite<Self, V>,
        chosen: V,
        operation: &'static str,
        write: impl Future<Output = Result<(), BridgeError>> + 'static,
        cx: &mut Context<Self>,
    ) {
        let report = self.parts.report.clone();
        let sent = self.parts.command();
        setting.send(self, chosen, sent, write, move |error, cx| report(operation, error, cx), cx);
    }

    fn pause_between_sides(&self, cx: &App) -> bool {
        self.chosen_pause
            .as_ref()
            .map_or_else(|| self.parts.config.read(cx).pause_between_sides, |held| *held.value())
    }

    fn choose_pause(&mut self, pause: bool, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |pane: &mut Self| &mut pane.chosen_pause,
            stored: |pane: &Self, cx| pane.parts.config.read(cx).pause_between_sides,
        };
        let write = self.library.playback().set_pause_between_sides(pause);
        self.write(setting, pause, "Save pausing between sides", write, cx);
    }

    fn choose_countdown(&mut self, countdown: BridgeSidePauseCountdown, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |pane: &mut Self| &mut pane.chosen_countdown,
            stored: |pane: &Self, cx| pane.parts.config.read(cx).side_pause_countdown,
        };
        let write = self.library.playback().set_side_pause_countdown(countdown);
        self.write(setting, countdown, "Save the resume delay", write, cx);
    }

    /// Writes the loudness choice. A later choice replaces this one, whose failure then shows
    /// nothing.
    fn choose_loudness(&mut self, loudness: BridgeLoudness, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |pane: &mut Self| &mut pane.chosen_loudness,
            stored: |pane: &Self, cx| pane.parts.config.read(cx).loudness,
        };
        let write = self.library.playback().set_loudness(loudness);
        let writes = self.loudness_writes.clone();
        let this = writes.get() + 1;
        writes.set(this);
        let report = self.parts.report.clone();
        let sent = self.parts.command();
        setting.send(
            self,
            loudness,
            sent,
            write,
            move |error, cx| {
                if writes.get() == this {
                    report("Save the loudness choice", error, cx);
                }
            },
            cx,
        );
    }

    /// Turns playing on other devices to `enabled`, or asks first when that stops a receiver.
    fn choose_cast(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        let playing = self.stores.receivers.casting_device_name(cx);
        let receiver = match cast_toggle_action(enabled, playing) {
            CastToggleAction::Apply(enabled) => return self.write_cast(enabled, cx),
            CastToggleAction::ConfirmDisconnect(receiver) => receiver,
        };
        let strings = self.parts.strings.read(cx);
        let title = text!(strings, Localizable, "Stop playing on %@?", receiver).into_owned();
        let turn_off = text!(strings, Localizable, "Turn off").into_owned();
        let cancel = text!(strings, Localizable, "Cancel").into_owned();
        let pane = cx.weak_entity();
        let question = AlertRequest {
            title: title.into(),
            message: None,
            details: None,
            suppression: None,
            answers: vec![
                AlertAnswer {
                    label: turn_off.into(),
                    role: AlertButtonRole::Action,
                    choose: Rc::new(move |_, cx| {
                        // The question covers the window, so its pane is open.
                        drop(pane.update(cx, |pane, cx| pane.write_cast(false, cx)));
                    }),
                },
                AlertAnswer {
                    label: cancel.into(),
                    role: AlertButtonRole::Cancel,
                    choose: Rc::new(|_, _| ()),
                },
            ],
            states_failure: false,
            scrim: true,
        };
        self.parts.presentations.update(cx, |stack, cx| stack.open_alert(question, window, cx));
    }

    fn write_cast(&mut self, enabled: bool, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |pane: &mut Self| &mut pane.chosen_cast,
            stored: |pane: &Self, cx| pane.parts.config.read(cx).cast_enabled,
        };
        let write = self.library.cast().set_enabled(enabled);
        self.write(setting, enabled, "Save playing on other devices", write, cx);
    }

    fn choose_format(&mut self, format: BridgeCastTranscodeFormat, cx: &mut Context<Self>) {
        let setting = SettingWrite {
            held: |pane: &mut Self| &mut pane.chosen_format,
            stored: |pane: &Self, cx| pane.parts.config.read(cx).cast_transcode_format,
        };
        let write = self.library.cast().set_transcode_format(format);
        self.write(setting, format, "Save the receivers' format", write, cx);
    }

    /// Keeps the restore choice on this computer, for the next library bae opens.
    fn choose_restore(&mut self, restore: bool, window: &mut Window, cx: &mut Context<Self>) {
        let saved = self.stores.restore.update(cx, |preference, cx| {
            preference.set(restore).map_err(|error| (preference.path().to_owned(), error))?;
            cx.notify();
            Ok(())
        });
        let Err((path, error)) = saved else { return };
        self.parts.preference_not_saved(&path, &error, window, cx);
    }

    /// A switch in a row, which hands `choose` the value the person turns it to.
    fn toggle(
        &self,
        id: &'static str,
        label: SharedString,
        focus: &FocusHandle,
        on: bool,
        choose: fn(&mut Self, bool, &mut Window, &mut Context<Self>),
        theme: GpuiTheme,
        cx: &Context<Self>,
    ) -> BoxRow {
        let direction = TextDirection::translated(self.parts.strings.read(cx));
        let pane = cx.weak_entity();
        let row = SettingToggleRow {
            control: Control::new(id, label, focus),
            note: None,
            info: None,
            on,
        }
        .row(
            move |on, window, cx| {
                // A released pane has closed.
                drop(pane.update(cx, |pane, cx| choose(pane, on, window, cx)));
            },
            direction,
            theme,
            cx,
        );
        BoxRow::Row(Box::new(row))
    }

    /// A row with a pop-up of one setting's `choices`, which hands `choose` the picked one.
    #[expect(clippy::too_many_arguments, reason = "each names one part of the row")]
    fn choice_row<V: Copy + PartialEq + 'static>(
        &self,
        id: &'static str,
        label: SharedString,
        focus: &FocusHandle,
        choices: Vec<(V, SharedString)>,
        selected: V,
        enabled: bool,
        choose: fn(&mut Self, V, &mut Context<Self>),
        theme: GpuiTheme,
        cx: &Context<Self>,
    ) -> GpuiRow {
        let choose: PopUpChoose<V> =
            Rc::new(cx.listener(move |pane, &value, _, cx| choose(pane, value, cx)));
        let mut control = Control::new(id, label.clone(), focus);
        control.enabled = enabled;
        let mut row = GpuiRow::new(label);
        row.enabled = enabled;
        row.controls.push(row_pop_up(
            control,
            choices,
            selected,
            choose,
            self.parts.presentations.clone(),
            theme,
        ));
        row
    }

    /// A box of rows over `note`, under `title`.
    fn section(
        &self,
        title: Option<SharedString>,
        rows: Vec<BoxRow>,
        note: Option<SharedString>,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiSection {
        let strings = self.parts.strings.read(cx);
        let content =
            GpuiBox { rows, empty: None }.element(theme, strings, window, cx).into_any_element();
        let footer = note.map(|note| GpuiNote(note).element(theme, cx).into_any_element());
        GpuiSection { eyebrow: None, title, content, footer }
    }

    /// Pausing between sides, how the pause ends, and restoring on launch.
    fn session_section(&self, window: &mut Window, cx: &mut Context<Self>) -> GpuiSection {
        let theme = self.parts.theme.read(cx).theme();
        let pause = self.pause_between_sides(cx);
        let countdown = self
            .chosen_countdown
            .as_ref()
            .map_or_else(|| self.parts.config.read(cx).side_pause_countdown, |held| *held.value());
        let countdown_enabled = side_pause_countdown_enabled(self.parts.config.read(cx));
        let restore = self.stores.restore.read(cx).on();

        let strings = self.parts.strings.read(cx);
        let pause_label: SharedString =
            text!(strings, Localizable, "Pause between sides and discs").into_owned().into();
        let countdown_label: SharedString =
            text!(strings, Localizable, "Resume automatically").into_owned().into();
        let restore_label: SharedString =
            text!(strings, Localizable, "Restore on launch").into_owned().into();
        let note: SharedString =
            text!(strings, Core, "ui.gpui.settings.playback.restores").into_owned().into();
        let countdowns = SIDE_PAUSE_CHOICES
            .iter()
            .map(|(choice, _)| (*choice, choice.text(strings).into()))
            .collect::<Vec<_>>();

        let pause_row = self.toggle(
            "settings-pause-between-sides",
            pause_label,
            &self.focuses.pause,
            pause,
            |pane, pause, _, cx| pane.choose_pause(pause, cx),
            theme,
            cx,
        );
        let mut countdown_row = self.choice_row(
            "settings-resume-automatically",
            countdown_label,
            &self.focuses.countdown,
            countdowns,
            countdown,
            countdown_enabled,
            Self::choose_countdown,
            theme,
            cx,
        );
        countdown_row.nested = true;
        let restore_row = self.toggle(
            "settings-restore-on-launch",
            restore_label,
            &self.focuses.restore,
            restore,
            Self::choose_restore,
            theme,
            cx,
        );
        let rows = vec![pause_row, BoxRow::Row(Box::new(countdown_row)), restore_row];
        self.section(None, rows, Some(note), theme, window, cx)
    }

    /// Off, Per track and Per album, each with what it does.
    fn loudness_section(&self, window: &mut Window, cx: &mut Context<Self>) -> GpuiSection {
        let theme = self.parts.theme.read(cx).theme();
        let loudness = self
            .chosen_loudness
            .as_ref()
            .map_or_else(|| self.parts.config.read(cx).loudness, |held| *held.value());
        let strings = self.parts.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let title: SharedString = text!(strings, Localizable, "Loudness").into_owned().into();
        let choices = [
            (
                BridgeLoudness::Off,
                "settings-loudness-off",
                &self.focuses.off,
                text!(strings, Localizable, "Off"),
                text!(strings, Core, "ui.gpui.settings.playback.loudness_off"),
            ),
            (
                BridgeLoudness::Track,
                "settings-loudness-track",
                &self.focuses.track,
                text!(strings, Localizable, "Per track"),
                text!(strings, Core, "ui.gpui.settings.playback.loudness_track"),
            ),
            (
                BridgeLoudness::Album,
                "settings-loudness-album",
                &self.focuses.album,
                text!(strings, Localizable, "Per album"),
                text!(strings, Core, "ui.gpui.settings.playback.loudness_album"),
            ),
        ];
        let rows = choices
            .into_iter()
            .map(|(choice, id, focus, label, note)| {
                let pane = cx.weak_entity();
                BoxRow::Control(GpuiRadio::element(
                    Control::new(id, label.into_owned(), focus),
                    Some(&note),
                    loudness == choice,
                    direction,
                    theme,
                    move |_, cx| {
                        // A released pane has closed.
                        drop(pane.update(cx, |pane, cx| pane.choose_loudness(choice, cx)));
                    },
                    cx,
                ))
            })
            .collect();
        self.section(Some(title), rows, None, theme, window, cx)
    }

    /// The switch Play on other devices.
    fn cast_section(
        &self,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> GpuiSection {
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let label: SharedString =
            text!(strings, Localizable, "Play on other devices").into_owned().into();
        let note: SharedString = text!(
            strings,
            Localizable,
            "Scan for Cast, AirPlay, and UPnP receivers on your network."
        )
        .into_owned()
        .into();
        let row = self.toggle(
            "settings-play-on-other-devices",
            label,
            &self.focuses.cast,
            enabled,
            Self::choose_cast,
            theme,
            cx,
        );
        self.section(None, vec![row], Some(note), theme, window, cx)
    }

    /// Why the receivers could not be read, else that bae is looking while it lists none, else the
    /// receivers.
    fn receivers_section(&self, window: &mut Window, cx: &mut Context<Self>) -> GpuiSection {
        let theme = self.parts.theme.read(cx).theme();
        let store = &self.stores.receivers;
        let failure = store
            .receivers_read_failure()
            .read(cx)
            .clone()
            .or_else(|| store.lists_nothing_read_failure().read(cx).clone())
            .and_then(|error| error.display_error(self.parts.strings.read(cx)));
        let rows = match failure {
            Some(failure) => vec![self.receivers_failure(&failure, theme, window, cx)],
            None if *store.lists_nothing().read(cx) => {
                let strings = self.parts.strings.read(cx);
                let looking = text!(strings, Localizable, "Looking for receivers…").into_owned();
                vec![BoxRow::Content(GpuiSpinner::new(looking, theme).into_any_element())]
            }
            None => self.receiver_rows(cx),
        };
        let strings = self.parts.strings.read(cx);
        let title: SharedString =
            text!(strings, Localizable, "Receivers on your network").into_owned().into();
        self.section(Some(title), rows, None, theme, window, cx)
    }

    /// The notice of a failed read of the receivers. The read answers again by itself, so the
    /// notice offers no Retry.
    fn receivers_failure(
        &self,
        failure: &DisplayError,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> BoxRow {
        let details_focus = kept_focus("settings-receivers-failed-details", window, cx);
        let notice = FailureNotice {
            id: "settings-receivers-failed",
            error: failure,
            look: NoticeLook::Filled(Default::default()),
            retry: None,
            details_focus,
        };
        BoxRow::Content(notice.element(&self.parts.presentations, &self.parts.strings, theme, cx))
    }

    fn receiver_rows(&self, cx: &Context<Self>) -> Vec<BoxRow> {
        let start = self.stores.cast_start.clone();
        let cast = self.library.cast();
        let receivers = self.stores.receivers.receivers().read(cx);
        GpuiCastRows {
            place: CastRowPlace::Page { stack: self.parts.presentations.clone() },
            receivers,
            connecting: self.stores.cast_start.read(cx).connecting(),
            on_cast: Rc::new(move |receiver: &BridgeCastReceiver, _, cx| {
                start.update(cx, |start, cx| start.cast(receiver.clone(), cx));
            }),
            on_disconnect: Rc::new(move |_, _| cast.stop_casting()),
            theme: self.parts.theme.clone(),
            strings: self.parts.strings.clone(),
        }
        .elements()
        .into_iter()
        .map(BoxRow::Content)
        .collect()
    }

    /// What a track a receiver can't play directly is converted to.
    fn format_section(&self, window: &mut Window, cx: &mut Context<Self>) -> GpuiSection {
        let theme = self.parts.theme.read(cx).theme();
        let format = self
            .chosen_format
            .as_ref()
            .map_or_else(|| self.parts.config.read(cx).cast_transcode_format, |held| *held.value());
        let strings = self.parts.strings.read(cx);
        let label: SharedString = text!(strings, Localizable, "Convert to").into_owned().into();
        let note: SharedString =
            text!(strings, Core, "ui.gpui.settings.playback.convert_to").into_owned().into();
        let formats = vec![
            (BridgeCastTranscodeFormat::Mp3, "MP3".into()),
            (
                BridgeCastTranscodeFormat::Wav,
                text!(strings, Localizable, "WAV (lossless)").into_owned().into(),
            ),
        ];
        let row = self.choice_row(
            "settings-convert-to",
            label,
            &self.focuses.format,
            formats,
            format,
            true,
            Self::choose_format,
            theme,
            cx,
        );
        self.section(None, vec![BoxRow::Row(Box::new(row))], Some(note), theme, window, cx)
    }
}

impl<H: LibrarySessionHandle + LibraryCalls> Render for GpuiSettingsPlayback<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let cast_enabled = self
            .chosen_cast
            .as_ref()
            .map_or_else(|| self.parts.config.read(cx).cast_enabled, |held| *held.value());
        let mut sections = vec![
            self.session_section(window, cx),
            self.loudness_section(window, cx),
            self.cast_section(cast_enabled, window, cx),
        ];
        // The receivers and their format show once the setting that allows them is stored.
        if self.parts.config.read(cx).cast_enabled {
            sections.push(self.receivers_section(window, cx));
            sections.push(self.format_section(window, cx));
        }
        pane_column("settings-pane-playback", sections, theme, cx)
    }
}
