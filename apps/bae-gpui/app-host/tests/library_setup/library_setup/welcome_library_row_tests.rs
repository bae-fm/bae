use bae_gpui_bae_kit::{
    bridge_reset_words,
    bridge_words::{LibraryStateWords, Title},
    BridgeError, BridgeLibrary, BridgeLibraryState, BridgeStoredAt,
};
use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_test_support::for_each_case;

use crate::test_strings::english;

/// A library in `state`, as the welcome lists it.
fn welcome_library(state: BridgeLibraryState) -> BridgeLibrary {
    let mut library = FakeLibrary::new("library-1").library.clone();
    if matches!(state, BridgeLibraryState::NameUnreadable) {
        library.name = None;
    }
    library.state = state;
    library
}

fn line_under_the_name(state: BridgeLibraryState) {
    let opens = matches!(state, BridgeLibraryState::Openable { .. });
    let library = welcome_library(state);
    let line = library.state_line(&english());
    if opens {
        assert!(line.is_none());
    } else {
        assert!(line.is_some_and(|line| !line.is_empty()));
    }
    assert_eq!(library.is_openable(), opens);
}

for_each_case!(line_under_the_name:
    openable => BridgeLibraryState::Openable { storage: None },
    unreadable => BridgeLibraryState::Unreadable { error: BridgeError::config("settings") },
    name_unreadable => BridgeLibraryState::NameUnreadable,
    reset_unfinished => BridgeLibraryState::ResetUnfinished {
        from: BridgeStoredAt::Cloud,
        line: bridge_reset_words(BridgeStoredAt::Cloud).unfinished,
    },
    restore_unfinished => BridgeLibraryState::RestoreUnfinished {
        line_key: "core.error.replacement_unfinished.restore".into(),
    },
    deletion_unfinished => BridgeLibraryState::DeletionUnfinished {
        line_key: "core.error.deletion_unfinished".into(),
    },
);

#[gpui::test]
fn unreadable_name() {
    let strings = english();
    let library = welcome_library(BridgeLibraryState::NameUnreadable);
    assert!(library.name.is_none());
    assert_eq!(library.title(&strings), "Library that cannot be read");
    assert_eq!(library.state_line(&strings).as_deref(), Some(library.id.as_str()));
    assert!(!library.is_openable());
}
