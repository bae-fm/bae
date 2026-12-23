//! Track rows and their menus.

mod heart_menu_item;
mod playlists_add_to_playlist;
mod rate_menu;
mod track_lead;
mod track_menu;
mod track_row;
mod track_save_as;
mod track_save_panel;

pub use heart_menu_item::{HeartMenuItem, SetHearted};
pub use playlists_add_to_playlist::{
    AddToPlaylist, GpuiPlaylistsAddToPlaylist, NewPlaylist, TrackPlaylistChoices,
};
pub use rate_menu::{Rate, RateMenu};
pub use track_lead::{GpuiTrackLead, TrackLeadActions};
pub use track_menu::{ChooseTrackCommand, MenuTracks, TrackCommand, TrackMenu, TrackRemoval};
pub use track_row::{
    GpuiTrackRow, TrackRowLead, TrackRowLift, TrackRowListed, TrackRowPlace, TrackRowRemove,
};
pub use track_save_as::{ChooseSaveFile, SaveDialogAnswer, SaveFailed, SaveFailure, TrackSaveAs};
