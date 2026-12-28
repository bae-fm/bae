use std::{
    cell::RefCell,
    rc::Rc,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};

use bae_gpui_bae_kit::line_clock::line_now_ms;
use bae_gpui_bae_kit_services::{
    media_session::{MediaCommand, MediaError, MediaEvent},
    ElapsedAnchor,
};
use gpui::{AnyWindowHandle, App, Subscription, Task, Window};
use windows::{
    core::{factory, HSTRING},
    Foundation::{TimeSpan, TypedEventHandler},
    Media::{
        MediaPlaybackStatus, MediaPlaybackType, PlaybackPositionChangeRequestedEventArgs,
        SystemMediaTransportControls, SystemMediaTransportControlsButton,
        SystemMediaTransportControlsButtonPressedEventArgs,
        SystemMediaTransportControlsTimelineProperties,
    },
    Storage::Streams::{DataWriter, InMemoryRandomAccessStream, RandomAccessStreamReference},
    Win32::{
        Foundation::HWND,
        System::WinRT::{
            ISystemMediaTransportControlsInterop, RoInitialize, RoUninitialize,
            RO_INIT_SINGLETHREADED,
        },
    },
};

use super::{
    cover_changed, encode_cover, report_async, DesktopMedia, DesktopPublication, DesktopTrack,
};
use crate::windows_handle;

pub(crate) struct DesktopSession {
    state: Rc<RefCell<State>>,
    _closed: Subscription,
}

struct State {
    window: AnyWindowHandle,
    events: async_channel::Sender<MediaEvent>,
    binding: Option<Binding>,
    current: Option<DesktopPublication>,
    thumbnail: Thumbnail,
}

/// The cover of what plays, as the system's controls take it.
enum Thumbnail {
    /// Nothing plays with a cover, or its thumbnail could not be made.
    Absent,
    Encoding {
        _work: Task<()>,
    },
    Ready(RandomAccessStreamReference),
}

impl DesktopSession {
    pub(super) fn open(
        _: &DesktopMedia,
        window: AnyWindowHandle,
        events: async_channel::Sender<MediaEvent>,
        cx: &mut App,
    ) -> Self {
        let mut state =
            State { window, events, binding: None, current: None, thumbnail: Thumbnail::Absent };
        state.bind(cx);
        let state = Rc::new(RefCell::new(state));
        let weak = Rc::downgrade(&state);
        let closed = cx.on_window_closed(move |cx, id| {
            if let Some(state) = weak.upgrade() {
                let mut state = state.borrow_mut();
                if id == state.window.window_id() {
                    state.binding = None;
                    if let Some(window) =
                        cx.active_window().or_else(|| cx.windows().into_iter().next())
                    {
                        state.window = window;
                        state.bind(cx);
                    }
                }
            }
        });
        Self { state, _closed: closed }
    }

    pub(super) fn publisher(&self) -> impl Fn(DesktopPublication, &mut App) + 'static {
        let weak = Rc::downgrade(&self.state);
        move |next, cx| {
            if let Some(state) = weak.upgrade() {
                State::publish(&state, next, cx);
            }
        }
    }

    /// The task ends once another session can take the system's controls.
    pub(crate) fn close(self) -> Task<()> {
        let mut state = self.state.borrow_mut();
        state.thumbnail = Thumbnail::Absent;
        state.binding = None;
        Task::ready(())
    }
}

impl State {
    fn bind(&mut self, cx: &mut App) {
        let result =
            self.window.update(cx, |_, window, _| Binding::new(window, self.events.clone()));
        match result {
            Ok(Ok(binding)) => {
                self.binding = Some(binding);
                if let Err(error) = self.write_current(true, true) {
                    report_async(&self.events, error);
                }
            }
            Ok(Err(error)) => report_async(&self.events, error),
            Err(error) => report_async(&self.events, error.into()),
        }
    }

