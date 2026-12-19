//! The track playback names, which each list that marks the current track
//! joins to its rows by the row's track.

// The track playback names, while it names one, and its state.
coven::fragment!(
    CurrentTrackMark { current_state: bae_playback::tables::now::CurrentTrackState },
    r#"
    SELECT current.current_track_id, current.current_state
    FROM @bae_playback::tables::now::CurrentTrack AS current
"#
);

/// What playback does with a row's track, when `mark`, the current track
/// joined to the row by its track, names it; `None` for a row whose track is
/// not the current track.
pub fn state(mark: Option<CurrentTrackMark>) -> Option<crate::BridgeCurrentTrackState> {
    mark.map(|mark| crate::BridgeCurrentTrackState::from_core(mark.current_state))
}

/// What playback does with the track `track_id`, when `mark`, the current
/// track joined to a document of several tracks, names it; `None` for every
/// other track.
pub fn state_of_track(
    mark: Option<&CurrentTrackMark>,
    track_id: &str,
) -> Option<crate::BridgeCurrentTrackState> {
    match mark {
        Some(mark) if mark.current_track_id == track_id => {
            Some(crate::BridgeCurrentTrackState::from_core(mark.current_state))
        }
        _ => None,
    }
}
