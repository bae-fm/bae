use std::any::Any;

use bae_gpui_bae_kit::{BridgeTrackChoice, BridgeTrackList};
use bae_gpui_services::drag_payload::{AlbumDragPayload, DragSession, TrackDragPayload};

#[test]
fn album_ids_round_trip() {
    let session = DragSession::default();
    let albums = vec!["album-a".to_owned(), "album-b".to_owned()];
    let payload: Box<dyn Any> =
        Box::new(AlbumDragPayload::new(&session, albums.clone(), Vec::new(), false).unwrap());
    let payload = payload.downcast::<AlbumDragPayload>().unwrap();
    assert_eq!(payload.choice(), &BridgeTrackChoice::Albums { album_ids: albums });
}

#[test]
fn a_track_id_is_no_album_drag() {
    let session = DragSession::default();
    let payload: Box<dyn Any> = Box::new(
        TrackDragPayload::new(&session, vec!["track-a".into()], BridgeTrackList::Release).unwrap(),
    );
    assert!(payload.downcast::<AlbumDragPayload>().is_err());
}
