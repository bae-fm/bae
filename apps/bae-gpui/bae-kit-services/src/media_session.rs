mod follow;

pub use follow::{MediaError, MediaEvent, MediaPublication, MediaSession};

use std::{cell::Cell, rc::Rc};

use bae_bridge_playback::{
    BridgeLoadingTrack, BridgeMediaControlPlayback, BridgeNowPlayingDisplay,
    BridgePlaybackValueState, BridgeQueueStatus,
};
use bae_bridge_shared::{BridgeCreditLine, BridgeImageRef};
use bae_gpui_bae_kit::playback_line::{PlaybackLine, PlaybackSubject};

use crate::{ElapsedAnchor, Playback, PreviewAudio};

/// Allocates track paths across library sessions in one player process.
#[derive(Clone, Default)]
pub struct MediaOccurrences(Rc<Cell<u64>>);

impl MediaOccurrences {
    fn take(&self) -> u64 {
        let next = self.0.get() + 1;
        self.0.set(next);
        next
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaMetadata {
    /// A missing title means the library removed the playing track.
    pub title: Option<String>,
    pub artist: Option<BridgeCreditLine>,
    pub album: Option<String>,
    pub cover: Option<BridgeImageRef>,
}

impl From<BridgeNowPlayingDisplay> for MediaMetadata {
    fn from(display: BridgeNowPlayingDisplay) -> Self {
        match display {
            BridgeNowPlayingDisplay::Library { track } => Self {
                title: Some(track.display.title),
                artist: Some(track.display.artist_line),
                album: Some(track.display.album_title),
                cover: track.display.cover_image,
            },
            BridgeNowPlayingDisplay::Removed => {
                Self { title: None, artist: None, album: None, cover: None }
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaPlayback {
    pub occurrence: u64,
    pub metadata: MediaMetadata,
    pub duration_ms: Option<u64>,
    pub position: Option<ElapsedAnchor>,
    pub has_next: bool,
    pub has_previous: bool,
}

impl MediaPlayback {
    pub fn position_at(&self, now_ms: i64) -> i64 {
        self.position.map_or(0, |position| position.position_at(now_ms, self.duration_ms))
    }
}

#[derive(Debug, Clone, Copy)]
pub enum MediaCommand {
    Play,
    Pause,
    Toggle,
    Next,
    Previous,
    SeekToMicros(i64),
    SeekByMicros(i64),
}

#[derive(Default)]
pub struct MediaControlService {
    occurrences: MediaOccurrences,
    active: Option<ActivePlayback>,
    track_line: Option<PlaybackLine>,
    preview_line: Option<PlaybackLine>,
    has_next: bool,
    has_previous: bool,
}

struct ActivePlayback {
    subject: PlaybackSubject,
    phase: Phase,
    line: Option<PlaybackLine>,
    preview_stop_sent: bool,
    published: MediaPlayback,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Loading,
    Playing,
    Paused,
}

impl MediaControlService {
    pub fn new(occurrences: MediaOccurrences) -> Self {
        Self { occurrences, ..Self::default() }
    }

    pub fn current(&self) -> Option<&MediaPlayback> {
        self.active.as_ref().map(|active| &active.published)
    }

    /// Returns whether the system should receive a new publication.
    pub fn apply_media(&mut self, media: BridgeMediaControlPlayback, now_ms: i64) -> bool {
        let Some((subject, phase, metadata, duration)) = media_values(media) else {
            if let Some(active) = self.active.take() {
                self.discard_line_for(&active.subject);
                return true;
            }
            return false;
        };

        let previous = self.active.take();
        let current = match previous {
            Some(mut active)
                if active.subject == subject
                    && (phase != Phase::Loading || active.phase == Phase::Loading) =>
            {
                let before = active.published.clone();
                active.published.metadata = metadata;
                active.published.duration_ms =
                    duration_for(&subject, duration, active.line.as_ref());
                if active.phase != phase {
                    active.published.position = active.published.position.map(|position| {
                        position.rebased(
                            now_ms,
                            before.duration_ms,
                            phase == Phase::Playing
                                && active.line.as_ref().is_some_and(ElapsedAnchor::line_moves),
                        )
                    });
                    active.phase = phase;
                }
                let changed = active.published != before;
                self.active = Some(active);
                return changed;
            }
            Some(active) if active.subject == subject => {
                self.discard_line_for(&active.subject);
                None
            }
            _ => self.matching_line(&subject),
        };

        let duration_ms = duration_for(&subject, duration, current.as_ref());
        let position = current.as_ref().map(|line| {
            ElapsedAnchor::from_line(line, now_ms, duration_ms, phase == Phase::Playing)
        });
        self.active = Some(ActivePlayback {
            subject,
            phase,
            line: current,
            preview_stop_sent: false,
            published: MediaPlayback {
                occurrence: self.occurrences.take(),
                metadata,
                duration_ms,
                position,
                has_next: self.has_next,
                has_previous: self.has_previous,
            },
        });
        true
    }

    pub fn apply_timeline(
        &mut self,
        track_line: Option<PlaybackLine>,
        preview_line: Option<PlaybackLine>,
        now_ms: i64,
    ) -> bool {
        self.track_line = track_line;
        self.preview_line = preview_line;
        let Some(subject) = self.active.as_ref().map(|active| &active.subject) else {
            return false;
        };
        let Some(line) = self.matching_line(subject) else {
            return false;
        };
        let active = self.active.as_mut().expect("the media subject is active");
        if active.line.as_ref() == Some(&line) {
            return false;
        }
        let published = &mut active.published;
        published.duration_ms = duration_for(&active.subject, published.duration_ms, Some(&line));
        published.position = Some(ElapsedAnchor::from_line(
            &line,
            now_ms,
            published.duration_ms,
            active.phase == Phase::Playing,
        ));
        active.line = Some(line);
        true
    }

    pub fn apply_queue(&mut self, queue: &BridgeQueueStatus) -> bool {
        if (self.has_next, self.has_previous) == (queue.has_next, queue.has_previous) {
            return false;
        }
        self.has_next = queue.has_next;
        self.has_previous = queue.has_previous;
        if let Some(active) = &mut self.active {
            active.published.has_next = self.has_next;
            active.published.has_previous = self.has_previous;
            return true;
        }
        false
    }

    pub fn command(
        &mut self,
        occurrence: u64,
        command: MediaCommand,
        playback: &impl Playback,
        preview_audio: &impl PreviewAudio,
        now_ms: i64,
    ) {
        let Some(active) =
            self.active.as_mut().filter(|active| active.published.occurrence == occurrence)
        else {
            return;
        };
        let preview = matches!(active.subject, PlaybackSubject::Preview(_));
        match command {
            MediaCommand::Play | MediaCommand::Pause | MediaCommand::Toggle => {
                let paused = match command {
                    MediaCommand::Play => false,
                    MediaCommand::Pause => true,
                    _ => active.phase != Phase::Paused,
                };
                if preview {
                    preview_audio.preview_set_paused(paused);
                } else if paused {
                    playback.pause();
                } else {
                    playback.resume();
                }
            }
            MediaCommand::Next | MediaCommand::Previous => {
                let next = matches!(command, MediaCommand::Next);
                if (next && !active.published.has_next) || (!next && !active.published.has_previous)
                {
                    return;
                }
                if preview {
                    if !active.preview_stop_sent {
                        preview_audio.preview_stop();
                        active.preview_stop_sent = true;
                    }
                } else if next {
                    playback.next_track();
                } else {
                    playback.previous_track();
                }
            }
            MediaCommand::SeekToMicros(micros) | MediaCommand::SeekByMicros(micros) => {
                let Some(duration) = active.published.duration_ms.filter(|duration| *duration > 0)
                else {
                    return;
                };
                let micros = if matches!(command, MediaCommand::SeekByMicros(_)) {
                    active
                        .published
                        .position_at(now_ms)
                        .saturating_mul(1_000)
                        .saturating_add(micros)
                } else {
                    micros
                };
                let ratio = (micros as f64 / (duration as f64 * 1_000.)).clamp(0., 1.);
                if preview {
                    preview_audio.preview_seek_by_ratio(ratio);
                } else {
                    playback.seek_by_ratio(ratio);
                }
            }
        }
    }

    fn matching_line(&self, subject: &PlaybackSubject) -> Option<PlaybackLine> {
        let line = match subject {
            PlaybackSubject::Track(_) => &self.track_line,
            PlaybackSubject::Preview(_) => &self.preview_line,
        };
        line.as_ref().filter(|line| &line.subject == subject).cloned()
    }

    fn discard_line_for(&mut self, subject: &PlaybackSubject) {
        if self.matching_line(subject).is_some() {
            match subject {
                PlaybackSubject::Track(_) => self.track_line = None,
                PlaybackSubject::Preview(_) => self.preview_line = None,
            }
        }
    }
}

fn media_values(
    media: BridgeMediaControlPlayback,
) -> Option<(PlaybackSubject, Phase, MediaMetadata, Option<u64>)> {
    let (track, phase) = match media {
        BridgeMediaControlPlayback::Preview { target, duration_ms, is_playing } => {
            let metadata = MediaMetadata {
                title: Some(target.name.clone()),
                artist: None,
                album: None,
                cover: None,
            };
            let phase = if is_playing { Phase::Playing } else { Phase::Paused };
            return Some((PlaybackSubject::Preview(target), phase, metadata, Some(duration_ms)));
        }
        BridgeMediaControlPlayback::Library { state } => match state {
            BridgePlaybackValueState::Stopped => return None,
            BridgePlaybackValueState::Loading { track, .. } => match track {
                BridgeLoadingTrack::Unprepared { track_id, display } => {
                    return Some((
                        PlaybackSubject::Track(track_id),
                        Phase::Loading,
                        display.into(),
                        None,
                    ));
                }
                BridgeLoadingTrack::Prepared { track } => (track, Phase::Loading),
            },
            BridgePlaybackValueState::Playing { track } => (track, Phase::Playing),
            BridgePlaybackValueState::Paused { track, .. } => (track, Phase::Paused),
        },
    };
    Some((
        PlaybackSubject::Track(track.track.track_id),
        phase,
        track.display.into(),
        track.track.duration_ms,
    ))
}

fn duration_for(
    subject: &PlaybackSubject,
    duration: Option<u64>,
    line: Option<&PlaybackLine>,
) -> Option<u64> {
    match (subject, line) {
        (PlaybackSubject::Track(_), Some(line)) => line.duration_ms,
        _ => duration,
    }
    .filter(|duration| *duration > 0)
}
