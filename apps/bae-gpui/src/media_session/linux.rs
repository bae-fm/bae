use std::{
    io,
    path::{Path, PathBuf},
    sync::{Arc, RwLock},
};

use bae_gpui_bae_kit::line_clock::line_now_ms;
use bae_gpui_bae_kit_services::media_session::{
    MediaCommand, MediaError, MediaEvent, MediaPlayback,
};
use gpui::{AnyWindowHandle, App, RenderImage, Task};
use mpris_server::{
    zbus::fdo, LoopStatus, Metadata, PlaybackStatus, PlayerInterface, Property, RootInterface,
    Server, Signal, Time, TrackId,
};
use tempfile::NamedTempFile;
use url::Url;

use super::{encode_cover, report_async, DesktopMedia, DesktopPublication, DesktopTrack, Edition};

#[cfg(test)]
mod tests;

pub(crate) struct DesktopSession {
    publish: async_channel::Sender<DesktopPublication>,
    work: Task<()>,
}

impl DesktopSession {
    pub(super) fn open(
        media: &DesktopMedia,
        _: AnyWindowHandle,
        events: async_channel::Sender<MediaEvent>,
        cx: &mut App,
    ) -> Self {
        let (publish, read) = async_channel::unbounded();
        let edition = media.edition;
        let cover_directory = media.cover_directory.clone();
        let work = cx.background_executor().spawn(async move {
            if let Err(error) = serve(edition, cover_directory, read, events.clone()).await {
                report_async(&events, error);
            }
        });
        Self { publish, work }
    }

    pub(super) fn publisher(&self) -> impl Fn(DesktopPublication, &mut App) + 'static {
        let publish = self.publish.clone();
        move |publication, _| {
            // The bus worker reports registration errors before ending its receiver.
            drop(publish.try_send(publication));
        }
    }

    /// The task ends once another session can take the system's controls.
    pub(crate) fn close(self) -> Task<()> {
        self.publish.close();
        self.work
    }
}

struct Player {
    edition: Edition,
    events: async_channel::Sender<MediaEvent>,
    state: RwLock<Published>,
}

#[derive(Default)]
struct Published {
    playback: Option<MediaPlayback>,
    metadata: Metadata,
}

impl Published {
    fn status(&self) -> PlaybackStatus {
        match &self.playback {
            Some(playback) if playback.position.is_some_and(|position| position.moving) => {
                PlaybackStatus::Playing
            }
            Some(_) => PlaybackStatus::Paused,
            None => PlaybackStatus::Stopped,
        }
    }

    fn position(&self) -> Time {
        // MPRIS has no unknown position, so the start stands until core tells a line.
        let position_ms = self
            .playback
            .as_ref()
            .and_then(|playback| playback.position_at(line_now_ms()))
            .unwrap_or(0);
        Time::from_micros(position_ms.saturating_mul(1_000))
    }

    fn has_next(&self) -> bool {
        self.playback.as_ref().is_some_and(|playback| playback.has_next)
    }

    fn has_previous(&self) -> bool {
        self.playback.as_ref().is_some_and(|playback| playback.has_previous)
    }

    fn can_seek(&self) -> bool {
        self.playback.as_ref().is_some_and(|playback| playback.duration_ms.is_some())
    }

    fn changes(&self, previous: &Self) -> Vec<Property> {
        let mut changes = Vec::new();
        if self.status() != previous.status() {
            changes.push(Property::PlaybackStatus(self.status()));
        }
        if self.metadata != previous.metadata {
            changes.push(Property::Metadata(self.metadata.clone()));
        }
        if self.has_next() != previous.has_next() {
            changes.push(Property::CanGoNext(self.has_next()));
        }
        if self.has_previous() != previous.has_previous() {
            changes.push(Property::CanGoPrevious(self.has_previous()));
        }
        if self.playback.is_some() != previous.playback.is_some() {
            changes.push(Property::CanPlay(self.playback.is_some()));
            changes.push(Property::CanPause(self.playback.is_some()));
        }
        if self.can_seek() != previous.can_seek() {
            changes.push(Property::CanSeek(self.can_seek()));
        }
        changes
    }
}

