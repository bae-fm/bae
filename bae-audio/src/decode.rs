//! Decoding any audio format to PCM. Every decode reads its compressed bytes
//! from a `SparseStreamingBuffer` — the only way bytes reach a decoder — through
//! one shared packet/frame/trim loop with two output stages: interleaved i32
//! into a `DecodedSink` (`decode_audio_to_sink`, used by loudness and save) and
//! packed f32 into a `TrackSink` (`decode_audio_streaming`, used by playback).
//! Also home to the per-thread FFmpeg fatal-error counter that tracks decode
//! failures.

use super::avio::{
    close_input_and_free_custom_avio, free_custom_avio_context, free_format_and_custom_avio,
    streaming_avio_read_callback, streaming_avio_seek_callback, ReadFailure, StreamingAvioContext,
};
#[cfg(any(test, feature = "test-utils"))]
use super::DecodedAudio;
use super::{av_err_str, DecodeError, DecodedSink, AVIO_BUFFER_SIZE};
use crate::sparse_buffer::SharedSparseBuffer;
use crate::track_stream::TrackSink;
use std::cell::Cell;
use std::os::raw::{c_int, c_void};
use std::ptr;
use std::sync::Arc;
use std::time::Instant;
use tracing::{debug, info, warn};

mod output;
use output::*;
mod seek;
use seek::*;
pub use seek::{byte_jump_keeps_place, DecodeStart};
mod streaming;
pub use streaming::decode_audio_streaming;
#[cfg(desktop)]
pub(super) mod verification;

const CHANNEL_COUNT_ERROR: &str = "channel count must be greater than zero";

// One decode runs on one thread, so a thread-local counts its FFmpeg errors.
thread_local! {
    static FFMPEG_DECODE_ERRORS: Cell<u32> = Cell::default();
}

fn reset_ffmpeg_errors() {
    FFMPEG_DECODE_ERRORS.with(|c| c.set(0));
}

fn get_ffmpeg_errors() -> u32 {
    FFMPEG_DECODE_ERRORS.with(|c| c.get())
}

unsafe fn free_decode_resources(
    frame: &mut *mut ffmpeg_sys_next::AVFrame,
    packet: &mut *mut ffmpeg_sys_next::AVPacket,
    swr_ctx: &mut *mut ffmpeg_sys_next::SwrContext,
    codec_ctx: &mut *mut ffmpeg_sys_next::AVCodecContext,
    fmt_ctx: &mut *mut ffmpeg_sys_next::AVFormatContext,
    avio: *mut ffmpeg_sys_next::AVIOContext,
) {
    ffmpeg_sys_next::av_frame_free(frame);
    ffmpeg_sys_next::av_packet_free(packet);
    ffmpeg_sys_next::swr_free(swr_ctx);
    ffmpeg_sys_next::avcodec_free_context(codec_ctx);
    close_input_and_free_custom_avio(fmt_ctx, avio);
}

struct DecodeResources {
    frame: *mut ffmpeg_sys_next::AVFrame,
    packet: *mut ffmpeg_sys_next::AVPacket,
    swr_ctx: *mut ffmpeg_sys_next::SwrContext,
    codec_ctx: *mut ffmpeg_sys_next::AVCodecContext,
    fmt_ctx: *mut ffmpeg_sys_next::AVFormatContext,
    avio: *mut ffmpeg_sys_next::AVIOContext,
}

impl Drop for DecodeResources {
    fn drop(&mut self) {
        unsafe {
            free_decode_resources(
                &mut self.frame,
                &mut self.packet,
                &mut self.swr_ctx,
                &mut self.codec_ctx,
                &mut self.fmt_ctx,
                self.avio,
            );
        }
    }
}

struct BufferDecodeResources {
    core: Option<DecodeResources>,
    avio_ctx_ptr: *mut StreamingAvioContext,
}

impl BufferDecodeResources {
    fn core(&self) -> &DecodeResources {
        self.core.as_ref().expect("streaming decode resources missing core resources")
    }
}

impl Drop for BufferDecodeResources {
    fn drop(&mut self) {
        if let Some(core) = self.core.take() {
            drop(core);
        }
        unsafe {
            drop(Box::from_raw(self.avio_ctx_ptr));
        }
    }
}

