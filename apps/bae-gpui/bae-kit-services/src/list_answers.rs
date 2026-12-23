//! A bridge component answers the windows of all its lists in one enum, and their counts in one
//! record whose extra is another. Each read takes its own list's answer out of them.

use bae_bridge::{BridgeHistoryPlay, BridgeList, BridgeListCountExtra, BridgeListRows};
use bae_bridge_albums::{BridgeAlbumsListCountExtra, BridgeAlbumsListRows};
use bae_bridge_people::{
    BridgeArtistSearchResult, BridgeMergeCandidate, BridgePeopleListRows, BridgePersonMember,
    BridgePersonWork,
};
use bae_bridge_shared::{BridgeAlbumAppearance, BridgeArtistSummary, BridgeComposerSummary};
use bae_bridge_transfers::{
    BridgeStorageRow, BridgeTransfersList, BridgeTransfersListCountExtra, BridgeTransfersListRows,
};
use bae_gpui_bae_kit::{
    diagnostics::report_bug, BridgeAlbumSearchResult, BridgeError, BugReporter,
};

use crate::AlbumGridFacts;

/// A list read's own rows or count, or none when it answered another list's. That is a bug in the
/// bridge: it goes to `reporter`, and the read fails with it.
pub(crate) fn own_answer<Answer>(
    answer: Option<Answer>,
    operation: &str,
    reporter: &dyn BugReporter,
) -> Result<Answer, BridgeError> {
    answer.ok_or_else(|| {
        let detail = "The read answered another list's rows or count";
        report_bug(reporter, operation, detail, detail);
        BridgeError::internal(detail)
    })
}

/// Whether a count's extra is the kind that `list`'s count carries.
pub(crate) fn counts_history(list: &BridgeList, extra: &BridgeListCountExtra) -> bool {
    match list {
        BridgeList::History { .. } => matches!(extra, BridgeListCountExtra::History { .. }),
    }
}

/// The album grid's facts out of its count's, or none when the count carries another list's.
pub(crate) fn album_grid_facts(extra: BridgeAlbumsListCountExtra) -> Option<AlbumGridFacts> {
    match extra {
        BridgeAlbumsListCountExtra::AlbumGrid {
            grouped,
            every_card_shows_artist_line,
            can_shuffle,
        } => Some(AlbumGridFacts { grouped, every_card_shows_artist_line, can_shuffle }),
        BridgeAlbumsListCountExtra::None => None,
    }
}

/// The count of the artists' and composers' lists carries no facts, and this answers none when it
/// carries another list's.
pub(crate) fn no_facts(extra: BridgeAlbumsListCountExtra) -> Option<()> {
    matches!(extra, BridgeAlbumsListCountExtra::None).then_some(())
}

/// Whether a count's extra is the kind that `list`'s count carries.
pub(crate) fn counts_transfers(
    list: &BridgeTransfersList,
    extra: &BridgeTransfersListCountExtra,
) -> bool {
    match list {
        BridgeTransfersList::Downloads => matches!(extra, BridgeTransfersListCountExtra::None),
        BridgeTransfersList::Storage { .. } | BridgeTransfersList::PhoneReleases { .. } => {
            matches!(extra, BridgeTransfersListCountExtra::Storage { .. })
        }
    }
}

pub(crate) fn history(rows: BridgeListRows) -> Option<Vec<BridgeHistoryPlay>> {
    match rows {
        BridgeListRows::History { rows } => Some(rows),
        BridgeListRows::SearchAlbums { .. } => None,
    }
}

pub(crate) fn search_albums(rows: BridgeListRows) -> Option<Vec<BridgeAlbumSearchResult>> {
    match rows {
        BridgeListRows::SearchAlbums { rows } => Some(rows),
        BridgeListRows::History { .. } => None,
    }
}

pub(crate) fn albums(rows: BridgeAlbumsListRows) -> Option<Vec<BridgeAlbumAppearance>> {
    match rows {
        BridgeAlbumsListRows::Albums { rows } => Some(rows),
        _ => None,
    }
}

pub(crate) fn artists(rows: BridgeAlbumsListRows) -> Option<Vec<BridgeArtistSummary>> {
    match rows {
        BridgeAlbumsListRows::Artists { rows } => Some(rows),
        _ => None,
    }
}

pub(crate) fn composers(rows: BridgeAlbumsListRows) -> Option<Vec<BridgeComposerSummary>> {
    match rows {
        BridgeAlbumsListRows::Composers { rows } => Some(rows),
        _ => None,
    }
}

pub(crate) fn storage(rows: BridgeTransfersListRows) -> Option<Vec<BridgeStorageRow>> {
    match rows {
        BridgeTransfersListRows::Storage { rows } => Some(rows),
        _ => None,
    }
}

pub(crate) fn artist_search(rows: BridgePeopleListRows) -> Option<Vec<BridgeArtistSearchResult>> {
    match rows {
        BridgePeopleListRows::ArtistSearch { rows } => Some(rows),
        _ => None,
    }
}

pub(crate) fn person_albums(rows: BridgePeopleListRows) -> Option<Vec<BridgeAlbumAppearance>> {
    match rows {
        BridgePeopleListRows::Albums { rows } => Some(rows),
        _ => None,
    }
}

pub(crate) fn person_members(rows: BridgePeopleListRows) -> Option<Vec<BridgePersonMember>> {
    match rows {
        BridgePeopleListRows::PersonMembers { rows } => Some(rows),
        _ => None,
    }
}

pub(crate) fn person_works(rows: BridgePeopleListRows) -> Option<Vec<BridgePersonWork>> {
    match rows {
        BridgePeopleListRows::PersonWorks { rows } => Some(rows),
        _ => None,
    }
}

pub(crate) fn merge_candidates(rows: BridgePeopleListRows) -> Option<Vec<BridgeMergeCandidate>> {
    match rows {
        BridgePeopleListRows::PersonMerge { rows } => Some(rows),
        _ => None,
    }
}

#[cfg(test)]
#[path = "list_answers_tests.rs"]
mod tests;