    fn publish(state: &Rc<RefCell<Self>>, next: DesktopPublication, cx: &mut App) {
        let mut native = state.borrow_mut();
        let previous = native.current.as_ref();
        let old_track = previous.and_then(|previous| previous.track.as_ref());
        let track = next.track.as_ref();
        let old_image = previous.and_then(|previous| previous.artwork.as_ref());
        let art_changed = cover_changed(old_image, next.artwork.as_ref());
        let metadata_changed = art_changed
            || previous.is_none()
            || old_track.map(shown_words) != track.map(shown_words);
        let timeline_changed =
            next.timeline_changed || old_track.map(shown_line) != track.map(shown_line);
        if art_changed {
            native.thumbnail = Thumbnail::Absent;
            if let Some(image) = next.artwork.clone() {
                let weak = Rc::downgrade(state);
                let background = cx.background_executor().spawn(async move {
                    let mut png = Vec::new();
                    encode_cover(&image, &mut png)?;
                    Ok::<_, MediaError>(png)
                });
                let work = cx.spawn(async move |_| {
                    let result = match background.await {
                        Ok(bytes) => thumbnail(&bytes).await.map_err(Into::into),
                        Err(error) => Err(error),
                    };
                    if let Some(state) = weak.upgrade() {
                        let mut native = state.borrow_mut();
                        match result {
                            Ok(thumbnail) => {
                                native.thumbnail = Thumbnail::Ready(thumbnail);
                                if let Err(error) = native.write_current(true, false) {
                                    report_async(&native.events, error);
                                }
                            }
                            Err(error) => {
                                native.thumbnail = Thumbnail::Absent;
                                report_async(&native.events, error);
                            }
                        }
                    }
                });
                native.thumbnail = Thumbnail::Encoding { _work: work };
            }
        }
        native.current = Some(next);
        if let Err(error) = native.write_current(metadata_changed, timeline_changed) {
            report_async(&native.events, error);
        }
    }

    fn write_current(&self, metadata: bool, timeline: bool) -> Result<(), MediaError> {
        let (Some(binding), Some(current)) = (&self.binding, &self.current) else {
            return Ok(());
        };
        let thumbnail = match &self.thumbnail {
            Thumbnail::Ready(thumbnail) => Some(thumbnail),
            Thumbnail::Absent | Thumbnail::Encoding { .. } => None,
        };
        binding.publish(current, thumbnail, metadata, timeline)?;
        Ok(())
    }
}

/// What the system's display says of `track`.
fn shown_words(track: &DesktopTrack) -> (&str, Option<&str>, Option<&str>, u64) {
    let playback = &track.playback;
    (&track.title, track.artist.as_deref(), playback.metadata.album(), playback.occurrence)
}

/// What the system's timeline says of `track`.
fn shown_line(track: &DesktopTrack) -> (Option<ElapsedAnchor>, Option<u64>, u64) {
    let playback = &track.playback;
    (playback.position, playback.duration_ms, playback.occurrence)
}

struct Apartment;

impl Apartment {
    fn open() -> windows::core::Result<Self> {
        // GPUI owns this thread. The matching uninitialization releases our registration.
        unsafe { RoInitialize(RO_INIT_SINGLETHREADED)? };
        Ok(Self)
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        // This value stays with the foreground HWND binding.
        unsafe { RoUninitialize() };
    }
}

struct Binding {
    controls: SystemMediaTransportControls,
    occurrence: Arc<AtomicU64>,
    button: Option<i64>,
    seek: Option<i64>,
    events: async_channel::Sender<MediaEvent>,
    _apartment: Apartment,
}

impl Binding {
    fn new(window: &Window, events: async_channel::Sender<MediaEvent>) -> Result<Self, MediaError> {
        let apartment = Apartment::open()?;
        let hwnd = windows_handle::hwnd(window)?;
        let interop =
            factory::<SystemMediaTransportControls, ISystemMediaTransportControlsInterop>()?;
        // The borrowed GPUI window keeps the HWND alive for GetForWindow.
        let controls = unsafe { interop.GetForWindow(HWND(hwnd as _))? };
        let mut binding = Self {
            controls,
            occurrence: Arc::new(AtomicU64::new(0)),
            button: None,
            seek: None,
            events,
            _apartment: apartment,
        };
        binding.register()?;
        Ok(binding)
    }

    fn register(&mut self) -> windows::core::Result<()> {
        let occurrence = self.occurrence.clone();
        let events = self.events.clone();
        let buttons = TypedEventHandler::<
            SystemMediaTransportControls,
            SystemMediaTransportControlsButtonPressedEventArgs,
        >::new(move |_, args| {
            if let Some(args) = args.as_ref() {
                let command = match args.Button()? {
                    SystemMediaTransportControlsButton::Play => MediaCommand::Play,
                    SystemMediaTransportControlsButton::Pause => MediaCommand::Pause,
                    SystemMediaTransportControlsButton::Next => MediaCommand::Next,
                    SystemMediaTransportControlsButton::Previous => MediaCommand::Previous,
                    _ => return Ok(()),
                };
                dispatch(&occurrence, &events, command);
            }
            Ok(())
        });
        self.button = Some(self.controls.ButtonPressed(&buttons)?);
        let occurrence = self.occurrence.clone();
        let events = self.events.clone();
        let seek = TypedEventHandler::<
            SystemMediaTransportControls,
            PlaybackPositionChangeRequestedEventArgs,
        >::new(move |_, args| {
            if let Some(args) = args.as_ref() {
                let ticks = args.RequestedPlaybackPosition()?.Duration;
                dispatch(&occurrence, &events, MediaCommand::SeekToMicros(ticks / 10));
            }
            Ok(())
        });
        self.seek = Some(self.controls.PlaybackPositionChangeRequested(&seek)?);
        Ok(())
    }

