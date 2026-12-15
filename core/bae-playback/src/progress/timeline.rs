//! Where playback is, as every surface that shows it reads it: bae's own seek
//! bars and clocks, the operating system's media controls and Media3. The fold
//! sends each a line: a position, the moment it was true, and whether the
//! position moves on from there at the play rate. A surface works out the
//! position from the line and the time since that moment, so core sends a new
//! line only when playback leaves the one it sent: a seek, another track or
//! clip, a pause or resume, a new length, the track starting after its pregap,
//! or a position farther from the line than what reported it allows
//! ([`OUTPUT_THRESHOLD_MS`], [`RECEIVER_THRESHOLD_MS`]).

use time::UtcDateTime;

use super::{PlaybackPositions, PlaybackValues, PositionMotion, PreviewState};
use crate::service::PlaybackState;
use bae_track_audio::PreviewTarget;

/// How far a position this device's output reports may be from where its line
/// puts the track before the fold sends a new line: more than a device
/// buffer's jitter, and under a quarter of a pixel on a 500 point seek bar of
/// a five minute track.
pub const OUTPUT_THRESHOLD_MS: u64 = 50;

/// The same for a position a receiver states: its statuses cross the network,
/// with jitter far past [`OUTPUT_THRESHOLD_MS`].
pub const RECEIVER_THRESHOLD_MS: u64 = 1_000;

/// The library track's line and the preview's, as last told.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaybackTimeline {
    /// `None` until the playing track reports a position, and again once
    /// playback moves to another track or stops.
    pub library: Option<TimelinePoint>,
    /// `None` while no preview is loaded.
    pub preview: Option<PreviewTimelinePoint>,
}

/// One track's line: where it was, when it was there, and whether it moves on.
#[derive(Debug, Clone, PartialEq)]
pub struct TimelinePoint {
    pub track_id: String,
    /// Track-relative: negative while the pregap plays.
    pub position_ms: i64,
    /// `None` when the track's length is unknown.
    pub duration_ms: Option<u64>,
    /// The position moves on at the play rate, up to the track's length.
    pub moving: bool,
    /// When the position was `position_ms`, in milliseconds since the Unix
    /// epoch.
    pub at_ms: i64,
    /// How many seeks by the seek bar playback has taken of this track. A
    /// surface that shows a seek before playback takes it waits for a line
    /// with a higher count than the one it saw at the seek.
    pub seeks: u64,
}

/// The preview clip's line, as [`TimelinePoint`] is a track's.
#[derive(Debug, Clone, PartialEq)]
pub struct PreviewTimelinePoint {
    pub target: PreviewTarget,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub moving: bool,
    pub at_ms: i64,
    pub seeks: u64,
}

/// What the fold compares of a line.
trait Line {
    fn position_ms(&self) -> i64;
    fn duration_ms(&self) -> Option<u64>;
    fn moving(&self) -> bool;
    fn at_ms(&self) -> i64;
    /// Whether `other` can be on this line: a difference here is a new line
    /// whatever the positions.
    fn same_line(&self, other: &Self) -> bool;

    /// Whether `next` leaves this line by more than `threshold_ms`.
    fn left_by(&self, next: &Self, threshold_ms: u64) -> bool {
        if !self.same_line(next) {
            return true;
        }
        let elapsed_ms = if self.moving() { (next.at_ms() - self.at_ms()).max(0) } else { 0 };
        let reached = self.position_ms().saturating_add(elapsed_ms);
        // Past the track's length the position holds at the length.
        let expected = match self.duration_ms() {
            Some(duration_ms) => reached.min(i64::try_from(duration_ms).unwrap_or(i64::MAX)),
            None => reached,
        };
        expected.abs_diff(next.position_ms()) > threshold_ms
    }
}

impl Line for TimelinePoint {
    fn position_ms(&self) -> i64 {
        self.position_ms
    }

    fn duration_ms(&self) -> Option<u64> {
        self.duration_ms
    }

    fn moving(&self) -> bool {
        self.moving
    }

