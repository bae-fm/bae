use super::*;

/// The playing track's held stretches are held under its track's key, and
/// nothing is held while no track plays.
#[test]
fn a_tracks_held_stretches_are_held_under_its_track() {
    let held = track_buffered_held(Some(bae_playback::TrackBuffered {
        track_id: "track-1".into(),
        ranges: vec![bae_playback::TrackSpan { start: 0.0, end: 0.25 }],
    }));
    assert_eq!(
        held,
        HashMap::from([(
            b"track-1".to_vec(),
            BridgeTrackBuffered { ranges: vec![BridgeTrackSpan { start: 0.0, end: 0.25 }] },
        )])
    );
    assert!(track_buffered_held(None).is_empty());
}
