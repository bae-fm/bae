use std::{cell::Cell, io, num::TryFromIntError, sync::Arc};
#[cfg(target_os = "linux")]
use std::{env, path::PathBuf};

use bae_gpui_bae_kit::unless_released::UpdateUnlessClosed;
use bae_gpui_bae_kit::{bridge_words::BridgeText, strings::Strings, text, AppHandle};
use bae_gpui_bae_kit_services::{
    media_session::{
        MediaError, MediaEvent, MediaMetadata, MediaOccurrences, MediaPlayback, MediaPublication,
    },
    AppService,
};
use gpui::{AnyWindowHandle, App, Entity, Global, RenderImage};

use crate::{diagnostics::log_failure, instance::Edition};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "linux")]
pub(super) use linux::DesktopSession;
#[cfg(target_os = "windows")]
pub(super) use windows::DesktopSession;

#[derive(Clone)]
pub(super) struct DesktopMedia {
    edition: Edition,
    occurrences: MediaOccurrences,
    /// Where bae writes the cover of what plays for the desktop to read.
    #[cfg(target_os = "linux")]
    cover_directory: PathBuf,
}

impl Global for DesktopMedia {}

impl DesktopMedia {
    pub(super) fn install(edition: Edition, cx: &mut App) {
        cx.set_global(Self {
            edition,
            occurrences: MediaOccurrences::default(),
            #[cfg(target_os = "linux")]
            cover_directory: env::var_os("XDG_RUNTIME_DIR")
                .map_or_else(env::temp_dir, PathBuf::from),
        });
    }
}

pub(super) type OpenMediaSession<H> =
    fn(&mut AppService<H>, Entity<Strings>, AnyWindowHandle, &mut App) -> DesktopSession;

/// Open the system's media controls for one library's service, which follows what it plays.
pub(super) fn open(
    service: &mut AppService<AppHandle>,
    strings: Entity<Strings>,
    window: AnyWindowHandle,
    cx: &mut App,
) -> DesktopSession {
    let media = cx.global::<DesktopMedia>().clone();
    let edition = media.edition;
    let (sender, events) = async_channel::unbounded();
    let failures = sender.clone();
    let desktop = DesktopSession::open(&media, window, sender, cx);
    let publish = desktop.publisher();
    let report_strings = strings.clone();
    let reported = Cell::new(false);
    service.activate_media_controls(
        media.occurrences,
        events,
        move |next, cx| publish(DesktopPublication::new(next, strings.read(cx), &failures), cx),
        move |cx| {
            let window = cx
                .windows()
                .into_iter()
                .find(|candidate| candidate == &window)
                .or_else(|| cx.active_window())
                .or_else(|| cx.windows().into_iter().next());
            if let Some(window) = window {
                window.update_unless_closed(cx, |window, _| window.activate_window());
            }
        },
        move |error, cx| {
            log_failure("Use the system media controls", error.as_ref());
            if !reported.replace(true) {
                crate::launch_notice::show_media_failure(
                    cx,
                    edition,
                    &report_strings,
                    error.as_ref(),
                );
            }
        },
        cx,
    );
    desktop
}

#[derive(Clone)]
struct DesktopPublication {
    track: Option<DesktopTrack>,
    artwork: Option<Arc<RenderImage>>,
    timeline_changed: bool,
}

/// What plays, with the words and the length that the system's controls show for it.
#[derive(Clone)]
struct DesktopTrack {
    playback: MediaPlayback,
    title: String,
    artist: Option<String>,
    /// The track's length as the system counts it.
    length: Option<i64>,
}

impl DesktopPublication {
    fn new(
        publication: MediaPublication,
        strings: &Strings,
        events: &async_channel::Sender<MediaEvent>,
    ) -> Self {
        Self {
            track: publication
                .playback
                .map(|playback| DesktopTrack::new(playback, strings, events)),
            artwork: publication.artwork,
            timeline_changed: publication.timeline_changed,
        }
    }
}

impl DesktopTrack {
    /// A length that the system can't count goes to `events` as an error, and the track is then
    /// one of unknown length.
    fn new(
        mut playback: MediaPlayback,
        strings: &Strings,
        events: &async_channel::Sender<MediaEvent>,
    ) -> Self {
        let (title, artist) = match &playback.metadata {
            MediaMetadata::Library { title, artist, .. } => {
                (title.clone(), artist.as_ref().map(|artist| artist.text(strings)))
            }
            MediaMetadata::Preview { name } => (name.clone(), None),
            MediaMetadata::Removed => {
                (text!(strings, Core, "core.playback.removed_track").into_owned(), None)
            }
        };
        let length = match playback.duration_ms.map(system_length).transpose() {
            Ok(length) => length,
            Err(error) => {
                report_async(events, error.into());
                playback.duration_ms = None;
                None
            }
        };
        Self { playback, title, artist, length }
    }
}

/// A track's length as the system's controls count it: Linux in microseconds, and Windows in
/// ticks of 100 nanoseconds.
fn system_length(milliseconds: u64) -> Result<i64, TryFromIntError> {
    let per_millisecond: u128 = if cfg!(windows) { 10_000 } else { 1_000 };
    i64::try_from(u128::from(milliseconds) * per_millisecond)
}

/// Whether the system's controls show another picture, or lose or gain one.
fn cover_changed(shown: Option<&Arc<RenderImage>>, next: Option<&Arc<RenderImage>>) -> bool {
    match (shown, next) {
        (Some(shown), Some(next)) => !Arc::ptr_eq(shown, next),
        (None, None) => false,
        _ => true,
    }
}

fn encode_cover(image: &RenderImage, writer: impl io::Write) -> Result<(), MediaError> {
    use image::ImageEncoder;
    let frame = image.as_bytes(0).ok_or_else(|| io::Error::other("The cover has no frame"))?;
    let size = image.size(0);
    let width = u32::try_from(i32::from(size.width))?;
    let height = u32::try_from(i32::from(size.height))?;
    let mut pixels = frame.to_vec();
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    image::codecs::png::PngEncoder::new(writer).write_image(
        &pixels,
        width,
        height,
        image::ExtendedColorType::Rgba8,
    )?;
    Ok(())
}

fn report_async(events: &async_channel::Sender<MediaEvent>, error: MediaError) {
    if let Err(error) = events.try_send(MediaEvent::Failed(error)) {
        let MediaEvent::Failed(error) = error.into_inner() else {
            unreachable!("the event reports a media error");
        };
        log_failure("Use the system media controls", error.as_ref());
    }
}
