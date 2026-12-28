use super::*;
use crate::transfers::save_encoder::SharedFrames;
use bae_audio::DecodedSink;
use bae_types::credits::CreditLine;
use bae_types::resolved_track_audio::ResolvedTrackAudioSegment;
use bae_types::track_audio::{DbAudioSegmentRole, SegmentSpan};
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

/// A sink that keeps nothing, where a test counts what reaches it.
struct Discard;

impl DecodedSink for Discard {
    fn on_format(&mut self, _sample_rate: u32, _channels: u32) {}

    fn on_samples(&mut self, _samples: &[i32]) {}
}

/// A segment of `role` from `start` to `end` of the file `file_id`.
fn segment(
    role: DbAudioSegmentRole,
    file_id: &str,
    start: u64,
    end: Option<u64>,
) -> ResolvedTrackAudioSegment {
    ResolvedTrackAudioSegment {
        role,
        file_id: file_id.to_string(),
        file: coven::FileId(uuid::Uuid::nil()),
        file_size: 1,
        container: bae_util::audio_container::AudioContainer::Flac,
        span: SegmentSpan {
            start_sample: start,
            end_sample: end,
            start_byte: None,
            end_byte: None,
        },
        scrub_points: bae_types::track_audio::ScrubPoints::new(Vec::new()),
    }
}

/// The stored audio of a 44.1 kHz stereo track of 200 milliseconds.
fn audio(segments: Vec<ResolvedTrackAudioSegment>) -> ResolvedTrackAudio {
    ResolvedTrackAudio {
        track_id: "track".to_string(),
        release_id: "release".to_string(),
        segments,
        duration_ms: 200,
        pregap_samples: None,
        generated_pregap_samples: None,
        sample_rate: std::num::NonZeroU32::new(44_100).unwrap(),
        channels: std::num::NonZeroU32::new(2).unwrap(),
        bits_per_sample: std::num::NonZeroU32::new(16),
        content_type: bae_util::content_type::ContentType::Flac,
        track_loudness_lufs: None,
        track_peak_linear: None,
        album_loudness_lufs: None,
        album_peak_linear: None,
    }
}

fn plan(audio: ResolvedTrackAudio, window: SaveWindow) -> SaveTrackPlan {
    SaveTrackPlan {
        resolved: ResolvedSaveTags {
            tags: SaveTags {
                title: "Track Title".to_string(),
                artists: CreditLine::of_name("Artist Name"),
                album_artists: CreditLine::of_name("Artist Name"),
                album: "Album Title".to_string(),
                album_year: None,
                year: None,
                disc: None,
            },
            track_number: 1,
            total_tracks: 2,
        },
        audio,
        window,
        replay_gain: None,
    }
}

/// The share of an encode is the frames given to the encoder over the frames
/// the saved file has: here the track's own stretch of its file, the next
/// track's pregap and the silence after it, which together come to all of it
/// as the last frame goes.
#[test]
fn an_encodes_share_counts_every_frame_the_saved_file_has() {
    bae_audio::init();
    let bytes = bae_util::test_files::read_fixture(
        bae_audio::test_fixtures::cue_flac_dir()
            .join("03 Test Artist - Track Three (Brown Noise).flac"),
    );
    let mut next =
        audio(vec![segment(DbAudioSegmentRole::AudioPregap, "file", 30_000, Some(40_000))]);
    next.pregap_samples = Some(10_000);
    next.generated_pregap_samples = Some(5_000);
    let plan = plan(
        audio(vec![segment(DbAudioSegmentRole::Main, "file", 0, Some(30_000))]),
        SaveWindow { next: Some(next), is_first_track: false },
    );
    assert_eq!(plan.frames(), 45_000);

    let buffer = bae_audio::test_samples::filled_sparse_buffer(&bytes);
    let decode = plan.decode(&HashMap::from([("file".to_string(), buffer)])).unwrap();
    let shares = Mutex::new(Vec::new());
    let on_share = |share| shares.lock().unwrap().push(share);
    let mut sink = Discard;
    decode
        .run_to_sink(
            44_100,
            2,
            &mut SharedFrames::new(&mut sink, 2, plan.frames(), &on_share),
            Arc::new(AtomicBool::new(false)),
        )
        .unwrap();

    let shares = shares.into_inner().unwrap();
    assert!(shares.len() > 2, "{shares:?}");
    assert!(shares.windows(2).all(|pair| pair[0] < pair[1]), "{shares:?}");
    assert_eq!(shares.last(), Some(&1.0), "{shares:?}");
}

/// A segment that runs to its file's end states no end, so it counts the
/// track's length.
#[test]
fn a_whole_files_frames_come_from_the_tracks_length() {
    let plan = plan(
        audio(vec![segment(DbAudioSegmentRole::Main, "file", 0, None)]),
        SaveWindow { next: None, is_first_track: true },
    );

    assert_eq!(plan.frames(), 8_820);
}
