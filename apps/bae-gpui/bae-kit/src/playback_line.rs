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

    /// The position `share` of the way along the track, once its length is known.
    pub fn position_of(&self, share: f64) -> Option<i64> {
        Some((share * self.duration_ms? as f64) as i64)
    }

    pub fn fill_at(&self, now_ms: i64) -> f64 {
        self.fill_sample(now_ms).0
    }

    pub fn fill_sample(&self, now_ms: i64) -> (f64, bool) {
        let Some(length) = self.duration_ms.filter(|length| *length > 0) else {
            return (0., false);
        };
        let position = self.position_at(now_ms);
        let fill = (position as f64 / length as f64).clamp(0., 1.);
        (fill, self.moving && position >= 0 && fill < 1.)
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
