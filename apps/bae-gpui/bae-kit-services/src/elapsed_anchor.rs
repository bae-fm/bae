use std::time::Instant;

use bae_gpui_bae_kit::playback_line::PlaybackLine;

/// A system transport position sampled from the playback timeline.
#[derive(Clone, Copy)]
pub struct ElapsedAnchor {
    position_ms: f64,
    duration_ms: Option<u64>,
    at: Instant,
    advancing: bool,
}

impl ElapsedAnchor {
    pub fn from_line(line: &PlaybackLine, wall_ms: i64, at: Instant) -> Self {
        let position = line.position_at(wall_ms);
        Self {
            position_ms: position.max(0) as f64,
            duration_ms: line.duration_ms,
            at,
            advancing: line.moving && position >= 0,
        }
    }

    pub fn position_ms(self, now: Instant) -> f64 {
        let elapsed = now.saturating_duration_since(self.at).as_secs_f64() * 1000.;
        let reached = self.position_ms + self.rate() * elapsed;
        self.duration_ms.map_or(reached, |duration| reached.min(duration as f64))
    }

    pub fn rate(self) -> f64 {
        if self.advancing {
            1.
        } else {
            0.
        }
    }

    pub fn rebased(self, advancing: bool, now: Instant) -> Self {
        Self { position_ms: self.position_ms(now), at: now, advancing, ..self }
    }
}