struct AudioStreamInfo {
    stream_index: c_int,
    stream: *mut ffmpeg_sys_next::AVStream,
    codecpar: *mut ffmpeg_sys_next::AVCodecParameters,
}

enum InputOpenProbeError {
    Open(i32),
    Probe(i32),
}

enum DecodeCodecOpenError {
    Missing(ffmpeg_sys_next::AVCodecID),
    Allocate,
    CopyParams(i32),
    Open(i32),
}

impl DecodeCodecOpenError {
    fn message(&self) -> String {
        match self {
            Self::Missing(codec_id) => format!("Decoder not found for {:?}", codec_id),
            Self::Allocate => "Failed to allocate codec context".to_string(),
            Self::CopyParams(ret) => format!("Failed to copy codec params: {}", av_err_str(*ret)),
            Self::Open(ret) => format!("Failed to open codec: {}", av_err_str(*ret)),
        }
    }
}

enum ProbedAudioCodecOpenError {
    MissingStream(String),
    Codec { audio: AudioStreamInfo, error: DecodeCodecOpenError },
}

unsafe fn allocate_input_format_context(
    avio: *mut ffmpeg_sys_next::AVIOContext,
) -> Result<*mut ffmpeg_sys_next::AVFormatContext, ()> {
    let fmt_ctx = ffmpeg_sys_next::avformat_alloc_context();
    if fmt_ctx.is_null() {
        free_custom_avio_context(avio);
        return Err(());
    }
    (*fmt_ctx).pb = avio;
    Ok(fmt_ctx)
}

/// Open and probe the input, returning the seek index the file's header gave
/// the demuxer for each stream (see [`HeaderIndex`]).
///
/// The container is identified first, as `avformat_open_input` would itself,
/// so the demuxer opens knowing whether to load its header's seek index
/// (`AVFMT_FLAG_FAST_SEEK`). FLAC loads its SEEKTABLE only with the flag;
/// without it a seek ignores the table and binary-searches the file --
/// reading the end, then bisecting frame by frame, each read a ranged fetch
/// over storage (~15 of them, ~1s each). With it a seektable-bearing
/// FLAC seeks in one fetch; APE, MP4 and WAV, already indexed, ignore it (see
/// notes/ffmpeg-seek-behavior.md). An MP3 opens without it: its header's index
/// (a Xing table of contents, or its bitrate) only estimates where a sample
/// lies, and with the flag a seek lands there; without it the demuxer seeks
/// through its own index, which is where a decode puts the recorded frame it
/// starts at ([`DecodeStart::Frame`]).
#[expect(
    clippy::disallowed_methods,
    reason = "file system: FFmpeg opens no URL here, only bae's reader over bytes it holds"
)]
unsafe fn open_and_probe_input(
    fmt_ctx: &mut *mut ffmpeg_sys_next::AVFormatContext,
    avio: *mut ffmpeg_sys_next::AVIOContext,
) -> Result<Vec<HeaderIndex>, InputOpenProbeError> {
    use ffmpeg_sys_next::*;

    debug_assert_eq!((**fmt_ctx).pb, avio);

    let mut format: *const AVInputFormat = ptr::null();
    let ret = av_probe_input_buffer2(avio, &mut format, ptr::null(), *fmt_ctx as *mut c_void, 0, 0);
    if ret < 0 {
        return Err(InputOpenProbeError::Open(ret));
    }
    if std::ffi::CStr::from_ptr((*format).name) != c"mp3" {
        (**fmt_ctx).flags |= AVFMT_FLAG_FAST_SEEK as c_int;
    }

    let ret = avformat_open_input(fmt_ctx, ptr::null(), format, ptr::null_mut());
    if ret < 0 {
        return Err(InputOpenProbeError::Open(ret));
    }
    // Read before probing: the probe's packets add index entries of their own,
    // and a stream whose header states no duration gets an estimate.
    let header_indexes = (0..(**fmt_ctx).nb_streams as usize)
        .map(|stream_index| HeaderIndex::of_stream(*(**fmt_ctx).streams.add(stream_index)))
        .collect();

    let ret = avformat_find_stream_info(*fmt_ctx, ptr::null_mut());
    if ret < 0 {
        return Err(InputOpenProbeError::Probe(ret));
    }

    Ok(header_indexes)
}

