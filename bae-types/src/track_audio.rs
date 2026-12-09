//! A track's stored audio as its stored rows and readers see it: the role of
//! a segment, where it sits in its file, and the frames a scrub starts at.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DbAudioSegmentRole {
    AudioPregap,
    Main,
}

impl DbAudioSegmentRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AudioPregap => "audio_pregap",
            Self::Main => "main",
        }
    }

    pub fn from_db_value(value: &str) -> Option<Self> {
        match value {
            "audio_pregap" => Some(Self::AudioPregap),
            "main" => Some(Self::Main),
            _ => None,
        }
    }
}

/// Where a segment begins and ends inside its backing file, in samples and in
/// bytes — the one declaration of the window every layer above the row carries
/// (resolved, prepared-for-playback, decode params). `end_sample`/`end_byte`
/// `None` = to end of file; `start_byte` `None` = byte 0 / no recorded landing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentSpan {
    /// First sample of the segment within its backing file.
    pub start_sample: u64,
    /// One past the segment's last sample within its backing file.
    pub end_sample: Option<u64>,
    /// Byte the segment begins at within its backing file (the demuxer's
    /// recorded seek landing).
    pub start_byte: Option<u64>,
    /// One past the segment's last byte within its backing file.
    pub end_byte: Option<u64>,
}

impl SegmentSpan {
    /// The whole backing file: start at sample 0, run to EOF.
    pub fn whole_file() -> Self {
        Self { start_sample: 0, end_sample: None, start_byte: None, end_byte: None }
    }
}

/// A frame in a segment's file that a scrub can start its decode at: the
/// frame's first sample and the byte the frame begins at, both within the
/// file, and the first sample a decode from it plays as a decode from the
/// stream's start does. A FLAC frame stands alone, so that is its own first
/// sample. An MP3 frame's audio depends on the frames before it (the bit
/// reservoir, and the overlap with the frame before), so a decode from it
/// plays exactly only some frames on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrubPoint {
    pub sample: u64,
    pub byte: u64,
    pub exact_from: u64,
}

/// The frames a scrub can start its decode at in one segment's file, in
/// sample order. Import stores them for a FLAC whose seektable is missing or
/// sparser than their spacing and for every MP3; a scrub in any other file
/// seeks by sample through the demuxer's own index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScrubPoints(Vec<ScrubPoint>);

impl ScrubPoints {
    /// The points, in sample order. A later frame plays exactly no earlier
    /// than an earlier one, so that is also their order by `exact_from`.
    pub fn new(mut points: Vec<ScrubPoint>) -> Self {
        points.sort_by_key(|point| point.sample);
        Self(points)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn as_slice(&self) -> &[ScrubPoint] {
        &self.0
    }

    /// The last point a decode from which plays `sample` exactly: where a
    /// scrub to `sample` starts, then decodes forward to it.
    pub fn at_or_before(&self, sample: u64) -> Option<ScrubPoint> {
        let after = self.0.partition_point(|point| point.exact_from <= sample);
        after.checked_sub(1).map(|index| self.0[index])
    }
}

#[cfg(test)]
#[path = "track_audio_tests.rs"]
mod tests;
