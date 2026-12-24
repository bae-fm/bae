//! The windows beside the main one, and the sheet that renames the library.

mod companion_window_tests;
mod sheet_cancel_interaction_tests;

use std::sync::Arc;

use bae_gpui::RootView;
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    BridgeHeldStorageSelection, BridgeStorageRowStatus, BridgeStorageSelection,
    BridgeStorageSoleRelease,
};
use bae_gpui_fake_core::{fake_storage_row, FakeLibrary};

use crate::FakeApp;

const RELEASE: &str = "release-1";
const RELEASE_TITLE: &str = "Low Tide Hours";

/// A second library, which a test switches to.
fn second_library() -> FakeLibrary {
    let mut library = FakeLibrary::new("library-2");
    library.library.name = Some("Second Home".into());
    library
}

/// `library` with one release, `title`, in its storage list, which a menu can save.
pub(crate) fn with_a_release(mut library: FakeLibrary, title: &'static str) -> FakeLibrary {
    library.storage = Some(Arc::new(move |storage| {
        let mut row =
            fake_storage_row(RELEASE, title, "Test Artist", BridgeStorageRowStatus::InStorage);
        row.release.storage_actions = Vec::new();
        storage.rows = vec![row];
        storage.selections = Some(Arc::new(move |ids| BridgeStorageSelection {
            asked: ids.to_vec(),
            held: Some(BridgeHeldStorageSelection {
                release_ids: ids.to_vec(),
                release_count: 1,
                sole: Some(BridgeStorageSoleRelease {
                    release_id: RELEASE.into(),
                    album_title: title.into(),
                }),
                actions: Vec::new(),
                cancel_only: false,
            }),
        }));
    }));
    library
}

fn settings(app: &mut FakeApp) -> HarnessWindow {
    app.open_companion(RootView::show_settings)
}

fn storage_manager(app: &mut FakeApp) -> HarnessWindow {
    app.open_companion(RootView::show_storage_manager)
}

fn says(window: &mut HarnessWindow, words: &str) -> bool {
    window.painted_words().iter().any(|painted| painted == words)
}
