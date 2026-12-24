use bae_bridge_import::{BridgePaneCommand, BridgePaneFailure};
use bae_bridge_shared::{BridgeError, BridgeErrorCategory};

use super::{strings, LocalizedFailure};
use crate::strings::Strings;

fn refused() -> BridgeError {
    BridgeError::Diagnostic {
        category: BridgeErrorCategory::CandidateImportInProgress,
        detail: "the import is already running".into(),
    }
}

fn line(command: BridgePaneCommand, strings: &Strings) -> String {
    BridgePaneFailure { command, error: refused() }.localized_line(strings).expect("pane failure")
}

#[test]
fn import_commands_state_why() {
    let strings = strings("en-US");
    let why = refused().localized_line(&strings).expect("reason");
    assert!(!why.is_empty());
    assert_eq!(line(BridgePaneCommand::Import, &strings), why);
}

#[test]
fn choice_changes_say_what_changed() {
    let strings = strings("en-US");
    let why = refused().localized_line(&strings).expect("reason");
    assert_eq!(
        line(BridgePaneCommand::ChangeLookups, &strings),
        format!("Could not change what identification looks up: {why}")
    );
    assert_eq!(
        line(BridgePaneCommand::ChangeSearchWords, &strings),
        format!("Could not change what identification searches by: {why}")
    );
    assert_eq!(
        line(BridgePaneCommand::ChangeAgreements, &strings),
        format!("Could not change what counts as an agreement: {why}")
    );
}

#[test]
fn reading_file_tags_says_so() {
    let strings = strings("en-US");
    let why = refused().localized_line(&strings).expect("reason");
    assert_eq!(
        line(BridgePaneCommand::ReadFileTags, &strings),
        format!("Could not read file tags: {why}")
    );
}

#[test]
fn the_shown_failure_keeps_its_cause() {
    let strings = strings("en-US");
    let error = BridgeError::Diagnostic {
        category: BridgeErrorCategory::Database,
        detail: "the lookups could not be saved".into(),
    };
    let failure = BridgePaneFailure { command: BridgePaneCommand::ChangeLookups, error };

    let shown = failure.display_error(&strings).expect("pane failure");

    assert_eq!(Some(shown.line), failure.localized_line(&strings));
    assert_eq!(shown.detail.as_deref(), Some("the lookups could not be saved"));
}