async fn serve(
    edition: Edition,
    cover_directory: PathBuf,
    read: async_channel::Receiver<DesktopPublication>,
    events: async_channel::Sender<MediaEvent>,
) -> Result<(), MediaError> {
    let server = Server::new(
        edition.name(),
        Player { edition, events: events.clone(), state: RwLock::default() },
    )
    .await?;
    let mut cover = None::<Cover>;
    loop {
        if read.is_closed() {
            break;
        }
        let Ok(next) = read.recv().await else { break };
        let image = next.artwork.as_ref();
        let cover_changed = match (&cover, image) {
            (Some(cover), Some(image)) => !Arc::ptr_eq(&cover.image, image),
            (None, None) => false,
            _ => true,
        };
        let old_cover = if cover_changed {
            let old = cover.take();
            if let Some(image) = image {
                match Cover::write(image.clone(), &cover_directory) {
                    Ok(next) => cover = Some(next),
                    Err(error) => report_async(&events, error),
                }
            }
            old
        } else {
            None
        };
        let timeline_changed = next.timeline_changed;
        let (changes, position) = server.imp().replace(next, cover.as_ref())?;
        if !changes.is_empty() {
            server.properties_changed(changes).await?;
        }
        if timeline_changed {
            server.emit(Signal::Seeked { position }).await?;
        }
        drop(old_cover);
    }
    server.release_bus_name().await?;
    Ok(())
}

struct Cover {
    image: Arc<RenderImage>,
    _file: NamedTempFile,
    uri: Url,
}

impl Cover {
    #[expect(
        clippy::disallowed_methods,
        reason = "the desktop reads this temporary cover outside the library"
    )]
    fn write(image: Arc<RenderImage>, directory: &Path) -> Result<Self, MediaError> {
        let mut file =
            tempfile::Builder::new().prefix("bae-cover-").suffix(".png").tempfile_in(directory)?;
        encode_cover(&image, &mut file)?;
        let uri = Url::from_file_path(file.path()).map_err(|()| {
            io::Error::other(format!(
                "The runtime path cannot be published: {}",
                file.path().display()
            ))
        })?;
        Ok(Self { image, _file: file, uri })
    }

    fn uri(&self) -> &str {
        self.uri.as_str()
    }
}

/// The object path of a play, made from the edition's app ID. A path takes no `-`.
fn track_id(edition: Edition, occurrence: u64) -> Result<TrackId, mpris_server::zbus::Error> {
    let app = edition.app_id().replace('.', "/").replace('-', "_");
    TrackId::try_from(format!("/{app}/track/{occurrence}"))
}

fn metadata(
    edition: Edition,
    next: &DesktopPublication,
    cover: Option<&Cover>,
) -> Result<Metadata, MediaError> {
    let Some(DesktopTrack { playback, title, artist }) = &next.track else {
        return Ok(Metadata::new());
    };
    let mut metadata =
        Metadata::builder().trackid(track_id(edition, playback.occurrence)?).title(title.clone());
    if let Some(artist) = artist {
        metadata = metadata.artist([artist.clone()]);
    }
    if let Some(album) = playback.metadata.album() {
        metadata = metadata.album(album);
    }
    if let Some(length) = playback.duration_ms {
        let micros = i64::try_from(length).unwrap_or(i64::MAX).saturating_mul(1_000);
        metadata = metadata.length(Time::from_micros(micros));
    }
    if let Some(cover) = cover {
        metadata = metadata.art_url(cover.uri());
    }
    Ok(metadata.build())
}

impl Player {
    fn replace(
        &self,
        next: DesktopPublication,
        cover: Option<&Cover>,
    ) -> Result<(Vec<Property>, Time), MediaError> {
        let metadata = metadata(self.edition, &next, cover)?;
        let published = Published { playback: next.track.map(|track| track.playback), metadata };
        let mut state = self.state.write().unwrap();
        let changes = published.changes(&state);
        let position = published.position();
        *state = published;
        Ok((changes, position))
    }

    fn send(&self, event: MediaEvent) -> fdo::Result<()> {
        self.events.try_send(event).map_err(|error| {
            fdo::Error::Failed(format!("The media session could not accept the command: {error}"))
        })
    }

    fn command(&self, command: MediaCommand, target: Option<TrackId>) -> fdo::Result<()> {
        let state = self.state.read().unwrap();
        let Some(playback) = &state.playback else {
            return Err(fdo::Error::Failed("bae has no active playback".into()));
        };
        if let Some(target) = target {
            if state.metadata.trackid() != Some(target) {
                return Err(fdo::Error::InvalidArgs("The track changed".into()));
            }
        }
        let enabled = match command {
            MediaCommand::Next => state.has_next(),
            MediaCommand::Previous => state.has_previous(),
            MediaCommand::SeekToMicros(_) | MediaCommand::SeekByMicros(_) => state.can_seek(),
            _ => true,
        };
        if !enabled {
            return Err(unsupported());
        }
        self.send(MediaEvent::Transport {
            occurrence: playback.occurrence,
            command,
            valid: Box::new(|| true),
        })
    }
}

fn unsupported() -> fdo::Error {
    fdo::Error::NotSupported("bae does not offer this control".into())
}

