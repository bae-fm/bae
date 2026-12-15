//! How a decode reads a track's stream: its segments in play order, each
//! through the buffer its bytes stream through, from a position in the
//! stream, the pregap included or not.
//!
//! Where a decode inside one of the segments starts reading its file: an
//! MP3's frames state no position and lean on the frames before them, so
//! neither a byte jump nor a sample seek puts out its own samples: any start,
//! a track's first included, decodes from the last stored point that plays
//! the target exactly, or, before the first such point, from the stream's
//! start.
//!
//! Any other seek into a segment with stored scrub points (a FLAC the demuxer
//! can only binary-search) jumps by byte to the last one at or before its
//! target; any other start reads from what the segment's span records
//! ([`SegmentStart::Span`]).

use crate::{SegmentDecodeParams, SegmentStart, StreamDecodeParams};
use bae_audio::sparse_buffer::SharedSparseBuffer;
use bae_types::resolved_track_audio::ResolvedTrackAudio;
use bae_types::track_audio::{DbAudioSegmentRole, ScrubPoints};
use bae_util::content_type::ContentType;
use tracing::warn;

/// `resolved`'s stream decoded once from its first sample, as playback decodes
/// the track from its start: the silence a CUE `PREGAP` generates, then each
/// segment, pregap included, starting where playback starts it (an MP3 from
/// the stream's start or a stored scrub point). Each segment reads through
/// the buffer `buffer_of` gives it.
pub fn track_stream_decode(
    resolved: &ResolvedTrackAudio,
    mut buffer_of: impl FnMut(
        &bae_types::resolved_track_audio::ResolvedTrackAudioSegment,
    ) -> SharedSparseBuffer,
) -> StreamDecodeParams {
    let segments: Vec<PreparedAudioSegment> = resolved
        .segments
        .iter()
        .map(|segment| PreparedAudioSegment::of(segment, buffer_of(segment)))
        .collect();
    stream_decode(&segments, &resolved.content_type, resolved.generated_pregap_frames(), 0, true)
}

/// Decoder windows for a track's stream from `offset` samples in, over its
/// `segments` of a `content_type` file, after `generated_pregap_frames` of
/// silence a CUE `PREGAP` generates. Without `include_pregap` the silence and
/// the stored pregap segment are left out, and `offset` counts from INDEX 01.
pub fn stream_decode(
    segments: &[PreparedAudioSegment],
    content_type: &bae_util::content_type::ContentType,
    generated_pregap_frames: u64,
    offset: u64,
    include_pregap: bool,
) -> StreamDecodeParams {
    let mut remaining_offset = offset;
    let leading_silence_frames =
        if include_pregap { generated_pregap_frames.saturating_sub(offset) } else { 0 };
    if include_pregap {
        remaining_offset = remaining_offset.saturating_sub(generated_pregap_frames);
    }

    let mut windows = Vec::new();
    for segment in segments {
        if !include_pregap && segment.role == DbAudioSegmentRole::AudioPregap {
            continue;
        }
        let segment_len =
            segment.span.end_sample.map(|end| end.saturating_sub(segment.span.start_sample));
        if let Some(len) = segment_len {
            if remaining_offset >= len {
                remaining_offset -= len;
                continue;
            }
        }
        windows.push(segment.decode_params(remaining_offset, content_type));
        remaining_offset = 0;
    }

    StreamDecodeParams::new(
        windows,
        bae_audio::byte_jump_keeps_place(content_type),
        leading_silence_frames,
        0,
    )
}

/// One of a track's segments, its bytes read through the buffer a decode of
/// it reads.
#[derive(Clone)]
pub struct PreparedAudioSegment {
    pub role: DbAudioSegmentRole,
    pub file_id: String,
    buffer: SharedSparseBuffer,
    /// Where this segment sits inside its backing file, in samples and bytes.
    pub span: bae_types::track_audio::SegmentSpan,
    /// The frames a decode inside this segment starts at.
    pub scrub_points: bae_types::track_audio::ScrubPoints,
}

impl PreparedAudioSegment {
    /// A segment of `role` in the file `file_id`, at `span` of it, its
    /// bytes read through `buffer`.
    pub fn new(
        role: DbAudioSegmentRole,
        file_id: String,
        buffer: SharedSparseBuffer,
        span: bae_types::track_audio::SegmentSpan,
        scrub_points: bae_types::track_audio::ScrubPoints,
    ) -> Self {
        Self { role, file_id, buffer, span, scrub_points }
    }

    /// The buffer the segment's bytes are read through.
    pub fn buffer(&self) -> &SharedSparseBuffer {
        &self.buffer
    }

    /// `segment`, its bytes read through `buffer`.
    pub fn of(
        segment: &bae_types::resolved_track_audio::ResolvedTrackAudioSegment,
        buffer: SharedSparseBuffer,
    ) -> Self {
        Self::new(
            segment.role.clone(),
            segment.file_id.clone(),
            buffer,
            segment.span,
            segment.scrub_points.clone(),
        )
    }

    /// This segment's decoder window, starting `offset` samples in, in a file
    /// of `content_type`, from where [`segment_start`] says.
    fn decode_params(
        &self,
        offset: u64,
        content_type: &bae_util::content_type::ContentType,
    ) -> SegmentDecodeParams {
        let start = segment_start(
            content_type,
            &self.scrub_points,
            self.span.start_sample,
            offset,
            &self.file_id,
        );
        SegmentDecodeParams::with_start(self.buffer.clone(), self.span, offset, start)
    }
}

/// Where a decode `offset` samples into a segment of a `content_type` file
/// starts, the segment beginning at sample `segment_start` of the file with
/// `scrub_points` stored for it. `file_id` names the file in the log.
fn segment_start(
    content_type: &ContentType,
    scrub_points: &ScrubPoints,
    segment_start: u64,
    offset: u64,
    file_id: &str,
) -> SegmentStart {
    let target = segment_start + offset;
    if *content_type == ContentType::Mp3 {
        return match scrub_points.at_or_before(target) {
            Some(point) => SegmentStart::ScrubPoint(point),
            None => SegmentStart::StreamStart,
        };
    }
    if offset == 0 || scrub_points.is_empty() {
        return SegmentStart::Span;
    }
    match scrub_points.at_or_before(target) {
        Some(point) => SegmentStart::ScrubPoint(point),
        None => {
            // Import's first point is the frame the segment starts in, so
            // every sample of the segment has one at or before it.
            warn!(
                file_id,
                target, "no stored scrub point at or before the seek target; seeking by sample"
            );
            SegmentStart::Span
        }
    }
}
