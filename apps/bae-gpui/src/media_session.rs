use std::{cell::Cell, io, sync::Arc};

use bae_gpui_bae_kit::{bridge_words::BridgeText, strings::Strings, text, AppHandle};
use bae_gpui_bae_kit_services::{
    media_session::{
        MediaError, MediaEvent, MediaOccurrences, MediaPlayback, MediaPublication, MediaSession,
    },
    Library, PlaybackMirrors,
};
use gpui::{AnyWindowHandle, App, Entity, Global, PromptButton, PromptLevel, RenderImage, Task};

use crate::{diagnostics::log_failure, instance::Edition};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "linux")]
use linux::DesktopSession;
#[cfg(target_os = "windows")]
use windows::DesktopSession;

pub(super) struct DesktopMedia {
    edition: Edition,
    occurrences: MediaOccurrences,
}

impl Global for DesktopMedia {}

impl DesktopMedia {
    pub(super) fn install(edition: Edition, cx: &mut App) {
        cx.set_global(Self { edition, occurrences: MediaOccurrences::default() });
    }
}

pub(super) type OpenMediaSession<H> = fn(
    &Library<H>,
    &PlaybackMirrors,
    Entity<Strings>,
    AnyWindowHandle,
    &mut App,
) -> Option<PlayerMediaSession>;

pub(super) struct PlayerMediaSession {
    service: Entity<MediaSession>,
    desktop: DesktopSession,
}

impl PlayerMediaSession {
    pub(super) fn open(
        library: &Library<AppHandle>,
        mirrors: &PlaybackMirrors,
        strings: Entity<Strings>,
        window: AnyWindowHandle,
        cx: &mut App,
    ) -> Option<Self> {
        let media = cx.try_global::<DesktopMedia>()?;
        let occurrences = media.occurrences.clone();
        let edition = media.edition;
        let (sender, events) = async_channel::unbounded();
        let desktop = DesktopSession::open(edition, window, sender, cx);
        let publish = desktop.publisher();
        let report_strings = strings.clone();
        let reported = Cell::new(false);
        let service = library.follow_media_controls(
            mirrors,
            occurrences,
            events,
            move |next, cx| publish(DesktopPublication::new(next, strings.read(cx)), cx),
            move |cx| {
                let window = cx
                    .windows()
                    .into_iter()
                    .find(|candidate| candidate == &window)
                    .or_else(|| cx.active_window())
                    .or_else(|| cx.windows().into_iter().next());
                if let Some(window) = window {
                    drop(window.update(cx, |_, window, _| window.activate_window()));
                }
            },
            move |error, cx| {
                log_failure("Use the system media controls", error.as_ref());
                if !reported.replace(true) {
                    let strings = report_strings.read(cx);
                    let message =
                        text!(strings, Core, "ui.gpui.media_controls.failed").into_owned();
                    let dismiss =
                        PromptButton::Ok(text!(strings, Localizable, "OK").into_owned().into());
                    drop(window.update(cx, |_, window, cx| {
                        drop(window.prompt(PromptLevel::Warning, &message, None, &[dismiss], cx));
                    }));
                }
            },
            cx,
        );
        Some(Self { service, desktop })
    }

    pub(super) fn close(self, cx: &mut App) -> Task<()> {
        self.service.update(cx, |service, cx| service.close(cx));
        self.desktop.close()
    }
}

#[derive(Clone)]
struct DesktopPublication {
    playback: Option<MediaPlayback>,
    title: Option<String>,
    artist: Option<String>,
    artwork: Option<Arc<RenderImage>>,
    timeline_changed: bool,
}

impl DesktopPublication {
    fn new(publication: MediaPublication, strings: &Strings) -> Self {
        let metadata = publication.playback.as_ref().map(|playback| &playback.metadata);
        Self {
            title: metadata.map(|metadata| {
                metadata.title.clone().unwrap_or_else(|| {
                    text!(strings, Core, "core.playback.removed_track").into_owned()
                })
            }),
            artist: metadata
                .and_then(|metadata| metadata.artist.as_ref().map(|artist| artist.text(strings))),
            playback: publication.playback,
            artwork: publication.artwork,
            timeline_changed: publication.timeline_changed,
        }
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