/// One stream's seek index as the demuxer built it from the file's header,
/// on the stream's time base: the timestamp of each entry, and the duration
/// the header states. For a FLAC the index is its SEEKTABLE (read with
/// `AVFMT_FLAG_FAST_SEEK`), and it is what `flac_seek` searches; a
/// placeholder point reads as timestamp -1.
struct HeaderIndex {
    timestamps: Vec<i64>,
    duration: Option<i64>,
}

impl HeaderIndex {
    unsafe fn of_stream(stream: *mut ffmpeg_sys_next::AVStream) -> Self {
        use ffmpeg_sys_next::*;

        let timestamps = (0..avformat_index_get_entries_count(stream))
            .filter_map(|entry_index| {
                let entry = avformat_index_get_entry(stream, entry_index);
                (!entry.is_null()).then(|| (*entry).timestamp)
            })
            .collect();
        let duration = Some((*stream).duration).filter(|&duration| duration != AV_NOPTS_VALUE);
        Self { timestamps, duration }
    }

    /// The index on the stream's sample count, by `sample_clock`. An entry
    /// that falls before sample 0 or is too far from the stream's start to
    /// place is no seek point, and is left out.
    fn on_samples(&self, sample_clock: &SampleClock) -> super::HeaderSeekIndex {
        super::HeaderSeekIndex {
            entries: self
                .timestamps
                .iter()
                .filter_map(|&timestamp| {
                    sample_clock
                        .sample_at(timestamp)
                        .ok()
                        .and_then(|sample| u64::try_from(sample).ok())
                })
                .collect(),
            length: self
                .duration
                .and_then(|duration| u64::try_from(sample_clock.samples_in(duration)).ok()),
        }
    }
}

unsafe fn open_probed_audio_codec(
    fmt_ctx: *mut ffmpeg_sys_next::AVFormatContext,
) -> Result<(AudioStreamInfo, *mut ffmpeg_sys_next::AVCodecContext), ProbedAudioCodecOpenError> {
    let audio = find_audio_stream(fmt_ctx).map_err(ProbedAudioCodecOpenError::MissingStream)?;
    match open_audio_codec(audio.stream) {
        Ok(codec_ctx) => Ok((audio, codec_ctx)),
        Err(error) => Err(ProbedAudioCodecOpenError::Codec { audio, error }),
    }
}

unsafe fn find_audio_stream(
    fmt_ctx: *mut ffmpeg_sys_next::AVFormatContext,
) -> Result<AudioStreamInfo, String> {
    use ffmpeg_sys_next::*;

    let stream_index =
        av_find_best_stream(fmt_ctx, AVMediaType::AVMEDIA_TYPE_AUDIO, -1, -1, ptr::null_mut(), 0);
    if stream_index < 0 {
        return Err("No audio stream found".to_string());
    }

    let stream = *(*fmt_ctx).streams.add(stream_index as usize);
    let codecpar = (*stream).codecpar;
    Ok(AudioStreamInfo { stream_index, stream, codecpar })
}

/// The decoder for `stream`'s codec, opened on the stream's parameters and
/// time base.
unsafe fn open_audio_codec(
    stream: *const ffmpeg_sys_next::AVStream,
) -> Result<*mut ffmpeg_sys_next::AVCodecContext, DecodeCodecOpenError> {
    use ffmpeg_sys_next::*;

    let codecpar = (*stream).codecpar;
    let codec_id = (*codecpar).codec_id;
    let codec = avcodec_find_decoder(codec_id);
    if codec.is_null() {
        return Err(DecodeCodecOpenError::Missing(codec_id));
    }

    let codec_ctx = avcodec_alloc_context3(codec);
    if codec_ctx.is_null() {
        return Err(DecodeCodecOpenError::Allocate);
    }

    let ret = avcodec_parameters_to_context(codec_ctx, codecpar);
    if ret < 0 {
        avcodec_free_context(&mut (codec_ctx as *mut _));
        return Err(DecodeCodecOpenError::CopyParams(ret));
    }
    // The packets' time base, which the parameters don't carry. Without it the
    // decoder can't move a frame's timestamp past the encoder delay it drops
    // (an MP3's LAME delay, an Opus pre-skip), and the frame keeps the
    // timestamp of samples it no longer holds.
    (*codec_ctx).pkt_timebase = (*stream).time_base;

    let ret = avcodec_open2(codec_ctx, codec, ptr::null_mut());
    if ret < 0 {
        avcodec_free_context(&mut (codec_ctx as *mut _));
        return Err(DecodeCodecOpenError::Open(ret));
    }

    Ok(codec_ctx)
}

