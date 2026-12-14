use bae_bridge_shared::{
    BridgeCreditLine, BridgeDurationClock, BridgeDurationUnits, BridgeSideHeading,
};

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeTrackGroup {
    /// The side or disc that heads the group, when it has a heading.
    pub heading: Option<BridgeSideHeading>,
    pub tracks: Vec<BridgeTrack>,
    /// The group's playing time when the list shows it beside the release's.
    pub total_duration: Option<BridgeDurationUnits>,
    /// The index in `tracks` of the first track in the second column, or
    /// none when one column holds every track.
    pub second_column_start: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeTrack {
    pub id: String,
    pub title: String,
    /// The track length as a clock label's fields ("3:07"). Core-rendered at
    /// conversion so a track row reads a field instead of an FFI call; the UI
    /// formats the fields for its locale.
    pub duration_clock: BridgeDurationClock,
    /// The artist to show on the track row, or `None` for none. Core sets it
    /// only for a compilation, where the album header names no single artist;
    /// on a single-artist album the row would only repeat the header. The UI
    /// renders it when present rather than deciding for itself.
    pub display_artist: Option<BridgeCreditLine>,
    /// Core-rendered position string: "A1"/"3"/"5", or the stable prefix
    /// when the source has no track number.
    pub position_text: String,
    /// How the track's row shows this person's rating of it.
    pub rating: crate::types::BridgeTrackRating,
}

impl BridgeTrack {
    /// The track `raw` as its page's row shows it. On a compilation each row
    /// carries its own artist, because the album header names no single one;
    /// on a single-artist album the row would only repeat the header, so it
    /// shows none.
    pub(crate) fn from_raw(raw: bae_records::DbTrackWithPeople, is_compilation: bool) -> Self {
        BridgeTrack {
            display_artist: is_compilation
                .then(|| bae_records::credits::library_line(&raw.shown_people)),
            duration_clock: bae_bridge_shared::BridgeDurationClock::of_length(raw.duration_ms),
            position_text: raw.position.text(),
            rating: crate::types::BridgeTrackRating::from_core(raw.rating),
            id: raw.id,
            title: raw.title,
        }
    }
}

impl BridgeTrackGroup {
    /// The group `raw`, whose tracks show an artist each when the album is a
    /// compilation.
    pub(crate) fn from_raw(raw: bae_records::DbTrackGroup, is_compilation: bool) -> Self {
        BridgeTrackGroup {
            heading: raw.heading.map(bae_bridge_shared::BridgeSideHeading::from_core),
            tracks: raw
                .tracks
                .into_iter()
                .map(|track| BridgeTrack::from_raw(track, is_compilation))
                .collect(),
            total_duration: raw
                .displayed_duration_ms
                .and_then(bae_util::duration::DurationUnits::from_millis)
                .map(bae_bridge_shared::BridgeDurationUnits::from_core),
            second_column_start: raw.second_column_start,
        }
    }
}

#[cfg(test)]
#[path = "tracks_tests.rs"]
mod tests;
