use bae_gpui_bae_kit::{
    bridge_words::{LibraryStateWords, Title},
    BridgeError, BridgeLibrary, BridgeLibraryState, BridgeReplacedBy,
};
use bae_gpui_fake_core::FakeLibrary;

use crate::test_strings::english;

/// One library in each state the welcome lists, two of which open.
fn welcome_libraries() -> Vec<BridgeLibrary> {
    [
        BridgeLibraryState::Openable { storage: None },
        BridgeLibraryState::Openable { storage: None },
        BridgeLibraryState::Unreadable { error: BridgeError::config("settings") },
        BridgeLibraryState::NameUnreadable,
        BridgeLibraryState::ReplacementUnfinished {
            by: BridgeReplacedBy::Reset,
            line_key: "core.error.replacement_unfinished.reset".into(),
        },
        BridgeLibraryState::DeletionUnfinished {
            line_key: "core.error.deletion_unfinished".into(),
        },
    ]
    .into_iter()
    .map(|state| {
        let mut library = FakeLibrary::new("library-1").library.clone();
        if matches!(state, BridgeLibraryState::NameUnreadable) {
            library.name = None;
        }
        library.state = state;
        library
    })
    .collect()
}

#[gpui::test]
fn line_under_the_name() {
    let strings = english();
    let libraries = welcome_libraries();
    for library in &libraries {
        match library.state {
            BridgeLibraryState::Openable { .. } => assert!(library.state_line(&strings).is_none()),
            _ => assert!(library.state_line(&strings).is_some_and(|line| !line.is_empty())),
        }
    }
    assert_eq!(libraries.iter().filter(|library| library.is_openable()).count(), 2);
}

#[gpui::test]
fn unreadable_name() {
    let strings = english();
    let library = welcome_libraries()
        .into_iter()
        .find(|library| matches!(library.state, BridgeLibraryState::NameUnreadable))
        .unwrap();
    assert!(library.name.is_none());
    assert_eq!(library.title(&strings), "Library that cannot be read");
    assert_eq!(library.state_line(&strings).as_deref(), Some(library.id.as_str()));
    assert!(!library.is_openable());
}
