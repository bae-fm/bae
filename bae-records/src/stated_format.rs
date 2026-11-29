//! What a track's audio format row stores of the format a file states: its
//! sample rate and channel count, each a count above zero, and its bit depth,
//! none for lossy audio and else 1 to [`MAX_BIT_DEPTH`] bits. One rule serves
//! every write of a format row and every read of one.

use crate::{DbAudioFormat, DbAudioSegment, DbAudioSegmentRole, SegmentSpan};
use bae_types::audio_format::AudioFormat;
use bae_util::content_type::ContentType;
use std::num::NonZeroU32;

/// The most bits per sample a track's audio format row stores.
pub const MAX_BIT_DEPTH: u32 = 32;

/// Why a file's stated format is none a track's audio format row stores.
/// Each reads as what the file states, after the file's name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UnstorableFormat {
    #[error("states {quantity} {raw}")]
    Count { quantity: &'static str, raw: i64 },
    #[error("states a {raw}-bit depth; bae stores 1 to {MAX_BIT_DEPTH} bits")]
    BitDepth { raw: i64 },
}

/// A stated sample rate or channel count (`quantity`) as a format row stores
/// it: above zero and within a `u32`.
pub fn stored_count(quantity: &'static str, raw: i64) -> Result<NonZeroU32, UnstorableFormat> {
    u32::try_from(raw)
        .ok()
        .and_then(NonZeroU32::new)
        .ok_or(UnstorableFormat::Count { quantity, raw })
}

/// A stated bit depth as a format row stores it: none for lossy audio, else
/// 1 to [`MAX_BIT_DEPTH`].
pub fn stored_bit_depth(raw: Option<i64>) -> Result<Option<NonZeroU32>, UnstorableFormat> {
    raw.map(|raw| {
        u32::try_from(raw)
            .ok()
            .filter(|bits| (1..=MAX_BIT_DEPTH).contains(bits))
            .and_then(NonZeroU32::new)
            .ok_or(UnstorableFormat::BitDepth { raw })
    })
    .transpose()
}

/// The rows of the track `track_id` playing the file `file_id` whole, a file
/// of `content_type` stating `format`: the track's audio format, and its one
/// segment, the whole file.
pub fn whole_file_track_audio(
    track_id: &str,
    file_id: &str,
    content_type: ContentType,
    format: &AudioFormat,
    ids: &dyn coven::IdSource,
    now: time::UtcDateTime,
) -> Result<(DbAudioFormat, DbAudioSegment), UnstorableFormat> {
    let audio_format = DbAudioFormat::new(
        track_id,
        content_type,
        stored_count("sample rate", format.sample_rate_hz)?,
        stored_bit_depth(format.bits_per_sample)?,
        stored_count("channel count", format.channels)?,
        ids.new_id().to_string(),
        now,
    );
    let span = SegmentSpan::whole_file();
    let segment = DbAudioSegment {
        id: ids.new_id().to_string(),
        audio_format_id: audio_format.id.clone(),
        segment_index: 0,
        role: DbAudioSegmentRole::Main,
        file_id: file_id.to_string(),
        start_sample: span.start_sample,
        end_sample: span.end_sample,
        start_byte: span.start_byte,
        end_byte: span.end_byte,
        created_at: now,
    };
    Ok((audio_format, segment))
}

#[cfg(test)]
#[path = "stated_format_tests.rs"]
mod tests;