/// The `va_list` parameter type of FFmpeg's log callback, as bindgen renders it
/// per target ABI. Linux and Android share calling conventions: SysV x86_64 ->
/// pointer-to-`__va_list_tag`; AAPCS64 aarch64 -> a 32-byte register-save struct
/// (`__BindgenOpaqueArray<u64, 4>`). macOS/Windows keep the `c_char` pointer
/// (Apple's arm64 ABI passes varargs on the stack, so its `va_list` is `char*`).
/// The callback never reads `_vl`; this type only has to match the signature
/// bindgen generated for `av_log_set_callback` on the target, or assignment
/// below won't type-check.
#[cfg(all(any(target_os = "linux", target_os = "android"), target_arch = "x86_64"))]
type FfmpegVaList = *mut ffmpeg_sys_next::__va_list_tag;
#[cfg(all(any(target_os = "linux", target_os = "android"), target_arch = "aarch64"))]
type FfmpegVaList = ffmpeg_sys_next::__BindgenOpaqueArray<u64, 4>;
#[cfg(not(all(
    any(target_os = "linux", target_os = "android"),
    any(target_arch = "x86_64", target_arch = "aarch64")
)))]
type FfmpegVaList = *mut std::ffi::c_char;

/// Counts FFmpeg's fatal errors on the decoding thread.
unsafe extern "C" fn ffmpeg_log_callback(
    _avcl: *mut c_void,
    level: c_int,
    _fmt: *const std::ffi::c_char,
    _vl: FfmpegVaList,
) {
    // AV_LOG_FATAL (8) and AV_LOG_PANIC (0) only. AV_LOG_ERROR (16) includes
    // recoverable sync errors during seeking, which aren't decode failures.
    if level <= 8 {
        FFMPEG_DECODE_ERRORS.with(|c| c.set(c.get() + 1));
    }
}

fn install_ffmpeg_log_callback() {
    use std::sync::Once;
    static INIT: Once = Once::new();
    INIT.call_once(|| unsafe {
        ffmpeg_sys_next::av_log_set_callback(Some(ffmpeg_log_callback));
    });
}

/// A probed demuxer over a sparse buffer: the format context wired to a
/// streaming AVIO whose reads block until the buffer's fill delivers the
/// bytes. `avio_ctx_ptr` owns the reader; it is freed by the caller (via
/// `BufferDecodeResources` or explicitly on an error path).
struct BufferInput {
    fmt_ctx: *mut ffmpeg_sys_next::AVFormatContext,
    avio: *mut ffmpeg_sys_next::AVIOContext,
    avio_ctx_ptr: *mut StreamingAvioContext,
    /// The seek index the file's header gave the demuxer, per stream.
    header_indexes: Vec<HeaderIndex>,
}

