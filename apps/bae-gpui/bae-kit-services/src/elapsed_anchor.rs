use bae_gpui_bae_kit::playback_line::PlaybackLine;

/// A system transport position sampled from the playback timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElapsedAnchor {
    pub position_ms: i64,
    at_ms: i64,
    pub moving: bool,
}

impl ElapsedAnchor {
    pub(crate) fn from_line(
        line: &PlaybackLine,
        now_ms: i64,
        duration_ms: Option<u64>,
        playing: bool,
    ) -> Self {
        let moving = playing && Self::line_moves(line);
        let reached = if moving { line.position_at(now_ms) } else { line.position_ms };
        Self { position_ms: clamp_position(reached, duration_ms), at_ms: now_ms, moving }
    }

    pub(crate) fn line_moves(line: &PlaybackLine) -> bool {
        line.moving && line.position_ms >= 0
    }

    pub(crate) fn position_at(self, now_ms: i64, duration_ms: Option<u64>) -> i64 {
        let elapsed = if self.moving { now_ms.saturating_sub(self.at_ms).max(0) } else { 0 };
        clamp_position(self.position_ms.saturating_add(elapsed), duration_ms)
    }

    pub(crate) fn rebased(self, now_ms: i64, duration_ms: Option<u64>, moving: bool) -> Self {
        Self { position_ms: self.position_at(now_ms, duration_ms), at_ms: now_ms, moving }
    }
}

fn clamp_position(position_ms: i64, duration_ms: Option<u64>) -> i64 {
    let limit = duration_ms.and_then(|ms| i64::try_from(ms).ok()).unwrap_or(i64::MAX);
    position_ms.clamp(0, limit)
}
