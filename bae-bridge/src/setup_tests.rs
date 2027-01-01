use super::*;

/// Each build uses a library that a computer keeps, and accepts its codes. A
/// Mac offers itself as the place to keep one, last in the list; the builds for
/// other systems don't.
#[test]
fn a_build_uses_a_library_on_a_computer_and_a_mac_offers_itself() {
    let offered = available_cloud_providers();
    let computers = |providers: &[BridgeCloudProvider]| {
        providers.iter().filter(|provider| **provider == BridgeCloudProvider::OwnComputer).count()
    };
    assert_eq!(computers(&offered), usize::from(cfg!(target_os = "macos")), "{offered:?}");
    if cfg!(target_os = "macos") {
        assert_eq!(offered.last(), Some(&BridgeCloudProvider::OwnComputer), "{offered:?}");
    }
    let usable = usable_cloud_providers();
    assert_eq!(computers(&usable), 1, "{usable:?}");
    assert!(offered.iter().all(|provider| usable.contains(provider)), "{usable:?}");
}

/// A library whose replacement of this device's copy is unfinished
/// crosses with the call that finishes it.
#[test]
fn a_library_waiting_on_a_replacement_crosses_with_the_call_that_finishes_it() {
    for (core, bridge) in [
        (coven::ReplacedBy::Restore, bae_bridge_shared::BridgeReplacedBy::Restore),
        (coven::ReplacedBy::Reset, bae_bridge_shared::BridgeReplacedBy::Reset),
    ] {
        let library = BridgeLibrary::from_core_info(bae_app_dir::LibraryInfo {
            id: "library".into(),
            name: Some("Household".into()),
            path: "/libraries/library".into(),
            is_active: true,
            state: bae_app_dir::LibraryState::ReplacementUnfinished(core),
            kept_here: false,
        })
        .unwrap();
        assert!(
            matches!(
                library.state,
                crate::BridgeLibraryState::ReplacementUnfinished { by, .. } if by == bridge
            ),
            "{:?}",
            library.state
        );
    }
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
    let key = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";
    let nameless = coven::StorageConfig::kept_by(key.to_owned().try_into().unwrap());
    let library = BridgeLibrary::from_core_info(bae_app_dir::LibraryInfo {
        id: "library".into(),
        name: Some("Household".into()),
        path: "/libraries/library".into(),
        is_active: false,
        state: bae_app_dir::LibraryState::Openable(Some(nameless)),
        kept_here: false,
    })
    .unwrap();
    assert!(
        matches!(library.state, crate::BridgeLibraryState::Unreadable { .. }),
        "{:?}",
        library.state
    );
    assert!(!library.offers_open);
}
