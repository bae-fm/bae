use super::*;

/// The files being sent together are in their stream only while any is
/// being sent: a total with no bar holds nothing.
#[test]
fn the_upload_total_is_held_only_while_files_are_sent() {
    let bar = bae_library::UploadBar { bytes_done: 10, bytes_total: 40 };
    let sending = bae_library::UploadTransfer { bar: Some(bar), throughput_bps: 5 };
    assert_eq!(
        upload_total(sending),
        Some(BridgeFastValue::UploadTotal {
            transfer: crate::types::BridgeUploadTransfer {
                bar: Some(crate::types::BridgeUploadBar {
                    bytes_done: 10,
                    bytes_total: 40,
                    fraction: 0.25,
                }),
                throughput_bps: 5,
            },
        })
    );
    assert_eq!(upload_total(bae_library::UploadTransfer { bar: None, throughput_bps: 0 }), None);
}

/// The playing track's held stretches are held under its track's key, and
/// nothing is held while no track plays.
#[test]
fn a_tracks_held_stretches_are_held_under_its_track() {
    let held = track_buffered_held(Some(bae_playback::TrackBuffered {
        track_id: "track-1".into(),
        ranges: vec![bae_playback::TrackSpan { start: 0.0, end: 0.25 }],
    }));
    assert_eq!(
        held,
        HashMap::from([(
            b"track-1".to_vec(),
            BridgeFastValue::TrackBuffered {
                buffered: crate::types::BridgeTrackBuffered {
                    ranges: vec![crate::types::BridgeTrackSpan { start: 0.0, end: 0.25 }],
                },
            },
        )])
    );
    assert!(track_buffered_held(None).is_empty());
}

/// A stream of one kind of download names only the releases doing that
/// kind, each read whole: a release that turns to the other kind or ends
/// leaves it.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: it builds the stream its test feeds, as the screens module does"
)]
fn a_download_stream_holds_only_its_own_kind_of_download() {
    use bae_transfers::{DownloadTransfer, MoveToThisDeviceTransferProgress};
    let pin = DownloadTransfer::Pin(
        bae_transfers::DownloadTransferProgress::new("pinning", 10, 40).unwrap(),
    );
    let local = DownloadTransfer::MoveToThisDevice(MoveToThisDeviceTransferProgress::begin(40));
    let downloads = |transfers: &[(&str, &DownloadTransfer)]| {
        transfers
            .iter()
            .map(|(release, transfer)| (release.to_string(), (*transfer).clone()))
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let (pin_values, local_values) = (StreamValues::new(), StreamValues::new());
    let (pins, locals) =
        (StreamWriter::new(pin_values.clone()), StreamWriter::new(local_values.clone()));
    let files = StreamWriter::new(StreamValues::new());
    let write = |read: std::collections::BTreeMap<String, DownloadTransfer>| {
        pins.reset(release_transfers_held(read.clone(), pin_value));
        write_move_to_this_device_transfers(&locals, &files, read.into());
    };

    write(downloads(&[("pinning", &pin), ("local", &local)]));
    assert!(matches!(pin_values.latest(b"pinning"), Some(BridgeFastValue::Download { .. })));
    assert_eq!(pin_values.latest(b"local"), None);
    assert!(matches!(
        local_values.latest(b"local"),
        Some(BridgeFastValue::MoveToThisDevice { progress }) if progress.file.is_none()
    ));
    assert_eq!(local_values.latest(b"pinning"), None);

    write(downloads(&[("pinning", &local)]));
    assert_eq!(pin_values.latest(b"pinning"), None);
    assert!(matches!(
        local_values.latest(b"pinning"),
        Some(BridgeFastValue::MoveToThisDevice { .. })
    ));
    assert_eq!(local_values.latest(b"local"), None);
}

/// The move's release progress and the share for its current file update
/// together. The old file leaves the stream when the next download starts.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: it builds the streams its test feeds, as the screens module does"
)]
fn a_move_feed_holds_only_its_current_file_share() {
    let release_values = StreamValues::new();
    let file_values = StreamValues::new();
    let releases = StreamWriter::new(release_values.clone());
    let files = StreamWriter::new(file_values.clone());
    let first = coven::FileId("00000000-0000-4000-8000-000000000001".parse().unwrap());
    let second = coven::FileId("00000000-0000-4000-8000-000000000002".parse().unwrap());
    let write = |file, before, done| {
        let progress = bae_transfers::MoveToThisDeviceTransferProgress::of(coven::Progress {
            step: coven::DeviceOnlyStep::Downloading { file, before, all: 80 },
            done,
            total: 40,
        });
        write_move_to_this_device_transfers(
            &releases,
            &files,
            BTreeMap::from([(
                "release".to_string(),
                bae_transfers::DownloadTransfer::MoveToThisDevice(progress),
            )])
            .into(),
        );
    };

    write(first, 0, 10);
    assert_eq!(
        file_values.latest(first.to_string().as_bytes()),
        Some(BridgeFastValue::FileShare { fraction: 0.25 })
    );
    write(second, 40, 20);
    assert_eq!(file_values.latest(first.to_string().as_bytes()), None);
    assert_eq!(
        file_values.latest(second.to_string().as_bytes()),
        Some(BridgeFastValue::FileShare { fraction: 0.5 })
    );
    assert!(matches!(
        release_values.latest(b"release"),
        Some(BridgeFastValue::MoveToThisDevice { progress }) if progress.bytes_done == 60 && progress.file.is_some_and(|file| file.bytes_done == 20)
    ));

    write_move_to_this_device_transfers(&releases, &files, BTreeMap::new().into());
    assert_eq!(file_values.latest(second.to_string().as_bytes()), None);
    assert_eq!(release_values.latest(b"release"), None);
}