impl RootInterface for Player {
    async fn raise(&self) -> fdo::Result<()> {
        self.send(MediaEvent::Raise)
    }
    async fn quit(&self) -> fdo::Result<()> {
        Err(unsupported())
    }
    async fn can_quit(&self) -> fdo::Result<bool> {
        Ok(false)
    }
    async fn fullscreen(&self) -> fdo::Result<bool> {
        Ok(false)
    }
    async fn set_fullscreen(&self, _: bool) -> mpris_server::zbus::Result<()> {
        Err(unsupported().into())
    }
    async fn can_set_fullscreen(&self) -> fdo::Result<bool> {
        Ok(false)
    }
    async fn can_raise(&self) -> fdo::Result<bool> {
        Ok(true)
    }
    async fn has_track_list(&self) -> fdo::Result<bool> {
        Ok(false)
    }
    async fn identity(&self) -> fdo::Result<String> {
        Ok(self.edition.name().into())
    }
    async fn desktop_entry(&self) -> fdo::Result<String> {
        Ok(self.edition.app_id().into())
    }
    async fn supported_uri_schemes(&self) -> fdo::Result<Vec<String>> {
        Ok(Vec::new())
    }
    async fn supported_mime_types(&self) -> fdo::Result<Vec<String>> {
        Ok(Vec::new())
    }
}

impl PlayerInterface for Player {
    async fn next(&self) -> fdo::Result<()> {
        self.command(MediaCommand::Next, None)
    }
    async fn previous(&self) -> fdo::Result<()> {
        self.command(MediaCommand::Previous, None)
    }
    async fn pause(&self) -> fdo::Result<()> {
        self.command(MediaCommand::Pause, None)
    }
    async fn play_pause(&self) -> fdo::Result<()> {
        self.command(MediaCommand::Toggle, None)
    }
    async fn stop(&self) -> fdo::Result<()> {
        Err(unsupported())
    }
    async fn play(&self) -> fdo::Result<()> {
        self.command(MediaCommand::Play, None)
    }
    async fn seek(&self, offset: Time) -> fdo::Result<()> {
        self.command(MediaCommand::SeekByMicros(offset.as_micros()), None)
    }

    async fn set_position(&self, target: TrackId, position: Time) -> fdo::Result<()> {
        self.command(MediaCommand::SeekToMicros(position.as_micros()), Some(target))
    }

    async fn open_uri(&self, _: String) -> fdo::Result<()> {
        Err(unsupported())
    }
    async fn playback_status(&self) -> fdo::Result<PlaybackStatus> {
        Ok(self.state.read().unwrap().status())
    }
    async fn loop_status(&self) -> fdo::Result<LoopStatus> {
        Ok(LoopStatus::None)
    }
    async fn set_loop_status(&self, _: LoopStatus) -> mpris_server::zbus::Result<()> {
        Err(unsupported().into())
    }
    async fn rate(&self) -> fdo::Result<f64> {
        Ok(1.)
    }
    async fn set_rate(&self, _: f64) -> mpris_server::zbus::Result<()> {
        Err(unsupported().into())
    }
    async fn shuffle(&self) -> fdo::Result<bool> {
        Ok(false)
    }
    async fn set_shuffle(&self, _: bool) -> mpris_server::zbus::Result<()> {
        Err(unsupported().into())
    }
    async fn metadata(&self) -> fdo::Result<Metadata> {
        Ok(self.state.read().unwrap().metadata.clone())
    }
    async fn volume(&self) -> fdo::Result<f64> {
        Ok(1.)
    }
    async fn set_volume(&self, _: f64) -> mpris_server::zbus::Result<()> {
        Err(unsupported().into())
    }
    async fn position(&self) -> fdo::Result<Time> {
        Ok(self.state.read().unwrap().position())
    }
    async fn minimum_rate(&self) -> fdo::Result<f64> {
        Ok(1.)
    }
    async fn maximum_rate(&self) -> fdo::Result<f64> {
        Ok(1.)
    }
    async fn can_go_next(&self) -> fdo::Result<bool> {
        Ok(self.state.read().unwrap().has_next())
    }
    async fn can_go_previous(&self) -> fdo::Result<bool> {
        Ok(self.state.read().unwrap().has_previous())
    }
    async fn can_play(&self) -> fdo::Result<bool> {
        Ok(self.state.read().unwrap().playback.is_some())
    }
    async fn can_pause(&self) -> fdo::Result<bool> {
        Ok(self.state.read().unwrap().playback.is_some())
    }
    async fn can_seek(&self) -> fdo::Result<bool> {
        Ok(self.state.read().unwrap().can_seek())
    }
    async fn can_control(&self) -> fdo::Result<bool> {
        Ok(true)
    }
}
