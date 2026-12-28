use std::{error::Error, sync::Arc};

use bae_gpui_bae_kit::{
    line_clock::line_now_ms, BridgeCoverImageSource, BridgeImageRef, BridgePictureFit,
    BridgePictureTurn,
};
use gpui::{App, AppContext, Context, Entity, RenderImage, Subscription, Task};

use super::{MediaCommand, MediaControlService, MediaMetadata, MediaOccurrences, MediaPlayback};
use crate::{ImageCore, ImageStore, Playback, PlaybackStore, PreviewAudio};

pub type MediaError = Box<dyn Error + Send + Sync>;

pub enum MediaEvent {
    Transport { occurrence: u64, command: MediaCommand, valid: Box<dyn FnOnce() -> bool + Send> },
    Raise,
    Failed(MediaError),
}

#[derive(Clone)]
pub struct MediaPublication {
    pub playback: Option<MediaPlayback>,
    pub artwork: Option<Arc<RenderImage>>,
    pub timeline_changed: bool,
}

type Publish = dyn FnMut(MediaPublication, &mut App);
type Report = dyn Fn(MediaError, &mut App);

/// The cover of the play that the session shows.
struct Cover {
    occurrence: u64,
    image: BridgeImageRef,
    /// None until the image store answers, and when it has no picture to give.
    picture: Option<Arc<RenderImage>>,
    _load: Task<()>,
}

/// Projects what the playback store shows onto the system session.
pub struct MediaSession {
    playback: MediaControlService,
    publish: Box<Publish>,
    report: Box<Report>,
    cover: Option<Cover>,
    commands: Option<Task<()>>,
    reads: Vec<Subscription>,
    now: Box<dyn Fn() -> i64>,
}

impl MediaSession {
    pub fn follow(
        store: &Entity<PlaybackStore>,
        images: ImageStore<impl ImageCore>,
        playback: Arc<impl Playback>,
        preview_audio: Arc<impl PreviewAudio>,
        occurrences: MediaOccurrences,
        events: async_channel::Receiver<MediaEvent>,
        publish: impl FnMut(MediaPublication, &mut App) + 'static,
        raise: impl Fn(&mut App) + 'static,
        report: impl Fn(MediaError, &mut App) + 'static,
        cx: &mut App,
    ) -> Entity<Self> {
        Self::follow_with_clock(
            store,
            images,
            playback,
            preview_audio,
            occurrences,
            events,
            publish,
            raise,
            report,
            line_now_ms,
            cx,
        )
    }

    pub fn follow_with_clock(
        store: &Entity<PlaybackStore>,
        images: ImageStore<impl ImageCore>,
        playback: Arc<impl Playback>,
        preview_audio: Arc<impl PreviewAudio>,
        occurrences: MediaOccurrences,
        events: async_channel::Receiver<MediaEvent>,
        publish: impl FnMut(MediaPublication, &mut App) + 'static,
        raise: impl Fn(&mut App) + 'static,
        report: impl Fn(MediaError, &mut App) + 'static,
        now: impl Fn() -> i64 + 'static,
        cx: &mut App,
    ) -> Entity<Self> {
        let shown = store.read(cx);
        let queue_status = shown.queue_status().clone();
        let track_line = shown.track_line().clone();
        let preview_line = shown.preview_line().clone();
        let media_control = shown.media_control().clone();
        cx.new(|cx: &mut Context<Self>| {
            let commands = cx.spawn(async move |session, cx| {
                while let Ok(event) = events.recv().await {
                    if session
                        .update(cx, |session, cx| match event {
                            MediaEvent::Transport { occurrence, command, valid } => {
                                if valid() {
                                    session.playback.command(
                                        occurrence,
                                        command,
                                        playback.as_ref(),
                                        preview_audio.as_ref(),
                                        (session.now)(),
                                    );
                                }
                            }
                            MediaEvent::Raise => raise(cx),
                            MediaEvent::Failed(error) => (session.report)(error, cx),
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            });
            let mut session = Self {
                playback: MediaControlService::new(occurrences),
                publish: Box::new(publish),
                report: Box::new(report),
                cover: None,
                commands: Some(commands),
                reads: Vec::new(),
                now: Box::new(now),
            };
            if let Some(queue) = queue_status.read(cx) {
                session.playback.apply_queue(queue);
            }
            session.playback.apply_timeline(
                track_line.read(cx).clone(),
                preview_line.read(cx).clone(),
                (session.now)(),
            );
            if let Some(media) = media_control.read(cx) {
                if session.playback.apply_media(media.clone(), (session.now)()) {
                    session.load_cover(&images, cx);
                    session.publish(false, cx);
                }
            }
            let apply_lines = {
                let track_line = track_line.clone();
                let preview_line = preview_line.clone();
                move |session: &mut Self, cx: &mut Context<Self>| {
                    if session.playback.apply_timeline(
                        track_line.read(cx).clone(),
                        preview_line.read(cx).clone(),
                        (session.now)(),
                    ) {
                        session.publish(true, cx);
                    }
                }
            };
            let apply_preview_lines = apply_lines.clone();
            session.reads = vec![
                cx.observe(&queue_status, |session, row, cx| {
                    if let Some(queue) = row.read(cx) {
                        if session.playback.apply_queue(queue) {
                            session.publish(false, cx);
                        }
                    }
                }),
                cx.observe(&track_line, move |session, _, cx| apply_lines(session, cx)),
                cx.observe(&preview_line, move |session, _, cx| apply_preview_lines(session, cx)),
                cx.observe(&media_control, move |session, row, cx| {
                    if let Some(media) = row.read(cx) {
                        if session.playback.apply_media(media.clone(), (session.now)()) {
                            session.load_cover(&images, cx);
                            session.publish(false, cx);
                        }
                    }
                }),
            ];
            session
        })
    }

    fn load_cover(&mut self, images: &ImageStore<impl ImageCore>, cx: &mut Context<Self>) {
        let next = self.playback.current().and_then(|playback| match &playback.metadata {
            MediaMetadata::Library { cover: Some(image), .. } => {
                Some((playback.occurrence, image.clone()))
            }
            _ => None,
        });
        let shown = self.cover.as_ref().map(|cover| (cover.occurrence, &cover.image));
        if shown == next.as_ref().map(|(occurrence, image)| (*occurrence, image)) {
            return;
        }
        self.cover = next.map(|(occurrence, image)| {
            let source = BridgeCoverImageSource::Library { image: image.clone() };
            // The system's media controls get the whole picture.
            let request = images.request(
                source.into(),
                512,
                BridgePictureFit::Contain,
                BridgePictureTurn::Visible,
            );
            let load = request.present(cx, |session: &mut Self, result, cx| {
                // A cover that can't be loaded is no error of the system's session, which
                // shows the track with no picture. The image store logs the failure.
                if let Ok(Some(picture)) = result {
                    let cover = session.cover.as_mut().expect("a cover's load is dropped with it");
                    cover.picture = Some(picture);
                    session.publish(false, cx);
                }
            });
            Cover { occurrence, image, picture: None, _load: load }
        });
    }

    fn publish(&mut self, timeline_changed: bool, cx: &mut App) {
        (self.publish)(
            MediaPublication {
                playback: self.playback.current().cloned(),
                artwork: self.cover.as_ref().and_then(|cover| cover.picture.clone()),
                timeline_changed,
            },
            cx,
        );
    }

    pub fn close(&mut self, cx: &mut App) {
        self.commands = None;
        self.reads.clear();
        self.cover = None;
        self.playback = MediaControlService::default();
        self.publish(false, cx);
    }
}