/// Each delivery of the outbox's transfers writes both streams whole: every
/// release's transfer into the releases' stream, and the total into the
/// total's. A release the delivery doesn't name leaves its stream, and the
/// total's stream holds nothing once the outbox sends no file.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: it builds the stream its test feeds, as the screens module does"
)]
fn each_outbox_delivery_writes_both_streams_whole() {
    use bae_library::{OutboxTransfers, ReleaseUploadTransfer, UploadBar, UploadTransfer};
    let (release_values, total_values) = (StreamValues::new(), StreamValues::new());
    let (releases, total) =
        (StreamWriter::new(release_values.clone()), StreamWriter::new(total_values.clone()));
    let release = |bytes_done| ReleaseUploadTransfer {
        bar: UploadBar { bytes_done, bytes_total: 20 },
        throughput_bps: 7,
    };
    let sending = UploadTransfer {
        bar: Some(UploadBar { bytes_done: 5, bytes_total: 20 }),
        throughput_bps: 7,
    };
    write_outbox_transfers(
        &releases,
        &total,
        OutboxTransfers {
            releases: [
                ("release-1".to_string(), release(5)),
                ("release-2".to_string(), release(9)),
            ]
            .into(),
            total: sending,
        },
    );
    assert!(matches!(
        release_values.latest(b"release-1"),
        Some(BridgeFastValue::ReleaseUpload { .. })
    ));
    assert!(matches!(total_values.latest(b""), Some(BridgeFastValue::UploadTotal { .. })));

    write_outbox_transfers(
        &releases,
        &total,
        OutboxTransfers {
            releases: [("release-2".to_string(), release(9))].into(),
            total: UploadTransfer { bar: None, throughput_bps: 0 },
        },
    );
    assert_eq!(release_values.latest(b"release-1"), None);
    assert!(matches!(
        release_values.latest(b"release-2"),
        Some(BridgeFastValue::ReleaseUpload { .. })
    ));
    assert_eq!(total_values.latest(b""), None);
}

