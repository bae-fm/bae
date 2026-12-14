use super::*;
use std::os::unix::fs::PermissionsExt;

fn profile(dir: &bae_util::test_files::TestFolder) -> String {
    let path = dir.write(
        "profile.toml",
        r#"
library_name = "dev"
creator_name = "Dev Creator"
identify_automatically = false
import_when_identified = false

[s3]
endpoint = "https://storage.example.test"
region = "region-1"
bucket = "bucket-name"
access_key_id = "access-key-id"
secret_access_key = "secret-access-key"

[discogs]
token = "discogs-token"
"#,
    );
    dir.set_permissions("profile.toml", std::fs::Permissions::from_mode(0o600));
    path.to_string_lossy().into_owned()
}

/// A dev library takes its bucket whole: its storage crosses as the bucket
/// the profile names.
#[test]
fn the_profile_crosses_with_its_bucket() {
    let dir = bae_util::test_files::TestFolder::new();
    let read = read_dev_reset_profile(profile(&dir)).ok().unwrap();

    assert_eq!(read.sync_config.bucket, "bucket-name");
}

/// A dev reset removes every library, deletes this device's secrets, empties
/// bae's directory, creates the profile's library and sets it up, writing
/// each step as it starts; the
/// first failure, here storage that refuses the connection, stops it and is
/// returned, with the new library closed. Storage's steps, as coven reports
/// them, follow Connecting storage on the same stream.
#[cfg(desktop)]
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn a_dev_reset_reports_each_step_until_one_fails() {
    use crate::types::BridgeFastValue;
    use bae_bridge_shared::{BridgeSetupProgress, BridgeSetupStep as Step};

    let root = bae_util::test_files::TestFolder::new();
    let host = crate::handle::tests::test_host(root.path());
    let caller = tokio::runtime::Runtime::new().unwrap();
    for name in ["First", "Second"] {
        caller
            .block_on(host.clone().create_library(
                Some(name.into()),
                "Creator".into(),
                "Test Device".into(),
                crate::BridgeLibrarySetup::new(host.clone()),
            ))
            .unwrap();
    }
    host.set_device_secret("a speaker", "its pairing");
    let stray = root.write(".bae/stray-file", "left by an earlier run");
    let setup = crate::BridgeLibrarySetup::new(host.clone());

    let error = caller
        .block_on(host.clone().dev_reset(
            BridgeDevResetProfile {
                library_name: "Dev".into(),
                creator_name: "Creator".into(),
                sync_config: bae_bridge_sync::BridgeSaveSyncConfig {
                    bucket: "bucket".into(),
                    region: "us-east-1".into(),
                    endpoint: Some("http://127.0.0.1:1".into()),
                    access_key: "access-key".into(),
                    secret_key: "secret-key".into(),
                    profile: None,
                },
                discogs_token: "discogs-token".into(),
                identify_automatically: false,
                import_when_identified: true,
            },
            "Test Mac".into(),
            setup.clone(),
        ))
        .expect_err("storage that refuses the connection stops the reset");
    assert!(!matches!(error, BridgeError::Cancelled), "{error:?}");

    let step = |step, done, total| {
        Some(BridgeFastValue::SetupProgress {
            progress: BridgeSetupProgress::new(step, done, total),
        })
    };
    assert_eq!(
        setup.written(),
        vec![
            step(Step::FinishingRemovals, 0, 0),
            step(Step::RemovingLibraries, 0, 2),
            step(Step::RemovingLibraries, 1, 2),
            step(Step::ForgettingDeviceSecrets, 0, 0),
            step(Step::ClearingAppData, 0, 0),
            step(Step::CreatingLibrary, 0, 0),
            step(Step::SettingUpLibrary, 0, 0),
            step(Step::ConnectingStorage, 0, 0),
            // Coven's own steps follow, on the same stream, until it fails.
            Some(BridgeFastValue::StorageSetupProgress {
                progress: bae_bridge_shared::BridgeStorageSetupProgress::from_core(
                    coven::Progress {
                        step: coven::StorageSetupStep::CheckingLocation,
                        done: 0,
                        total: 1,
                    }
                )
            }),
            None,
        ]
    );
    assert_eq!(host.device_secret("a speaker"), None, "the device's secrets went");
    assert!(!root.exists(&stray), "bae's directory was emptied");
    let libraries = caller.block_on(host.clone().list_libraries()).unwrap().libraries;
    assert_eq!(
        libraries.iter().map(|library| library.name.as_deref().unwrap()).collect::<Vec<_>>(),
        vec!["Dev"],
        "the old libraries are gone and the profile's was created"
    );
}
