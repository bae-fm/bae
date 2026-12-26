use bae_gpui_bae_kit::{diagnostics::BugReports, BridgeTrackChoice, BridgeTrackList};
use bae_gpui_services::drag_payload::{DragSession, TrackDragPayload};

#[test]
fn picks_and_list_round_trip() {
    let session = DragSession::default();
    let list = BridgeTrackList::Playlist { playlist_id: "playlist".into() };
    let track_ids = vec!["track-a".into(), "track-b".into()];
    let payload = TrackDragPayload::new(&session, track_ids.clone(), list.clone()).unwrap();
    assert_eq!(payload.choice(), &BridgeTrackChoice::Picked { list, track_ids });
}

#[test]
fn one_track_is_its_id() {
    let session = DragSession::default();
    let payload =
        TrackDragPayload::new(&session, vec!["track-a".into()], BridgeTrackList::Release).unwrap();
    assert_eq!(payload.choice(), &BridgeTrackChoice::Track { track_id: "track-a".into() });
}

#[test]
fn rejects_empty_picks() {
    let session = DragSession::default();
    assert!(TrackDragPayload::new(&session, Vec::new(), BridgeTrackList::Release).is_none());
}

#[test]
fn rejects_a_payload_from_a_closed_session() {
    use std::sync::Arc;

    use bae_gpui_bae_kit::{BridgeError, RecordingBugReporter};
    use bae_gpui_bae_kit_services::{Library, PreparedLibrary};
    use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};

    let session = DragSession::default();
    let payload =
        TrackDragPayload::new(&session, vec!["track-a".into()], BridgeTrackList::Release).unwrap();
    let host = FakeBridgeHost::empty_device();
    let mut library = FakeLibrary::new("library-1");
    library.tracks_of_choices = Some(Ok(vec!["track-a".into()]));
    let handle = host.prepared(Arc::new(library)).open(false).unwrap();
    let library = Library::new(handle, BugReports::new(Arc::new(RecordingBugReporter::default())));
    let calls = host.line.calls().len();
    let pending = payload.resolve(&session, &library);
    drop(session);
    assert_eq!(gpui::block_on(pending), Err(BridgeError::Cancelled));
    let replacement = DragSession::default();
    assert_eq!(
        gpui::block_on(payload.resolve(&replacement, &library)),
        Err(BridgeError::Cancelled)
    );
    assert_eq!(host.line.calls().len(), calls);
}