/// A line's bar is written under the line's number as decimal text, the key
/// each app builds from `BridgeActivityLine`, and a line's failed read takes
/// away that line's bar only.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: it builds the stream its test feeds, as the screens module does"
)]
fn each_activity_line_writes_its_bar_under_its_number() {
    use bae_library::{ActivityBarChange, ActivityLine};
    let values = StreamValues::new();
    let writer = StreamWriter::new(values.clone());
    write_activity_bar(&writer, ActivityBarChange { line: ActivityLine::Uploads, bar: Ok(0.25) });
    write_activity_bar(&writer, ActivityBarChange { line: ActivityLine::Pins, bar: Ok(0.625) });
    write_activity_bar(
        &writer,
        ActivityBarChange { line: ActivityLine::MovingToThisDevice, bar: Ok(0.0) },
    );
    assert_eq!(values.latest(b"0"), Some(BridgeFastValue::BatchShare { fraction: 0.25 }));
    assert_eq!(values.latest(b"1"), Some(BridgeFastValue::BatchShare { fraction: 0.625 }));
    assert_eq!(values.latest(b"2"), Some(BridgeFastValue::BatchShare { fraction: 0.0 }));

    let failure = bae_store::DbError::Io(std::io::Error::other("the read failed"));
    write_activity_bar(&writer, ActivityBarChange { line: ActivityLine::Pins, bar: Err(failure) });
    assert_eq!(values.latest(b"1"), None);
    assert_eq!(values.latest(b"0"), Some(BridgeFastValue::BatchShare { fraction: 0.25 }));
}

/// A track is at rest in its stream once it is held in one stretch from its
/// start to its end, and not before.
#[test]
fn a_track_held_from_start_to_end_in_one_stretch_is_at_rest() {
    let held = |ranges: Vec<(f64, f64)>| {
        track_buffered_held(Some(bae_playback::TrackBuffered {
            track_id: "track-1".into(),
            ranges: ranges
                .into_iter()
                .map(|(start, end)| bae_playback::TrackSpan { start, end })
                .collect(),
        }))
        .into_values()
        .next()
        .unwrap()
    };
    assert!(track_is_fully_buffered(&held(vec![(0.0, 1.0)])));
    assert!(!track_is_fully_buffered(&held(vec![(0.0, 0.5)])));
    assert!(!track_is_fully_buffered(&held(vec![(0.0, 0.5), (0.75, 1.0)])));
    assert!(!track_is_fully_buffered(&held(vec![])));
}

/// The positions' stream holds each position the output reports while the
/// track plays and a seek's target at once, and keeps a paused track's
/// position without marking it as moving.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: it builds the stream its test feeds, as the screens module does"
)]
fn the_position_stream_holds_each_position_and_rests_while_paused() {
    let values = StreamValues::new();
    let writer = StreamWriter::new(values.clone());
    let mut positions =
        bae_playback::PlaybackPositions { library: None, playing: false, preview: None };
    let mut at = |position_ms: i64, playing: bool| {
        positions.library = Some(bae_playback::PlaybackPosition {
            track_id: "track-1".into(),
            position_ms,
            duration_ms: Some(300_000),
            progress: position_ms as f64 / 300_000.0,
            seeks: 0,
        });
        positions.playing = playing;
        write_track_position(&writer, &positions);
        match values.latest(b"track-1") {
            Some(BridgeFastValue::TrackPosition { position }) => position,
            other => panic!("expected a track position, held {other:?}"),
        }
    };

    for step in 0..=20 {
        let position_ms = 10_000 + step * 8;
        let held = at(position_ms, true);
        assert_eq!(
            (held.position_ms, held.progress),
            (position_ms, position_ms as f64 / 300_000.0),
            "the report at step {step}"
        );
    }
    assert!(values.moving(b"track-1"));

    assert_eq!(at(90_000, true).position_ms, 90_000, "the stream holds a seek's target at once");

    assert_eq!(at(90_008, false).position_ms, 90_008);
    assert!(!values.moving(b"track-1"), "a paused track's position is at rest");

    assert_eq!(at(90_016, true).position_ms, 90_016);
    assert!(values.moving(b"track-1"));
}
