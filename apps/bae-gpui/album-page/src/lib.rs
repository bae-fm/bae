//! The album page.

mod album_header;
mod album_menu;
mod details_credits;
mod release_details;
mod release_details_container;
mod release_picker;
mod track_column;
mod track_columns;
mod track_columns_container;
mod track_row_view;

pub use album_header::{
    head_artists, release_lines, AlbumPageActions, GpuiAlbumHeader, HeaderUnder,
};
pub use album_menu::GpuiAlbumMenu;
pub use details_credits::DrawPicture;
pub use release_details::{FailedDetails, GpuiReleaseDetails};
pub use release_details_container::{GpuiReleaseDetailsContainer, ReleaseDetailsParts};
pub use release_picker::{GpuiReleasePicker, SelectRelease};
pub use track_columns::{GpuiTrackColumns, TrackColumnsGroup};
pub use track_columns_container::GpuiTrackColumnsContainer;
