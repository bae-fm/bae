use std::{
    cell::RefCell,
    io,
    rc::Rc,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};

use bae_gpui_bae_kit::line_clock::line_now_ms;
use bae_gpui_bae_kit_services::media_session::{
    MediaCommand, MediaError, MediaEvent, MediaPlayback,
};
use gpui::{AnyWindowHandle, App, Subscription, Task, Window};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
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

use super::{encode_cover, report_async, DesktopPublication, Edition};

pub(crate) struct DesktopSession {
    state: Rc<RefCell<State>>,
    _closed: Subscription,
}

struct State {
    window: AnyWindowHandle,
    events: async_channel::Sender<MediaEvent>,
    binding: Option<Binding>,
    current: Option<DesktopPublication>,
    thumbnail: Option<RandomAccessStreamReference>,
    artwork_task: Option<Task<()>>,
}

impl DesktopSession {
    pub(super) fn open(
        _: Edition,
        window: AnyWindowHandle,
        events: async_channel::Sender<MediaEvent>,
        cx: &mut App,
    ) -> Self {
        let mut state = State {
            window,
            events,
            binding: None,
            current: None,
            thumbnail: None,
            artwork_task: None,
        };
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
        state.artwork_task = None;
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
        let old_track = previous.and_then(|previous| previous.playback.as_ref());
        let track = next.playback.as_ref();
        let old_image = previous.and_then(|previous| previous.artwork.as_ref());
        let art_changed = match (old_image, next.artwork.as_ref()) {
            (Some(old), Some(next)) => !Arc::ptr_eq(old, next),
            (None, None) => false,
            _ => true,
        };
        let metadata_changed = art_changed
            || previous.is_none_or(|previous| {
                previous.title != next.title || previous.artist != next.artist
            })
            || old_track.map(|playback| (&playback.metadata.album, playback.occurrence))
                != track.map(|playback| (&playback.metadata.album, playback.occurrence));
        let timeline_changed = next.timeline_changed
            || old_track
                .map(|playback| (playback.position, playback.duration_ms, playback.occurrence))
                != track
                    .map(|playback| (playback.position, playback.duration_ms, playback.occurrence));
        if art_changed {
            native.artwork_task = None;
            native.thumbnail = None;
            if let Some(image) = next.artwork.clone() {
                let weak = Rc::downgrade(state);
                let background = cx.background_executor().spawn(async move {
                    let mut png = Vec::new();
                    encode_cover(&image, &mut png)?;
                    Ok::<_, MediaError>(png)
                });
                native.artwork_task = Some(cx.spawn(async move |_| {
                    let result = match background.await {
                        Ok(bytes) => thumbnail(&bytes).await.map_err(Into::into),
                        Err(error) => Err(error),
                    };
                    if let Some(state) = weak.upgrade() {
                        let mut native = state.borrow_mut();
                        match result {
                            Ok(thumbnail) => {
                                native.thumbnail = Some(thumbnail);
                                if let Err(error) = native.write_current(true, false) {
                                    report_async(&native.events, error);
                                }
                            }
                            Err(error) => report_async(&native.events, error),
                        }
                    }
                }));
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
        binding.publish(current, self.thumbnail.as_ref(), metadata, timeline)?;
        Ok(())
    }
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
        let handle = HasWindowHandle::window_handle(window)
            .map_err(|error| io::Error::other(error.to_string()))?;
        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            return Err(io::Error::other("The window has no Windows handle").into());
        };
        let interop =
            factory::<SystemMediaTransportControls, ISystemMediaTransportControlsInterop>()?;
        // The borrowed GPUI window keeps the HWND alive for GetForWindow.
        let controls = unsafe { interop.GetForWindow(HWND(handle.hwnd.get() as _))? };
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
        let playback = current.playback.as_ref();
        if metadata {
            let display = self.controls.DisplayUpdater()?;
            display.ClearAll()?;
            if let Some(playback) = playback {
                display.SetType(MediaPlaybackType::Music)?;
                let music = display.MusicProperties()?;
                music.SetTitle(&HSTRING::from(current.title.as_deref().unwrap_or_default()))?;
                music.SetArtist(&HSTRING::from(current.artist.as_deref().unwrap_or_default()))?;
                music.SetAlbumTitle(&HSTRING::from(
                    playback.metadata.album.as_deref().unwrap_or_default(),
                ))?;
                if let Some(thumbnail) = thumbnail {
                    display.SetThumbnail(thumbnail)?;
                }
            }
            display.Update()?;
        }
        if timeline {
            self.controls.UpdateTimelineProperties(&timeline_for(playback)?)?;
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
    playback: Option<&MediaPlayback>,
) -> windows::core::Result<SystemMediaTransportControlsTimelineProperties> {
    let timeline = SystemMediaTransportControlsTimelineProperties::new()?;
    let duration = playback.and_then(|playback| playback.duration_ms);
    let position = playback.map_or(0, |playback| playback.position_at(line_now_ms()));
    let end = duration.and_then(|duration| i64::try_from(duration).ok()).unwrap_or(position);
    timeline.SetStartTime(ticks(0))?;
    timeline.SetMinSeekTime(ticks(0))?;
    timeline.SetEndTime(ticks(end))?;
    timeline.SetMaxSeekTime(ticks(if duration.is_some() { end } else { 0 }))?;
    timeline.SetPosition(ticks(position))?;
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
