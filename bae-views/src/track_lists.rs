//! The tracks of a list a person picks from, in the order the list shows
//! them: what a shift-click picks between two rows, and what an action on
//! several picked tracks takes them in. Each list's SQL ranks its rows in its
//! own order, and the reads here return the range or the picks from that rank.

use super::*;

/// The tracks `rows` name, in the order the read returned them.
macro_rules! track_ids {
    ($rows:expr) => {
        $rows.into_iter().map(|row| row.track_id).collect::<Vec<String>>()
    };
}
pub(crate) use track_ids;

/// A list of tracks that a screen shows in an order of its own: each read
/// gives its tracks in that order, a track once for each row it is in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackListScope {
    /// The entries of a playlist's page.
    Playlist { playlist_id: String },
    /// The entries of Up Next.
    UpNext,
    /// The context lane's rows after the playing one.
    Upcoming,
    /// The plays of History under a filter.
    History(crate::history::HistoryFilter),
    /// The tracks a library search finds.
    Search(crate::LibrarySearchQuery),
    /// The tracks that perform a work.
    Work { work_id: String },
    /// The unlinked track credits of a composer's page.
    ComposerCredits { person_id: String },
}

impl LibraryViews {
    /// The tracks of `list` from the first row of `anchor` to the first row of
    /// `target`, both included, in the list's order whichever of them comes
    /// first, each track once. The read returns only `target` when the list
    /// lacks `anchor`, and nothing when it lacks `target`.
    pub async fn list_track_range(
        &self,
        list: TrackListScope,
        anchor: String,
        target: String,
    ) -> Result<Vec<String>, DbError> {
        match list {
            TrackListScope::Playlist { playlist_id } => {
                self.playlist_track_range(playlist_id, anchor, target).await
            }
            TrackListScope::UpNext => {
                bae_playback::tables::queue_reads::up_next_track_range(&self.store, anchor, target)
                    .await
            }
            TrackListScope::Upcoming => {
                bae_playback::tables::queue_reads::upcoming_track_range(&self.store, anchor, target)
                    .await
            }
            TrackListScope::History(filter) => {
                self.history_track_range(filter, anchor, target).await
            }
            TrackListScope::Search(query) => self.search_track_range(&query, anchor, target).await,
            TrackListScope::Work { work_id } => {
                self.work_track_range(work_id, anchor, target).await
            }
            TrackListScope::ComposerCredits { person_id } => {
                self.composer_credit_track_range(person_id, anchor, target).await
            }
        }
    }

    /// The tracks of `picked` that `list` shows, each once, in the list's
    /// order. A pick the list does not show is not among them.
    pub async fn list_picked_tracks(
        &self,
        list: TrackListScope,
        picked: Vec<String>,
    ) -> Result<Vec<String>, DbError> {
        match list {
            TrackListScope::Playlist { playlist_id } => {
                self.playlist_picked_tracks(playlist_id, picked).await
            }
            TrackListScope::UpNext => {
                bae_playback::tables::queue_reads::up_next_picked_tracks(&self.store, picked).await
            }
            TrackListScope::Upcoming => {
                bae_playback::tables::queue_reads::upcoming_picked_tracks(&self.store, picked).await
            }
            TrackListScope::History(filter) => self.history_picked_tracks(filter, picked).await,
            TrackListScope::Search(query) => self.search_picked_tracks(&query, picked).await,
            TrackListScope::Work { work_id } => self.work_picked_tracks(work_id, picked).await,
            TrackListScope::ComposerCredits { person_id } => {
                self.composer_credit_picked_tracks(person_id, picked).await
            }
        }
    }
}
