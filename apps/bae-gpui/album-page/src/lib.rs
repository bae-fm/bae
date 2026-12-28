//! The album page.

mod album_header;
mod album_menu;
mod album_panel;
mod album_panel_container;
mod album_storage;
mod details_credits;
mod lacked_album;
mod release_details;
mod release_details_container;
mod release_file_table;
mod release_picker;
mod storage_band;
mod storage_state;
mod track_column;
mod track_columns;
mod track_columns_container;
mod track_row_view;

pub use album_header::{
    head_artists, release_lines, AlbumPageActions, GpuiAlbumHeader, HeaderUnder,
};
pub use album_menu::GpuiAlbumMenu;
pub use album_panel::GpuiAlbumPanel;
pub use album_panel_container::{
    AlbumPageParts, EditRelease, EditedRelease, EditorOpened, GpuiAlbumPanelContainer,
    RefreshCovers,
};
pub use album_storage::{AlbumStorageServices, GpuiAlbumStorage};
pub use details_credits::DrawPicture;
pub use lacked_album::{GpuiLackedAlbum, LackedAlbumParts, LackedAlbumScrolled};
pub use release_details::{FailedDetails, GpuiReleaseDetails};
pub use release_details_container::{GpuiReleaseDetailsContainer, ReleaseDetailsParts};
pub use release_file_table::{GpuiReleaseFileTable, ReadInOrder};
pub use release_picker::{GpuiReleasePicker, SelectRelease};
pub use storage_band::{GpuiStorageBand, StorageBandActions};
pub use storage_state::GpuiStorageState;
pub use track_columns::{GpuiTrackColumns, TrackColumnsGroup};
pub use track_columns_container::GpuiTrackColumnsContainer;
