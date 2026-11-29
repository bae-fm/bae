use super::*;

/// A bit depth stores as 1 to 32 bits, or none for lossy audio; any other
/// depth is refused, naming it.
#[test]
fn a_bit_depth_stores_from_one_to_thirty_two_bits() {
    assert_eq!(stored_bit_depth(None), Ok(None));
    assert_eq!(stored_bit_depth(Some(1)), Ok(NonZeroU32::new(1)));
    assert_eq!(stored_bit_depth(Some(32)), Ok(NonZeroU32::new(32)));
    for raw in [0, 33, -1] {
        assert_eq!(stored_bit_depth(Some(raw)), Err(UnstorableFormat::BitDepth { raw }));
    }
    assert_eq!(
        UnstorableFormat::BitDepth { raw: 0 }.to_string(),
        "states a 0-bit depth; bae stores 1 to 32 bits"
    );
}

/// A sample rate or channel count stores above zero and within a `u32`.
#[test]
fn a_count_stores_above_zero() {
    assert_eq!(stored_count("channel count", 2), Ok(NonZeroU32::new(2).unwrap()));
    for raw in [0, -1, i64::from(u32::MAX) + 1] {
        assert_eq!(
            stored_count("channel count", raw),
            Err(UnstorableFormat::Count { quantity: "channel count", raw })
        );
    }
}

/// A track that plays a file whole has the format the file states and one
/// main segment, the whole file; a file stating no depth bae stores gives
/// no rows.
#[test]
fn a_whole_file_track_plays_its_file_from_start_to_end() {
    let format = AudioFormat {
        codec: "FLAC".to_string(),
        sample_rate_hz: 44_100,
        bits_per_sample: Some(16),
        bitrate_kbps: None,
        channels: 2,
    };
    let now = time::UtcDateTime::UNIX_EPOCH;
    let (audio_format, segment) =
        whole_file_track_audio("track", "file", ContentType::Flac, &format, &coven::UuidIds, now)
            .unwrap();
    assert_eq!(audio_format.track_id, "track");
    assert_eq!(audio_format.sample_rate.get(), 44_100);
    assert_eq!(audio_format.bits_per_sample.map(NonZeroU32::get), Some(16));
    assert_eq!(audio_format.channels.get(), 2);
    assert_eq!(segment.audio_format_id, audio_format.id);
    assert_eq!(segment.file_id, "file");
    assert_eq!(segment.role, DbAudioSegmentRole::Main);
    assert_eq!(
        (segment.start_sample, segment.end_sample, segment.start_byte, segment.end_byte),
        (0, None, None, None)
    );

    let deep = AudioFormat { bits_per_sample: Some(64), ..format };
    assert_eq!(
        whole_file_track_audio("track", "file", ContentType::Flac, &deep, &coven::UuidIds, now)
            .unwrap_err(),
        UnstorableFormat::BitDepth { raw: 64 }
    );
}
