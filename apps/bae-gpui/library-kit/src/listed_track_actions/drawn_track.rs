//! What a track's row draws of the person's picks and the track's rating.

use bae_gpui_bae_kit::BridgeTrackRating;
use bae_gpui_bae_kit_services::{LibraryCalls, LibrarySessionHandle};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::App;

use super::ListedTrackActions;

/// What a track's row drew last. Each change says whether the row draws another thing now.
pub struct DrawnTrack {
    /// The tracks an action on the row runs on.
    pub targets: Vec<String>,
    /// Whether the row is picked.
    pub picked: bool,
    pub rating: BridgeTrackRating,
}

impl DrawnTrack {
    /// What the row of `track` draws first, whose read holds `rating`.
    pub fn new<H, C, E>(
        actions: &ListedTrackActions<H, C, E>,
        track: &str,
        rating: BridgeTrackRating,
        cx: &App,
    ) -> Self
    where
        H: LibrarySessionHandle + LibraryCalls,
        C: OutputCalls,
        E: TrackSave,
    {
        let ui = actions.ui().read(cx);
        Self {
            targets: ui.track_targets(track, cx),
            picked: ui.picked_tracks(cx).contains(track),
            rating: actions.shown_rating(track, rating, cx),
        }
    }

    /// Follow a change of the picks.
    pub fn follow_picks<H, C, E>(
        &mut self,
        actions: &ListedTrackActions<H, C, E>,
        track: &str,
        cx: &App,
    ) -> bool
    where
        H: LibrarySessionHandle + LibraryCalls,
        C: OutputCalls,
        E: TrackSave,
    {
        let ui = actions.ui().read(cx);
        let picked = ui.picked_tracks(cx).contains(track);
        let targets = ui.track_targets(track, cx);
        let changed = picked != self.picked || targets != self.targets;
        self.picked = picked;
        self.targets = targets;
        changed
    }

    /// Follow a change of the track's rating, in its read or in a heart just chosen.
    pub fn follow_rating<H, C, E>(
        &mut self,
        actions: &ListedTrackActions<H, C, E>,
        track: &str,
        rating: BridgeTrackRating,
        cx: &App,
    ) -> bool
    where
        H: LibrarySessionHandle + LibraryCalls,
        C: OutputCalls,
        E: TrackSave,
    {
        let rating = actions.shown_rating(track, rating, cx);
        let changed = rating != self.rating;
        self.rating = rating;
        changed
    }
}
