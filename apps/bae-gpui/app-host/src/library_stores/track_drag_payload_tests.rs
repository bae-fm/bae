use bae_gpui_bae_kit::{BridgeTrackChoice, BridgeTrackList};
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
    use bae_gpui_bae_kit::BridgeError;
    use bae_gpui_fake_core::{FakeTrackLists, OwedAnswers};

    let session = DragSession::default();
    let payload =
        TrackDragPayload::new(&session, vec!["track-a".into()], BridgeTrackList::Release).unwrap();
    let line = OwedAnswers::default();
    let reads = FakeTrackLists {
        line: line.clone(),
        range: Err(BridgeError::internal("The test did not request a range")),
        ordered: Err(BridgeError::internal("The test did not request order")),
        resolved: Ok(vec!["track-a".into()]),
    };
    let pending = payload.resolve(&session, &reads);
    drop(session);
    assert_eq!(gpui::block_on(pending), Err(BridgeError::Cancelled));
    let replacement = DragSession::default();
    assert_eq!(gpui::block_on(payload.resolve(&replacement, &reads)), Err(BridgeError::Cancelled));
    assert!(line.calls().is_empty());
}