    fn publish(
        &self,
        current: &DesktopPublication,
        thumbnail: Option<&RandomAccessStreamReference>,
        metadata: bool,
        timeline: bool,
    ) -> windows::core::Result<()> {
        let track = current.track.as_ref();
        let playback = track.map(|track| &track.playback);
        if metadata {
            let display = self.controls.DisplayUpdater()?;
            display.ClearAll()?;
            if let Some(DesktopTrack { playback, title, artist, .. }) = track {
                display.SetType(MediaPlaybackType::Music)?;
                let music = display.MusicProperties()?;
                music.SetTitle(&HSTRING::from(title.as_str()))?;
                music.SetArtist(&HSTRING::from(artist.as_deref().unwrap_or_default()))?;
                music
                    .SetAlbumTitle(&HSTRING::from(playback.metadata.album().unwrap_or_default()))?;
                if let Some(thumbnail) = thumbnail {
                    display.SetThumbnail(thumbnail)?;
                }
            }
            display.Update()?;
        }
        if timeline {
            self.controls.UpdateTimelineProperties(&timeline_for(track)?)?;
        }
        let status = match playback {
            Some(playback) if playback.position.is_some_and(|position| position.moving) => {
                MediaPlaybackStatus::Playing
            }
            Some(_) => MediaPlaybackStatus::Paused,
            None => MediaPlaybackStatus::Stopped,
        };
        self.controls.SetPlaybackStatus(status)?;
        self.controls.SetIsNextEnabled(playback.is_some_and(|playback| playback.has_next))?;
        self.controls
            .SetIsPreviousEnabled(playback.is_some_and(|playback| playback.has_previous))?;
        self.controls.SetIsPlayEnabled(playback.is_some())?;
        self.controls.SetIsPauseEnabled(playback.is_some())?;
        self.occurrence
            .store(playback.map_or(0, |playback| playback.occurrence), Ordering::Release);
        self.controls.SetIsEnabled(playback.is_some())
    }
}

impl Drop for Binding {
    fn drop(&mut self) {
        self.occurrence.store(0, Ordering::Release);
        let remove_button = self.button.map(|token| self.controls.RemoveButtonPressed(token));
        let remove_seek =
            self.seek.map(|token| self.controls.RemovePlaybackPositionChangeRequested(token));
        let disable = self.controls.SetIsEnabled(false);
        let clear = self.controls.DisplayUpdater().and_then(|display| {
            display.ClearAll()?;
            display.Update()?;
            Ok(())
        });
        for result in [remove_button, remove_seek, Some(disable), Some(clear)].into_iter().flatten()
        {
            if let Err(error) = result {
                report_async(&self.events, error.into());
            }
        }
    }
}

fn dispatch(
    occurrence: &Arc<AtomicU64>,
    events: &async_channel::Sender<MediaEvent>,
    command: MediaCommand,
) {
    let id = occurrence.load(Ordering::Acquire);
    if id != 0 {
        let current = occurrence.clone();
        // Closing the session drops its receiver, including queued callbacks.
        drop(events.try_send(MediaEvent::Transport {
            occurrence: id,
            command,
            valid: Box::new(move || current.load(Ordering::Acquire) == id),
        }));
    }
}

fn timeline_for(
    track: Option<&DesktopTrack>,
) -> windows::core::Result<SystemMediaTransportControlsTimelineProperties> {
    let timeline = SystemMediaTransportControlsTimelineProperties::new()?;
    let length = track.and_then(|track| track.length);
    // A timeline has no unknown position, so the start stands until core tells a line.
    let position = track.and_then(|track| track.playback.position_at(line_now_ms())).unwrap_or(0);
    let position = ticks(position);
    // A track of unknown length ends where playback is, and takes no seek.
    let end = length.map_or(position, |length| TimeSpan { Duration: length });
    timeline.SetStartTime(ticks(0))?;
    timeline.SetMinSeekTime(ticks(0))?;
    timeline.SetEndTime(end)?;
    timeline.SetMaxSeekTime(if length.is_some() { end } else { ticks(0) })?;
    timeline.SetPosition(position)?;
    Ok(timeline)
}

fn ticks(milliseconds: i64) -> TimeSpan {
    TimeSpan { Duration: milliseconds.saturating_mul(10_000) }
}

async fn thumbnail(bytes: &[u8]) -> windows::core::Result<RandomAccessStreamReference> {
    let stream = InMemoryRandomAccessStream::new()?;
    let writer = DataWriter::CreateDataWriter(&stream)?;
    writer.WriteBytes(bytes)?;
    writer.StoreAsync()?.await?;
    writer.DetachStream()?;
    stream.Seek(0)?;
    RandomAccessStreamReference::CreateFromStream(&stream)
}
