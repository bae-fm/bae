//! Track rows and their menus.

mod credit_section;
mod followed_credits;
mod heart_menu_item;
mod people_text;
mod playlists_add_to_playlist;
mod rate_menu;
mod row_save;
mod track_credits;
mod track_lead;
mod track_menu;
mod track_row;
mod track_save_as;
mod track_save_panel;

pub use credit_section::{name_cell, GpuiCreditSection};
pub use followed_credits::{
    close_then_open, read_failure, receive_followed, CloseCredits, CreditsParts,
};
pub use heart_menu_item::{HeartMenuItem, SetHearted};
pub use people_text::{GpuiPeopleText, OpenLink};
pub use playlists_add_to_playlist::{
    AddToPlaylist, GpuiPlaylistsAddToPlaylist, NewPlaylist, ShowReadFailure, TrackPlaylistChoices,
};
pub use rate_menu::{Rate, RateMenu};
pub use row_save::{RowSaveSource, TrackSaves};
pub use track_credits::{GpuiTrackCredits, GpuiTrackCreditsFace, OpenWork};
pub use track_lead::{GpuiTrackLead, TrackLeadActions};
pub use track_menu::{ChooseTrackCommand, MenuTracks, TrackCommand, TrackMenu, TrackRemoval};
pub use track_row::{
    GpuiTrackRow, TrackRowLead, TrackRowLift, TrackRowListed, TrackRowPlace, TrackRowRemove,
};
pub use track_save_as::{ChooseSaveFile, SaveFailed, SaveFailure, TrackSaveAs};