    fn at_ms(&self) -> i64 {
        self.at_ms
    }

    fn same_line(&self, other: &Self) -> bool {
        self.track_id == other.track_id
            && self.duration_ms == other.duration_ms
            && self.moving == other.moving
            && self.seeks == other.seeks
            // The track starting after its pregap is a new line: the media
            // controls have no time before the start, and stand there.
            && (self.position_ms < 0) == (other.position_ms < 0)
    }
}

impl Line for PreviewTimelinePoint {
    fn position_ms(&self) -> i64 {
        i64::try_from(self.position_ms).unwrap_or(i64::MAX)
    }

    fn duration_ms(&self) -> Option<u64> {
        Some(self.duration_ms)
    }

    fn moving(&self) -> bool {
        self.moving
    }

    fn at_ms(&self) -> i64 {
        self.at_ms
    }

    fn same_line(&self, other: &Self) -> bool {
        self.target == other.target
            && self.duration_ms == other.duration_ms
            && self.moving == other.moving
            && self.seeks == other.seeks
    }
}

/// How far a position `motion` moves may be from its line.
fn threshold_ms(motion: PositionMotion) -> u64 {
    match motion {
        PositionMotion::Receiver => RECEIVER_THRESHOLD_MS,
        PositionMotion::Output | PositionMotion::Held => OUTPUT_THRESHOLD_MS,
    }
}

/// Take `next` as the line told when it leaves the one in `told`; whether it
/// did.
fn fold_point<Point: Line>(told: &mut Option<Point>, next: Option<(Point, u64)>) -> bool {
    let leaves = match (told.as_ref(), next.as_ref()) {
        (None, None) => false,
        (Some(told), Some((next, threshold_ms))) => told.left_by(next, *threshold_ms),
        (None, Some(_)) | (Some(_), None) => true,
    };
    if leaves {
        *told = next.map(|(point, _)| point);
    }
    leaves
}

/// The timeline the positions and values fold to, told again only as a line
/// changes.
pub(super) struct TimelineFold {
    library: Option<TimelinePoint>,
    preview: Option<PreviewTimelinePoint>,
}

impl TimelineFold {
    pub(super) fn new() -> Self {
        Self { library: None, preview: None }
    }

    /// The timeline after the positions and values read at `now`, or `None`
    /// when neither line changed.
    pub(super) fn next(
        &mut self,
        positions: &PlaybackPositions,
        values: &PlaybackValues,
        now: UtcDateTime,
    ) -> Option<PlaybackTimeline> {
        let at_ms = i64::try_from(now.unix_timestamp_nanos() / 1_000_000)
            .expect("the clock's time fits in milliseconds");
        let library = positions.library.as_ref().map(|position| {
            let moving = position.motion != PositionMotion::Held
                && matches!(
                    &values.state,
                    PlaybackState::Playing { track } if track.track_id == position.track_id
                );
            let point = TimelinePoint {
                track_id: position.track_id.clone(),
                position_ms: position.position_ms,
                duration_ms: position.duration_ms,
                moving,
                at_ms,
                seeks: position.seeks,
            };
            (point, threshold_ms(position.motion))
        });
        let preview = positions.preview.as_ref().map(|preview| {
            let point = PreviewTimelinePoint {
                target: preview.target.clone(),
                position_ms: preview.position_ms,
                duration_ms: preview.duration_ms,
                moving: preview.motion != PositionMotion::Held
                    && matches!(
                        &values.preview,
                        PreviewState::Playing { target, .. } if *target == preview.target
                    ),
                at_ms,
                seeks: preview.seeks,
            };
            (point, threshold_ms(preview.motion))
        });
        let library_changed = fold_point(&mut self.library, library);
        let preview_changed = fold_point(&mut self.preview, preview);
        (library_changed || preview_changed).then(|| PlaybackTimeline {
            library: self.library.clone(),
            preview: self.preview.clone(),
        })
    }
}

#[cfg(test)]
#[path = "timeline_tests.rs"]
mod tests;
