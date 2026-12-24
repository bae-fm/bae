//! Libraries whose Library pane shots draw.

use bae_gpui_bae_kit::{
    BridgeAdminChange, BridgeAdminChangeKind, BridgeAdminChangeState, BridgeAdminChanges,
    BridgeMemberRole, BridgeRatingSystem, BridgeRatingSystems, BridgeRecordedStorage,
    BridgeStorageLocation, BridgeSyncStatusWord, BridgeSyncTone,
};
use bae_gpui_fake_core::{
    fake_with_other_person, sync_shown, with_storage, FakeBridgeHost, FakeLibrary,
};

/// "Home music" on this computer alone, whose person is its admin.
fn home_music() -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    library.library.name = Some("Home music".into());
    library.ratings = Ok(BridgeRatingSystems {
        albums: BridgeRatingSystem::Stars,
        tracks: BridgeRatingSystem::Heart,
        can_change: true,
    });
    library
}

/// "Home music" synced to S3 in `status`, drawn in `tone`.
pub(super) fn synced(status: BridgeSyncStatusWord, tone: BridgeSyncTone) -> FakeLibrary {
    let mut library = home_music();
    library.seed = Ok(with_storage(BridgeRecordedStorage {
        location: Some(BridgeStorageLocation::S3 {
            bucket: "my-bucket".into(),
            region: "us-east-1".into(),
            endpoint: None,
            profile: None,
        }),
        access: None,
    }));
    library.sync_shown = sync_shown(status, tone);
    library
}

/// The library's two people, on three devices, where this computer's person has `role`.
fn set_people(library: &FakeLibrary, role: BridgeMemberRole) {
    let mut people = fake_with_other_person();
    people.own.as_mut().expect("the people include this computer's").membership.role = role;
    people.devices = 3;
    library.set_members(Ok(people));
}

/// An admin's synced library.
fn admins() -> FakeLibrary {
    let library = synced(BridgeSyncStatusWord::Synced, BridgeSyncTone::Success);
    set_people(&library, BridgeMemberRole::Admin);
    library
}

pub fn admin() -> FakeBridgeHost {
    FakeBridgeHost::with_library(admins())
}

pub fn member() -> FakeBridgeHost {
    let mut library = synced(BridgeSyncStatusWord::Synced, BridgeSyncTone::Success);
    set_people(&library, BridgeMemberRole::Member);
    library.ratings =
        library.ratings.map(|ratings| BridgeRatingSystems { can_change: false, ..ratings });
    FakeBridgeHost::with_library(library)
}

pub fn not_synced() -> FakeBridgeHost {
    FakeBridgeHost::with_library(home_music())
}

pub fn sync_problem() -> FakeBridgeHost {
    let library = synced(BridgeSyncStatusWord::StorageFull, BridgeSyncTone::Danger);
    set_people(&library, BridgeMemberRole::Admin);
    FakeBridgeHost::with_library(library)
}

/// The admin's library under `name`, with the rename to "Our music" in `state`.
pub fn renaming(name: &str, state: BridgeAdminChangeState) -> FakeBridgeHost {
    let mut library = admins();
    library.library.name = Some(name.into());
    library.admin_changes = BridgeAdminChanges {
        changes: vec![BridgeAdminChange {
            operation: 1,
            change: BridgeAdminChangeKind::RenameLibrary { name: "Our music".into() },
            state,
        }],
        any: true,
    };
    FakeBridgeHost::with_library(library)
}

/// The admin's library after its rename, with no change left to show.
pub fn renamed() -> FakeBridgeHost {
    let mut library = admins();
    library.library.name = Some("Our music".into());
    FakeBridgeHost::with_library(library)
}
