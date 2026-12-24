//! What the Automatic section shows, read off the identify state.

use bae_gpui_bae_kit::{BridgeIdentifyState, BridgeInternalFailure, BridgeShownIdentifyState};

/// What the section shows under its band of identifiers, or instead of one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FindOnlineResultArea<'a> {
    /// A lookup is under way: the band, with the matches landed so far beneath it.
    Identifying,
    /// Identification has matches to offer.
    Matches,
    /// Identification ran and no catalog knew the folder's signals.
    NoMatch,
    /// The folder has nothing to look up and nothing to offer.
    NoClues,
    /// The folder has catalog numbers to turn on and nothing else to look up: the band's chips.
    AwaitingCatalogNumber,
    /// A lookup failed and the ones that answered found nothing: the band's failed cells, and a
    /// line for each failure no cell shows.
    Failures,
    /// bae broke on its own side and the run ended there.
    Error(&'a BridgeInternalFailure),
    /// No lookup has been asked for.
    NotStarted,
    /// Waiting on the identification queue for its run.
    Queued,
    /// The read of what identification is doing has not answered, so the section draws nothing.
    NotRead,
}

impl<'a> FindOnlineResultArea<'a> {
    /// `state` is what the runtime read answered, and `has_groups` whether it says the state has
    /// any match card.
    pub(crate) fn of(state: Option<&'a BridgeShownIdentifyState>, has_groups: bool) -> Self {
        let state = match state {
            None => return Self::NotRead,
            Some(BridgeShownIdentifyState::Queued) => return Self::Queued,
            Some(BridgeShownIdentifyState::State { state }) => state,
        };
        match state {
            BridgeIdentifyState::Idle => Self::NotStarted,
            BridgeIdentifyState::Triangulating { .. } => Self::Identifying,
            BridgeIdentifyState::Found { .. } if has_groups => Self::Matches,
            BridgeIdentifyState::Found { .. } | BridgeIdentifyState::NotFoundAnywhere { .. } => {
                Self::NoMatch
            }
            BridgeIdentifyState::ManualOnly { run: None, .. } => Self::NoClues,
            BridgeIdentifyState::ManualOnly { run: Some(_), .. } => Self::AwaitingCatalogNumber,
            BridgeIdentifyState::Error { failure } => Self::Error(failure),
            // One catalog failing leaves the others' matches standing, which show with the
            // failure named under them.
            BridgeIdentifyState::Failed { .. } if has_groups => Self::Matches,
            BridgeIdentifyState::Failed { .. } => Self::Failures,
        }
    }
}
