/// The apps' library service: the calls on the open library that add
/// something for the apps, such as a live read that closing the library ends
/// or one answer composed from several parts. A call that one part of the
/// library answers as it is goes to that part.
#[derive(Clone)]
pub struct AppServices {
    library: bae_app_base::OpenLibrary,
}

impl std::fmt::Debug for AppServices {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppServices").field("library", &self.library).finish()
    }
}

impl AppServices {
    pub fn new(library: bae_app_base::OpenLibrary) -> Self {
        AppServices { library }
    }
}

mod list_reads;
mod picture_tiles;
pub(crate) use picture_tiles::tiled_picture;
#[cfg(desktop)]
pub use picture_tiles::OutsidePicture;
pub use picture_tiles::TiledPicture;
mod history_reads;
mod track_lists;
pub(crate) use track_lists::track_choice;
pub use track_lists::TrackChoice;
#[cfg(test)]
#[path = "app_services_tests.rs"]
mod tests;
