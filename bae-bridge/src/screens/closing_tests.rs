//! A library's close writing its steps into the stream the app reads.

use super::*;

/// Closing a library writes each step as it starts, in order, and the
/// stream holds nothing once the close ends.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn a_close_writes_each_step_it_runs() {
    let root = bae_util::test_files::TestFolder::new();
    let host = crate::handle::tests::test_host(root.path());
    let caller = tokio::runtime::Runtime::new().unwrap();
    let opened = crate::handle::tests::create_opened_library(&host, &caller, "Closed Library");
    let app = opened.open(false).unwrap();
    let closing = BridgeLibraryClosing::new(host);
    let stream = closing.feed_closing_steps();

    app.close_library(Some(closing.clone())).unwrap();

    let mut expected = Vec::new();
    #[cfg(desktop)]
    expected.push(Some(BridgeClosingStep::StoppingServers));
    expected.push(Some(BridgeClosingStep::StoppingPlayback));
    #[cfg(desktop)]
    expected.push(Some(BridgeClosingStep::StoppingImports));
    expected.extend([
        Some(BridgeClosingStep::FinishingWork),
        Some(BridgeClosingStep::ClosingStore),
        None,
    ]);
    assert_eq!(closing.written(), expected);
    assert_eq!(stream.latest(Vec::new()), None);
}

/// Removing a library that isn't open writes each step as it starts, in order,
/// from stopping its services to deleting its files, and the stream holds
/// nothing once the removal ends.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn a_removal_writes_each_step_it_runs() {
    let root = bae_util::test_files::TestFolder::new();
    let host = crate::handle::tests::test_host(root.path());
    let caller = tokio::runtime::Runtime::new().unwrap();
    let opened = crate::handle::tests::create_opened_library(&host, &caller, "Removed Library");
    let id = opened.library_id();
    opened.open(false).unwrap().close_library(None).unwrap();
    let opening = crate::BridgeLibraryOpening::new(host.clone());
    let closing = BridgeLibraryClosing::new(host.clone());
    let stream = closing.feed_closing_steps();

    let removal =
        caller.block_on(host.remove_closed_library(id, opening, closing.clone())).unwrap();

    assert!(matches!(removal, crate::BridgeLibraryRemoval::Removed));
    let mut expected = Vec::new();
    #[cfg(desktop)]
    expected.push(Some(BridgeClosingStep::StoppingServers));
    expected.push(Some(BridgeClosingStep::StoppingPlayback));
    #[cfg(desktop)]
    expected.push(Some(BridgeClosingStep::StoppingImports));
    expected.extend([
        Some(BridgeClosingStep::FinishingWork),
        Some(BridgeClosingStep::LeavingLibrary),
        Some(BridgeClosingStep::DeletingFiles),
        None,
    ]);
    // The step deleting files is written again as its count grows.
    let mut written = closing.written();
    written.dedup();
    assert_eq!(written, expected);
    assert_eq!(stream.latest(Vec::new()), None);
}

/// Removing a library without opening it writes leaving it as that starts,
/// then deleting its files as their count grows, and the stream holds nothing once the removal ends.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn an_unopened_removal_writes_each_step_it_runs() {
    let root = bae_util::test_files::TestFolder::new();
    let host = crate::handle::tests::test_host(root.path());
    let caller = tokio::runtime::Runtime::new().unwrap();
    let opened = crate::handle::tests::create_opened_library(&host, &caller, "Unopened Library");
    let id = opened.library_id();
    drop(opened);
    let closing = BridgeLibraryClosing::new(host.clone());
    let stream = closing.feed_closing_steps();

    let removal =
        caller.block_on(host.remove_unopenable_library(id, Some(closing.clone()))).unwrap();

    assert!(matches!(removal, crate::BridgeLibraryRemoval::Removed));
    let mut written = closing.written();
    written.dedup();
    assert_eq!(
        written,
        [Some(BridgeClosingStep::LeavingLibrary), Some(BridgeClosingStep::DeletingFiles), None,]
    );
    assert_eq!(stream.latest(Vec::new()), None);
}
