use super::*;

/// Each build uses a library that a computer keeps, and accepts its codes. A
/// desktop offers itself as the place to keep one, last in the list; the phone
/// builds don't.
#[test]
fn a_build_uses_a_library_on_a_computer_and_a_desktop_offers_itself() {
    let offered = available_cloud_providers();
    let computers = |providers: &[BridgeCloudProvider]| {
        providers.iter().filter(|provider| **provider == BridgeCloudProvider::OwnComputer).count()
    };
    assert_eq!(computers(&offered), usize::from(cfg!(desktop)), "{offered:?}");
    if cfg!(desktop) {
        assert_eq!(offered.last(), Some(&BridgeCloudProvider::OwnComputer), "{offered:?}");
    }
    let usable = usable_cloud_providers();
    assert_eq!(computers(&usable), 1, "{usable:?}");
    assert!(offered.iter().all(|provider| usable.contains(provider)), "{usable:?}");
    // No app opens a library at bae cloud, so each code for one is refused.
    assert!(!usable.contains(&BridgeCloudProvider::StorageService), "{usable:?}");
}

/// The library in `state`, on a computer that keeps it when `kept_here`.
fn library_in(state: bae_app_dir::LibraryState, kept_here: bool) -> BridgeLibrary {
    BridgeLibrary::from_core_info(bae_app_dir::LibraryInfo {
        id: "library".into(),
        name: Some("Household".into()),
        path: "/libraries/library".into(),
        is_active: true,
        state,
        kept_here,
    })
    .unwrap()
}

/// A library whose reset stopped partway says where the reset loads it from,
/// and its line names the place.
#[test]
fn a_library_whose_reset_stopped_says_where_it_resets_from() {
    use bae_bridge_shared::BridgeStoredAt as At;
    let kept = bae_sync_status::test_fixtures::kept_location;
    let s3 = || coven::StorageConfig::S3 {
        bucket: "bucket".into(),
        region: "region".into(),
        endpoint: None,
        profile: None,
    };
    for (storage, kept_here, place, key) in [
        (s3(), false, At::Cloud, "core.sync.reset_unfinished_from_cloud"),
        (
            kept(),
            false,
            At::Computer { name: "Ana's Mac".into() },
            "core.sync.reset_unfinished_from_computer",
        ),
        (kept(), true, At::ThisComputer, "core.sync.reset_unfinished_from_shared_copy"),
    ] {
        let library = library_in(bae_app_dir::LibraryState::ResetUnfinished(storage), kept_here);
        assert!(library.offers_open);
        let crate::BridgeLibraryState::ResetUnfinished { from, line } = library.state else {
            panic!("the reset is unfinished: {:?}", library.state)
        };
        assert_eq!((from, line.key.as_str()), (place, key));
    }
}

/// A library whose restore stopped partway crosses with the line that says so.
#[test]
fn a_library_whose_restore_stopped_says_so() {
    let library = library_in(bae_app_dir::LibraryState::RestoreUnfinished, false);
    assert!(
        matches!(
            &library.state,
            crate::BridgeLibraryState::RestoreUnfinished { line_key }
                if line_key == "core.error.replacement_unfinished.restore"
        ),
        "{:?}",
        library.state
    );
}

/// A store whose name can't be read crosses with no name.
#[test]
fn a_library_whose_name_cant_be_read_has_no_name() {
    let library = BridgeLibrary::from_core_info(bae_app_dir::LibraryInfo {
        id: "library".into(),
        name: None,
        path: "/libraries/library".into(),
        is_active: false,
        state: bae_app_dir::LibraryState::NameUnreadable,
        kept_here: false,
    })
    .unwrap();
    assert_eq!(library.name, None);
    assert!(matches!(library.state, crate::BridgeLibraryState::NameUnreadable));
}

/// A record of another computer that lacks its name is damaged. Its library is
/// listed as one that bae can't read, and never as one that this computer keeps.
#[test]
fn a_library_on_a_computer_without_a_name_cant_be_read() {
    use bae_app_dir::LibraryState;
    for state in [
        LibraryState::Openable(Some(unserved_location())),
        LibraryState::ResetUnfinished(unserved_location()),
    ] {
        let library = library_in(state, false);
        assert!(
            matches!(library.state, crate::BridgeLibraryState::Unreadable { .. }),
            "{:?}",
            library.state
        );
        assert!(!library.offers_open);
    }
}

/// Where a library is stored that a computer keeps and has not served yet: the
/// computer's key, with no name and no address.
fn unserved_location() -> coven::StorageConfig {
    let key = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";
    coven::StorageConfig::kept_by(key.to_owned().try_into().unwrap())
}

/// A computer makes the library's first restore code before it serves the
/// library, so the code has no name for it. A device finds the computer by its
/// key, so the saved code stays one to restore from.
#[test]
fn a_saved_code_of_a_computer_that_has_not_served_can_be_restored() {
    let store_id = coven::StoreId(coven::IdSource::new_id(&coven::UuidIds));
    let entry = crate::BridgeSavedRestoreEntry::from_core(coven::SavedRestoreEntry::Readable(
        coven::SavedRestoreCode {
            name: "Household".into(),
            store_id,
            location: unserved_location(),
            has_s3_credentials: false,
        },
    ));
    let crate::BridgeSavedRestoreEntry::Readable { code } = entry else {
        panic!("the code is listed as one that bae can't use")
    };
    assert_eq!(code.info().location, None);
}

/// A typed code of such a computer reads as a restore code too.
#[test]
fn a_typed_code_of_a_computer_that_has_not_served_names_none() {
    let metadata = BridgeCodeMetadata::from_core(coven::CodeMetadata {
        store_id: coven::StoreId(coven::IdSource::new_id(&coven::UuidIds)),
        member: coven::MemberId(coven::IdSource::new_id(&coven::UuidIds)),
        cloud_provider: coven::CloudProvider::OwnComputer,
        location: unserved_location(),
        oauth_access: None,
        carries_s3_key: false,
    });
    assert_eq!(metadata.provider, BridgeCloudProvider::OwnComputer);
    assert_eq!(metadata.location, None);
}
