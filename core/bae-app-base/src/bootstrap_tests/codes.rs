use super::*;

/// A join or a pairing given another kind of code fails with coven's refusal
/// of the code's kind, before any sign-in and before anything connects.
#[tokio::test]
async fn a_join_or_a_pairing_refuses_a_restore_code() {
    let temp = bae_util::test_files::TestFolder::new();
    let app_dir = AppDir::at(temp.path()).unwrap();
    let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
    let storage = std::sync::Arc::new(coven::MemoryStorage::builder().build().unwrap());
    let (_, _, code) = connected_library(&installation, &storage, "Household").await;
    let clock: coven::ClockRef = std::sync::Arc::new(coven::SystemClock);
    let wrong_kind = |error: RestoreFromCodeError| match error {
        RestoreFromCodeError::Restore(error) => match *error {
            coven::BootstrapError::Code(coven::CodeError::WrongKind { expected, actual }) => {
                (expected, actual)
            }
            error => panic!("refused for another reason: {error:?}"),
        },
        error => panic!("refused for another reason: {error:?}"),
    };

    let joined = join_with_invite(
        || bae_store::test_devices::test_builder(&installation),
        &code,
        bae_store::EnteredName::parse("Rowan").unwrap(),
        "Guest Device",
        clock.clone(),
        |_| {},
        &JoinControl::new(),
        bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await;
    let Err(error) = joined else { panic!("a restore code joined a library") };
    assert_eq!(wrong_kind(error), (coven::CodeKind::Invite, coven::CodeKind::Restore));

    let paired = join_with_pairing(
        bae_store::test_devices::test_builder(&installation),
        &code,
        Some(owner_key()),
        "Phone",
        clock,
        |_| {},
        &JoinControl::new(),
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await;
    let Err(error) = paired else { panic!("a restore code paired a device") };
    assert_eq!(wrong_kind(error), (coven::CodeKind::Pairing, coven::CodeKind::Restore));
}

/// A code for a provider that the build cannot use is refused as it is read;
/// one that it can says where the S3 key comes from, here from the person.
#[tokio::test]
async fn a_code_for_a_provider_the_build_cannot_use_is_refused() {
    let temp = bae_util::test_files::TestFolder::new();
    let app_dir = AppDir::at(temp.path()).unwrap();
    let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
    let storage = std::sync::Arc::new(coven::MemoryStorage::builder().build().unwrap());
    let (_, _, code) = connected_library(&installation, &storage, "Household").await;

    let refused = crate::sync::decode_code_info(&code, &[coven::CloudProvider::Dropbox])
        .expect_err("the code's library is on S3");
    assert_eq!(
        refused.category(),
        bae_diagnostics::UiErrorCategory::Storage(coven::StorageFailure::ProviderUnavailable),
        "{refused:?}"
    );

    let read = crate::sync::decode_code_info(&code, &[coven::CloudProvider::S3]).unwrap();
    let coven::CodeInfo::Restore(metadata) = read else { panic!("a restore code") };
    assert_eq!(crate::sync::CodeS3Key::of(&metadata), crate::sync::CodeS3Key::Typed);
}

/// A saved restore code on S3 asks for the key only when none is saved beside it.
#[test]
fn a_saved_code_asks_for_an_s3_key_that_is_not_saved_beside_it() {
    let key_of = |location, has_s3_credentials| {
        crate::sync::CodeS3Key::of_saved(&coven::SavedRestoreCode {
            name: "Household".into(),
            store_id: coven::StoreId(coven::IdSource::new_id(&coven::UuidIds)),
            location,
            has_s3_credentials,
        })
    };
    let s3 = || coven::StorageConfig::S3 {
        bucket: "music-library".into(),
        region: "us-east-1".into(),
        endpoint: None,
        profile: None,
    };
    let cloudkit = coven::StorageConfig::CloudKit {
        container: "iCloud.fm.bae.desktop".into(),
        owner: "owner".into(),
        zone: "zone".into(),
    };

    assert_eq!(key_of(s3(), true), crate::sync::CodeS3Key::Held);
    assert_eq!(key_of(s3(), false), crate::sync::CodeS3Key::Typed);
    assert_eq!(key_of(cloudkit, false), crate::sync::CodeS3Key::Unused);
}
