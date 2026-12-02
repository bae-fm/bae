//! The tracks of a list a person picks from, in the order the list shows
//! them: what a shift-click picks between two rows, and what an action on
//! several picked tracks takes them in.

use super::*;
use std::collections::HashSet;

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
    ComposerCredits { artist_id: String },
}

impl LibraryViews {
    /// The tracks of `list` in the order its screen shows them.
    pub async fn list_track_ids(&self, list: TrackListScope) -> Result<Vec<String>, DbError> {
        match list {
            TrackListScope::Playlist { playlist_id } => self.playlist_track_ids(playlist_id).await,
            TrackListScope::UpNext => {
                bae_playback::tables::queue_reads::up_next_track_ids(&self.store).await
            }
            TrackListScope::Upcoming => {
                bae_playback::tables::queue_reads::upcoming_track_ids(&self.store).await
            }
            TrackListScope::History(filter) => self.history_track_ids(filter).await,
            TrackListScope::Search(query) => self.search_track_ids(&query).await,
            TrackListScope::Work { work_id } => self.work_track_ids(work_id).await,
            TrackListScope::ComposerCredits { artist_id } => {
                self.composer_credit_track_ids(artist_id).await
            }
        }
    }
}

/// The tracks of `list` from the first row of `anchor` to the first row of
/// `target`, both included, in the list's order whichever of them comes first.
/// The function returns only `target` when the list lacks `anchor`, and
/// nothing when it lacks `target`.
pub fn range_between(list: &[String], anchor: &str, target: &str) -> Vec<String> {
    let Some(to) = list.iter().position(|id| id == target) else {
        return Vec::new();
    };
    let Some(from) = list.iter().position(|id| id == anchor) else {
        return vec![target.to_string()];
    };
    let (first, last) = (from.min(to), from.max(to));
    let mut range = Vec::new();
    for id in &list[first..=last] {
        if !range.contains(id) {
            range.push(id.clone());
        }
    }
    range
}

/// The picked tracks `list` has, each once at its first row, in the list's
/// order. A pick the list lacks is not among them.
pub fn picked_in_list_order(list: &[String], picked: &[String]) -> Vec<String> {
    let wanted: HashSet<&String> = picked.iter().collect();
    let mut seen = HashSet::new();
    list.iter().filter(|id| wanted.contains(id) && seen.insert(*id)).cloned().collect()
}

#[cfg(test)]
#[path = "track_lists_tests.rs"]
mod tests;