enum BufferInputError {
    Alloc(&'static str),
    Open(i32),
    Probe(i32),
    /// The open or probe failed because a read of the source failed. Whatever
    /// FFmpeg reported for it (an empty probe reads as "Invalid data found") is
    /// a consequence, not the cause.
    Read(ReadFailure),
}

impl BufferInputError {
    /// The decode's error for a failed open. An open or probe that failed while
    /// `cancel` is set failed because its reads were cut off, not because the
    /// input is bad.
    fn into_decode_error(self, cancel: &std::sync::atomic::AtomicBool) -> DecodeError {
        let cancelled = cancel.load(std::sync::atomic::Ordering::Relaxed);
        match self {
            Self::Read(failure) => failure.into(),
            Self::Alloc(what) => DecodeError::decode(what),
            Self::Open(_) | Self::Probe(_) if cancelled => DecodeError::InputCancelled,
            Self::Open(ret) => {
                DecodeError::decode(format!("Failed to open input: {}", av_err_str(ret)))
            }
            Self::Probe(ret) => {
                DecodeError::decode(format!("Failed to find stream info: {}", av_err_str(ret)))
            }
        }
    }
}

/// Close an opened input and free its streaming AVIO reader, returning the
/// source-read failure that reader hit, if any, so the caller's error names it.
unsafe fn release_buffer_input(
    fmt_ctx: &mut *mut ffmpeg_sys_next::AVFormatContext,
    avio: *mut ffmpeg_sys_next::AVIOContext,
    avio_ctx_ptr: *mut StreamingAvioContext,
) -> Option<ReadFailure> {
    close_input_and_free_custom_avio(fmt_ctx, avio);
    Box::from_raw(avio_ctx_ptr).read_failure()
}

/// Build the streaming AVIO over `buffer` and open + probe the demuxer on it.
/// On error, everything allocated so far — including the AVIO context box — is
/// freed before returning.
unsafe fn open_buffer_input(
    buffer: &SharedSparseBuffer,
    cancel_token: Arc<std::sync::atomic::AtomicBool>,
) -> Result<BufferInput, BufferInputError> {
    use ffmpeg_sys_next::*;

    let avio_ctx = Box::new(StreamingAvioContext::new(buffer.clone(), cancel_token));
    let avio_ctx_ptr = Box::into_raw(avio_ctx);

    // FFmpeg takes ownership of this buffer.
    let avio_buffer = av_malloc(AVIO_BUFFER_SIZE) as *mut u8;
    if avio_buffer.is_null() {
        drop(Box::from_raw(avio_ctx_ptr));
        return Err(BufferInputError::Alloc("Failed to allocate AVIO buffer"));
    }

    // Given a seek callback, FFmpeg marks the context `AVIO_SEEKABLE_NORMAL`
    // itself, so `avformat_seek_file` seeks through it.
    let avio = avio_alloc_context(
        avio_buffer,
        AVIO_BUFFER_SIZE as c_int,
        0,
        avio_ctx_ptr as *mut c_void,
        Some(streaming_avio_read_callback),
        None,
        Some(streaming_avio_seek_callback),
    );
    if avio.is_null() {
        av_free(avio_buffer as *mut c_void);
        drop(Box::from_raw(avio_ctx_ptr));
        return Err(BufferInputError::Alloc("Failed to create AVIO context"));
    }

    let Ok(mut fmt_ctx) = allocate_input_format_context(avio) else {
        drop(Box::from_raw(avio_ctx_ptr));
        return Err(BufferInputError::Alloc("Failed to allocate format context"));
    };

    let header_indexes = match open_and_probe_input(&mut fmt_ctx, avio) {
        Ok(header_indexes) => header_indexes,
        Err(e) => {
            let error = match e {
                InputOpenProbeError::Open(ret) => {
                    free_format_and_custom_avio(fmt_ctx, avio);
                    BufferInputError::Open(ret)
                }
                InputOpenProbeError::Probe(ret) => {
                    close_input_and_free_custom_avio(&mut fmt_ctx, avio);
                    BufferInputError::Probe(ret)
                }
            };
            let read_failure = Box::from_raw(avio_ctx_ptr).read_failure();
            return Err(read_failure.map_or(error, BufferInputError::Read));
        }
    };

    Ok(BufferInput { fmt_ctx, avio, avio_ctx_ptr, header_indexes })
}

/// Decode a `[start_sample, end_sample)` window from the buffer to interleaved
/// i32 PCM, collected whole. `None`/`None` decodes the whole stream. Blocking —
/// run it off the async runtime; reads block until the buffer's fill delivers
/// each window.
#[cfg(any(test, feature = "test-utils"))]
pub fn decode_audio(
    buffer: SharedSparseBuffer,
    start_sample: Option<u64>,
    end_sample: Option<u64>,
) -> Result<DecodedAudio, DecodeError> {
    let mut sink = CollectingSink { samples: Vec::new(), format: None };
    let never_cancelled = Arc::new(std::sync::atomic::AtomicBool::new(false));
    decode_audio_to_sink(buffer, start_sample, end_sample, &mut sink, never_cancelled)?;
    // `decode_audio_to_sink` returning Ok means the format was probed, so
    // `on_format` ran before any samples.
    let (sample_rate, channels) = sink.format.expect("decode produced samples without a format");
    Ok(DecodedAudio { samples: sink.samples, sample_rate, channels })
}

/// The sink behind `decode_audio`: collects the whole decode into a `Vec` and
/// records the probed format.
#[cfg(any(test, feature = "test-utils"))]
struct CollectingSink {
    samples: Vec<i32>,
    format: Option<(u32, u32)>,
}

#[cfg(any(test, feature = "test-utils"))]
impl DecodedSink for CollectingSink {
    fn on_format(&mut self, sample_rate: u32, channels: u32) {
        self.format = Some((sample_rate, channels));
    }
    fn on_samples(&mut self, samples: &[i32]) {
        self.samples.extend_from_slice(samples);
    }
}

/// Stream-decode a `[start_sample, end_sample)` window from the buffer, pushing
/// the format then each interleaved-i32 chunk into `sink`. `cancel` aborts
/// between frames. Blocking — run it off the async runtime.
///
/// Sets no read-ahead ceiling on its reader: the buffer keeps one window ahead
/// of the decode and drops what lies more than a window behind it, so a
/// whole-file decode holds about two windows of compressed bytes around the
/// decode plus the file's first window.
/// (Playback's ceiling exists to buffer the rest of a track against network
/// stalls; a decode that consumes as fast as it reads needs only the cushion.)
#[cfg(any(test, feature = "test-utils"))]
pub fn decode_audio_to_sink(
    buffer: SharedSparseBuffer,
    start_sample: Option<u64>,
    end_sample: Option<u64>,
    sink: &mut dyn DecodedSink,
    cancel: Arc<std::sync::atomic::AtomicBool>,
) -> Result<(), DecodeError> {
    decode_audio_to_sink_with_handling(
        buffer,
        start_sample.map_or(DecodeStart::StreamStart, DecodeStart::Sample),
        start_sample,
        end_sample,
        InvalidPacketHandling::Reject,
        sink,
        cancel,
    )
}

/// The i32 decode with playback's seek dispatch: start where `start` says;
/// trim the lead-in at `start_at_sample`; stop at `stop_at_sample`. A lossy
/// stream is read from its start instead of seeking, so its samples are the
/// stream's own (see `decode_buffer_to_sink_impl`). [`decode_audio_to_sink`]
/// is the sample-window special case. The save re-encoder drives this with the
/// same per-segment derivation playback uses.
pub fn decode_audio_to_sink_with_seek(
    buffer: SharedSparseBuffer,
    start: DecodeStart,
    start_at_sample: Option<u64>,
    stop_at_sample: Option<u64>,
    sink: &mut dyn DecodedSink,
    cancel: Arc<std::sync::atomic::AtomicBool>,
) -> Result<(), DecodeError> {
    decode_audio_to_sink_with_handling(
        buffer,
        start,
        start_at_sample,
        stop_at_sample,
        InvalidPacketHandling::Reject,
        sink,
        cancel,
    )
}

fn decode_audio_to_sink_with_handling(
    buffer: SharedSparseBuffer,
    start: DecodeStart,
    start_at_sample: Option<u64>,
    stop_at_sample: Option<u64>,
    invalid_packet_handling: InvalidPacketHandling,
    sink: &mut dyn DecodedSink,
    cancel: Arc<std::sync::atomic::AtomicBool>,
) -> Result<(), DecodeError> {
    // SAFETY: every FFmpeg pointer the decode allocates lives and dies inside it.
    unsafe {
        decode_buffer_to_sink_impl(
            buffer,
            start,
            start_at_sample,
            stop_at_sample,
            invalid_packet_handling,
            sink,
            cancel,
        )
    }
}

unsafe fn decode_buffer_to_sink_impl(
    buffer: SharedSparseBuffer,
    start: DecodeStart,
    start_at_sample: Option<u64>,
    stop_at_sample: Option<u64>,
    invalid_packet_handling: InvalidPacketHandling,
    sink: &mut dyn DecodedSink,
    cancel: Arc<std::sync::atomic::AtomicBool>,
) -> Result<(), DecodeError> {
    use ffmpeg_sys_next::*;

    // Count this decode's fatal FFmpeg errors, so the sink can flag a track whose
    // audio bytes fail to decode (import's decode-verify rides this pass). The
    // counter is reset after the probe below, not here: probing an
    // attached-picture stream (an embedded cover) emits its own fatal-level logs
    // that say nothing about the audio.
    install_ffmpeg_log_callback();

    let BufferInput { mut fmt_ctx, avio, avio_ctx_ptr, header_indexes } =
        open_buffer_input(&buffer, cancel.clone()).map_err(|e| e.into_decode_error(&cancel))?;

    // Count only the audio decode's errors: probing an embedded cover during
    // `find_stream_info` above may have logged its own.
    reset_ffmpeg_errors();

    let (audio, codec_ctx) = match open_probed_audio_codec(fmt_ctx) {
        Ok(opened) => opened,
        Err(ProbedAudioCodecOpenError::MissingStream(e)) => {
            let read_failure = release_buffer_input(&mut fmt_ctx, avio, avio_ctx_ptr);
            return Err(DecodeError::after_read(read_failure, e));
        }
        Err(ProbedAudioCodecOpenError::Codec {
            audio,
            error: DecodeCodecOpenError::Missing(AVCodecID::AV_CODEC_ID_PCM_S64LE),
        }) => {
            // Raw packets, seeked by sample to the window's start whatever
            // `start` asked.
            sink.on_stream(&decoded_stream(
                AVCodecID::AV_CODEC_ID_PCM_S64LE,
                &audio,
                &header_indexes,
                start_at_sample.map_or(DecodeStart::StreamStart, DecodeStart::Sample),
                (*audio.codecpar).sample_rate as u32,
                stop_at_sample,
            ));
            let result = decode_packed_s64_packets_to_sink(
                fmt_ctx,
                audio.stream_index,
                audio.stream,
                audio.codecpar,
                (*audio.codecpar).sample_rate as u32,
                (*audio.codecpar).ch_layout.nb_channels as u32,
                start_at_sample,
                stop_at_sample,
                sink,
            );
            if let Some(failure) = release_buffer_input(&mut fmt_ctx, avio, avio_ctx_ptr) {
                return Err(failure.into());
            }
            sink.add_decode_error_count(get_ffmpeg_errors());
            return result.map_err(DecodeError::Decode);
        }
        Err(ProbedAudioCodecOpenError::Codec { error, .. }) => {
            let read_failure = release_buffer_input(&mut fmt_ctx, avio, avio_ctx_ptr);
            return Err(DecodeError::after_read(read_failure, error.message()));
        }
    };

    let sample_rate = (*codec_ctx).sample_rate as u32;
    let channels = (*audio.codecpar).ch_layout.nb_channels as u32;
    if channels == 0 {
        avcodec_free_context(&mut (codec_ctx as *mut _));
        let read_failure = release_buffer_input(&mut fmt_ctx, avio, avio_ctx_ptr);
        return Err(DecodeError::after_read(read_failure, CHANNEL_COUNT_ERROR));
    }

    // A sink takes the stream's own samples: what a decode from the stream's
    // start puts out, from `start_at_sample` on. A lossless frame decodes the
    // same wherever the decode started, so a seek to it is exact. A lossy
    // decoder's output after a seek is not the decode from the start: it
    // converges on it over a span no bound gives (Opus's float decoder still
    // differs 8,000 samples past a target it landed 7,700 before). So a lossy
    // stream is read from its start and trimmed to the target. Import's
    // verifying decode, which takes an MP3's scrub points, relies on this: it
    // reads every frame from the stream's first.
    let content_type = super::probe::content_type_from_codec_id((*audio.codecpar).codec_id);
    let start = if content_type.is_lossless_audio() { start } else { DecodeStart::StreamStart };

    sink.on_format(sample_rate, channels);
    sink.on_stream(&decoded_stream(
        (*audio.codecpar).codec_id,
        &audio,
        &header_indexes,
        start,
        sample_rate,
        stop_at_sample,
    ));

    let in_ch_layout = (*audio.codecpar).ch_layout;
    let mut swr_ctx = match allocate_swr_context(
        &in_ch_layout,
        AVSampleFormat::AV_SAMPLE_FMT_S32,
        sample_rate,
        (*codec_ctx).sample_fmt,
    ) {
        Ok(ctx) => ctx,
        Err(e) => {
            avcodec_free_context(&mut (codec_ctx as *mut _));
            let read_failure = release_buffer_input(&mut fmt_ctx, avio, avio_ctx_ptr);
            return Err(DecodeError::after_read(read_failure, e));
        }
    };

    let sample_clock = SampleClock::of_stream(audio.stream, sample_rate);

    if let Err(e) = seek_input(fmt_ctx, codec_ctx, &audio, &sample_clock, start) {
        avcodec_free_context(&mut (codec_ctx as *mut _));
        swr_free(&mut swr_ctx);
        let read_failure = release_buffer_input(&mut fmt_ctx, avio, avio_ctx_ptr);
        return Err(DecodeError::after_read(read_failure, e));
    }

    let mut frame = av_frame_alloc();
    let mut packet = av_packet_alloc();
    if frame.is_null() || packet.is_null() {
        let mut codec_ctx = codec_ctx;
        free_decode_resources(
            &mut frame,
            &mut packet,
            &mut swr_ctx,
            &mut codec_ctx,
            &mut fmt_ctx,
            avio,
        );
        drop(Box::from_raw(avio_ctx_ptr));
        return Err(DecodeError::decode("Failed to allocate frame/packet"));
    }

    let resources = BufferDecodeResources {
        core: Some(DecodeResources { frame, packet, swr_ctx, codec_ctx, fmt_ctx, avio }),
        avio_ctx_ptr,
    };

    let mut out = SinkOutput::new(sink, &cancel);
    let result = run_decode_loop(
        resources.core(),
        audio.stream_index,
        &sample_clock,
        channels as usize,
        start_at_sample,
        stop_at_sample,
        invalid_packet_handling,
        &mut out,
    );

    let read_failure = (*resources.avio_ctx_ptr).read_failure();
    drop(resources);

    // A failed source read ends FFmpeg's packet loop the way EOF does, so the
    // loop's own result can look clean over a truncated window; the read's
    // error is the outcome.
    if let Some(failure) = read_failure {
        return Err(failure.into());
    }

    // A verifying sink flags a broken decode off this count.
    sink.add_decode_error_count(get_ffmpeg_errors());
    if let Ok(discarded_packets) = &result {
        sink.add_discarded_packet_count(*discarded_packets);
    }

    result.map_err(DecodeError::Decode)?;

    // A cancelled input (the buffer torn down, or the caller aborting) leaves
    // the output truncated; reporting success would let a consumer treat a
    // partial decode as the whole window. The AVIO read callback sets this
    // token when the buffer is cancelled under the decode, so both abort paths
    // land here.
    if cancel.load(std::sync::atomic::Ordering::Relaxed) {
        return Err(DecodeError::InputCancelled);
    }

    Ok(())
}

/// What a sink decode tells its sink about the `audio` stream it opened.
unsafe fn decoded_stream(
    codec_id: ffmpeg_sys_next::AVCodecID,
    audio: &AudioStreamInfo,
    header_indexes: &[HeaderIndex],
    start: DecodeStart,
    sample_rate: u32,
    stop_at_sample: Option<u64>,
) -> super::DecodedStream {
    let sample_clock = SampleClock::of_stream(audio.stream, sample_rate);
    super::DecodedStream {
        content_type: super::probe::content_type_from_codec_id(codec_id),
        // A stream the probe found past the header's has no header index.
        header_index: header_indexes
            .get(audio.stream_index as usize)
            .map_or_else(super::HeaderSeekIndex::none, |index| index.on_samples(&sample_clock)),
        start,
        sample_rate,
        stop_at_sample,
    }
}

unsafe fn allocate_swr_context(
    ch_layout: *const ffmpeg_sys_next::AVChannelLayout,
    out_sample_fmt: ffmpeg_sys_next::AVSampleFormat,
    sample_rate: u32,
    in_sample_fmt: ffmpeg_sys_next::AVSampleFormat,
) -> Result<*mut ffmpeg_sys_next::SwrContext, String> {
    use ffmpeg_sys_next::*;

    let mut swr_ctx: *mut SwrContext = ptr::null_mut();
    let ret = swr_alloc_set_opts2(
        &mut swr_ctx,
        ch_layout,
        out_sample_fmt,
        sample_rate as c_int,
        ch_layout,
        in_sample_fmt,
        sample_rate as c_int,
        0,
        ptr::null_mut(),
    );
    if ret < 0 || swr_ctx.is_null() {
        return Err(format!("Failed to allocate SwrContext: {}", av_err_str(ret)));
    }

    let ret = swr_init(swr_ctx);
    if ret < 0 {
        swr_free(&mut swr_ctx);
        return Err(format!("Failed to init SwrContext: {}", av_err_str(ret)));
    }

    Ok(swr_ctx)
}

#[cfg(test)]
#[path = "decode_tests.rs"]
mod tests;
