use super::*;
use bae_bridge_shared::fast_value_stream::StreamValues;

/// The files being sent together are in their stream only while any is
/// being sent: a total with no bar holds nothing.
#[test]
fn the_upload_total_is_held_only_while_files_are_sent() {
    let bar = bae_transfers::UploadBar { bytes_done: 10, bytes_total: 40 };
    let sending = bae_transfers::UploadTransfer { bar: Some(bar), throughput_bps: 5 };
    assert_eq!(
        upload_total(sending),
        Some(BridgeTransfersFastValue::UploadTotal {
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
    assert_eq!(upload_total(bae_transfers::UploadTransfer { bar: None, throughput_bps: 0 }), None);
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
    let pin = DownloadTransfer::Pin(bae_transfers::DownloadTransferProgress::new(10, 40));
    let local = DownloadTransfer::MoveToThisDevice(MoveToThisDeviceTransferProgress {
        file: None,
        bytes_done: 0,
        bytes_total: 40,
        fraction: 0.0,
    });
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
        pins.reset(release_transfers_held(DownloadTransfer::pin_releases(read.clone()), pin_value));
        write_move_to_this_device_transfers(&locals, &files, read.into());
    };

    write(downloads(&[("pinning", &pin), ("local", &local)]));
    assert!(matches!(
        pin_values.latest(b"pinning"),
        Some(BridgeTransfersFastValue::Download { .. })
    ));
    assert_eq!(pin_values.latest(b"local"), None);
    assert!(matches!(
        local_values.latest(b"local"),
        Some(BridgeTransfersFastValue::MoveToThisDevice { progress }) if progress.file.is_none()
    ));
    assert_eq!(local_values.latest(b"pinning"), None);

    write(downloads(&[("pinning", &local)]));
    assert_eq!(pin_values.latest(b"pinning"), None);
    assert!(matches!(
        local_values.latest(b"pinning"),
        Some(BridgeTransfersFastValue::MoveToThisDevice { .. })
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
        let progress = bae_transfers::MoveToThisDeviceTransferProgress {
            file: Some(bae_transfers::MoveToThisDeviceFileProgress {
                file,
                bytes_done: done,
                bytes_total: 40,
            }),
            bytes_done: before + done,
            bytes_total: 80,
            fraction: bae_types::progress::share_done(before + done, 80),
        };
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
        Some(BridgeTransfersFastValue::FileShare { fraction: 0.25 })
    );
    write(second, 40, 20);
    assert_eq!(file_values.latest(first.to_string().as_bytes()), None);
    assert_eq!(
        file_values.latest(second.to_string().as_bytes()),
        Some(BridgeTransfersFastValue::FileShare { fraction: 0.5 })
    );
    assert!(matches!(
        release_values.latest(b"release"),
        Some(BridgeTransfersFastValue::MoveToThisDevice { progress }) if progress.bytes_done == 60 && progress.file.is_some_and(|file| file.bytes_done == 20)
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
    use bae_transfers::{OutboxTransfers, ReleaseUploadTransfer, UploadBar, UploadTransfer};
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
        None,
    );
    assert!(matches!(
        release_values.latest(b"release-1"),
        Some(BridgeTransfersFastValue::ReleaseUpload { .. })
    ));
    assert!(matches!(total_values.latest(b""), Some(BridgeTransfersFastValue::UploadTotal { .. })));

    write_outbox_transfers(
        &releases,
        &total,
        OutboxTransfers {
            releases: [("release-2".to_string(), release(9))].into(),
            total: UploadTransfer { bar: None, throughput_bps: 0 },
        },
        None,
    );
    assert_eq!(release_values.latest(b"release-1"), None);
    assert!(matches!(
        release_values.latest(b"release-2"),
        Some(BridgeTransfersFastValue::ReleaseUpload { .. })
    ));
    assert_eq!(total_values.latest(b""), None);
}
