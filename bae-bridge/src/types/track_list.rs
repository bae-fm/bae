//! The lists of tracks a person picks from.

use crate::BridgeError;

/// The list a person picks tracks in. Core reads the range a shift-click
/// picks and the order an action takes several picked tracks in from the
/// list, in the order the list shows its rows. A list is a value, not a type
/// of its own, because the bridge exports no generics.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeTrackList {
    /// An album's page, which lists its tracks in their release's order.
    Release,
    /// The entries of the playlist `playlist_id`.
    Playlist { playlist_id: String },
    /// The entries of Up Next.
    UpNext,
    /// The context lane's rows after the playing track.
    Upcoming,
    /// History's plays: everyone's, or those of the person whose member id
    /// `member` names.
    History { member: Option<String> },
    /// The tracks the library search for `query` finds.
    Search { query: String },
    /// The tracks that perform the work `work_id`.
    Work { work_id: String },
    /// The unlinked track credits of the composer `person_id`'s page.
    ComposerCredits { person_id: String },
}

impl BridgeTrackList {
    pub(crate) fn into_core(self) -> Result<bae_app::PickList, BridgeError> {
        use bae_views::track_lists::TrackListScope;
        let scope = match self {
            Self::Release => return Ok(bae_app::PickList::Release),
            Self::Playlist { playlist_id } => TrackListScope::Playlist { playlist_id },
            Self::UpNext => TrackListScope::UpNext,
            Self::Upcoming => TrackListScope::Upcoming,
            Self::History { member } => {
                TrackListScope::History(crate::BridgeList::history_filter(member)?)
            }
            Self::Search { query } => TrackListScope::Search(
                crate::BridgeList::search_query(&query)
                    .ok_or_else(|| BridgeError::config("a blank search lists no tracks"))?,
            ),
            Self::Work { work_id } => TrackListScope::Work { work_id },
            Self::ComposerCredits { person_id } => TrackListScope::ComposerCredits { person_id },
        };
        Ok(bae_app::PickList::Scope(scope))
    }
}

impl<E> From<bae_app::PickedTracksError<E>> for BridgeError
where
    BridgeError: From<E>,
{
    fn from(error: bae_app::PickedTracksError<E>) -> Self {
        match error {
            bae_app::PickedTracksError::Order(error) => error.into(),
            bae_app::PickedTracksError::Action(error) => error.into(),
        }
    }
}
