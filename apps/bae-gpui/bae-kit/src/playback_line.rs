use bae_bridge_playback::{BridgePreviewTimelinePoint, BridgeTimelinePoint};
use bae_bridge_shared::BridgePreviewTarget;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaybackSubject {
    Track(String),
    Preview(BridgePreviewTarget),
}

/// The position and rate that core last recorded for a track or preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaybackLine {
    pub subject: PlaybackSubject,
    pub position_ms: i64,
    pub duration_ms: Option<u64>,
    pub moving: bool,
    pub at_ms: i64,
    pub seeks: u64,
}

impl From<BridgeTimelinePoint> for PlaybackLine {
    fn from(point: BridgeTimelinePoint) -> Self {
        Self {
            subject: PlaybackSubject::Track(point.track_id),
            position_ms: point.position_ms,
            duration_ms: point.duration_ms,
            moving: point.moving,
            at_ms: point.at_ms,
            seeks: point.seeks,
        }
    }
}

impl From<BridgePreviewTimelinePoint> for PlaybackLine {
    fn from(point: BridgePreviewTimelinePoint) -> Self {
        Self {
            subject: PlaybackSubject::Preview(point.target),
            position_ms: signed_millis(point.position_ms),
            duration_ms: Some(point.duration_ms),
            moving: point.moving,
            at_ms: point.at_ms,
            seeks: point.seeks,
        }
    }
}

impl PlaybackLine {
    pub fn position_at(&self, now_ms: i64) -> i64 {
        if !self.moving {
            return self.position_ms;
        }
        let elapsed = now_ms.saturating_sub(self.at_ms).max(0);
        let reached = self.position_ms.saturating_add(elapsed);
        self.duration_ms.map_or(reached, |length| reached.min(signed_millis(length)))
    }

    /// When, on the line's clock, a moving line reaches `position_ms`.
    pub fn time_at(&self, position_ms: i64) -> i64 {
        self.at_ms.saturating_add(position_ms.saturating_sub(self.position_ms))
    }

    /// The position `share` of the way along the track, once its length is known.
    pub fn position_of(&self, share: f64) -> Option<i64> {
        Some((share * self.duration_ms? as f64) as i64)
    }

    pub fn fill_at(&self, now_ms: i64) -> f64 {
        let Some(length) = self.duration_ms.filter(|length| *length > 0) else {
            return 0.;
        };
        (self.position_at(now_ms) as f64 / length as f64).clamp(0., 1.)
    }

    /// When, on the line's clock, the fill's edge next leaves the pixel it is on at `now_ms`, on
    /// a track `width` physical pixels wide. `None` while the line stands, and once the edge is
    /// on the track's last pixel.
    pub fn next_pixel_at(&self, now_ms: i64, width: f32) -> Option<i64> {
        let length = self.duration_ms.filter(|length| *length > 0)?;
        let edge = |at| (self.fill_at(at) as f32 * width).round();
        let shown = edge(now_ms);
        if !self.moving || shown >= width.round() {
            return None;
        }
        // The position at which the edge rounds up to the next pixel.
        let position = (f64::from(shown + 0.5) / f64::from(width) * length as f64).ceil() as i64;
        let mut at = self.time_at(position).max(now_ms + 1);
        // The edge rounds an `f32`, which can reach the next pixel a little after that position.
        while edge(at) <= shown {
            at += 1;
        }
        Some(at)
    }
}

fn signed_millis(millis: u64) -> i64 {
    i64::try_from(millis).unwrap_or(i64::MAX)
}

/// A seek bar shows its own dropped position until core acknowledges the seek.
pub struct SeekDrop {
    subject: PlaybackSubject,
    pub share: f64,
    pub position_ms: i64,
    taken_at: u64,
}

impl SeekDrop {
    pub fn new(share: f64, line: &PlaybackLine, earlier: Option<&Self>) -> Option<Self> {
        let share = share.clamp(0., 1.);
        let position_ms = line.position_of(share)?;
        let last = earlier
            .filter(|drop| drop.subject == line.subject)
            .map_or(line.seeks, |drop| line.seeks.max(drop.taken_at));
        Some(Self {
            subject: line.subject.clone(),
            share,
            position_ms,
            taken_at: last.saturating_add(1),
        })
    }

    pub fn holds_over(&self, line: &PlaybackLine) -> bool {
        self.subject == line.subject && line.seeks < self.taken_at
    }
}
