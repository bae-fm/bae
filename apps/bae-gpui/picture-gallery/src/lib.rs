//! The library pages’ picture gallery, and the lightboxes of a release's pictures, of a
//! person's and of a candidate folder's images.

mod cover_lightbox;
mod folder_lightbox;
mod kept_pictures;
mod person_lightbox;
mod picture_sections;
mod picture_viewer;
mod picture_writer;
mod remote_picture;

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, strings::Strings, theme::GpuiWindowTheme, BridgeError,
};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_services::ui_store::{self, UiStore};
use gpui::{App, Entity, WindowId};

pub use cover_lightbox::{CoverLightboxParts, GpuiCoverLightbox, ShowPicture};
pub use folder_lightbox::GpuiFolderLightbox;
pub use kept_pictures::{kept_face, KeptPictures};
pub use person_lightbox::GpuiPersonLightbox;
pub use picture_sections::{GpuiPictureSections, PICTURE_SECTIONS_HEIGHT, PICTURE_SECTIONS_WIDTH};
pub use picture_viewer::{GpuiPictureViewer, PicturePick};
pub use picture_writer::{PictureChosen, PictureDialog, PictureWriter};
pub use remote_picture::RemotePicture;

/// What the gallery's views and a person's page read and write with, and where their failures
/// show. Each clone shares its parts, and none ends one.
pub struct PictureServices<S, H> {
    people: Arc<S>,
    images: ImageStore<H>,
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    reporter: BugReports,
    /// Takes the failure to cancel a live read.
    cancel_failed: Rc<dyn Fn(BridgeError)>,
    /// Counts the reads and writes that have not answered.
    unanswered: UnansweredCount,
}

impl<S, H> Clone for PictureServices<S, H> {
    fn clone(&self) -> Self {
        Self {
            people: self.people.clone(),
            images: self.images.clone(),
            ui: self.ui.clone(),
            strings: self.strings.clone(),
            theme: self.theme.clone(),
            reporter: self.reporter.clone(),
            cancel_failed: self.cancel_failed.clone(),
            unanswered: self.unanswered.clone(),
        }
    }
}

impl<S, H> PictureServices<S, H> {
    /// `cancel_failed` takes the failure to cancel a live read, and `unanswered` counts the reads
    /// and writes that have not answered.
    pub fn new(
        people: Arc<S>,
        images: ImageStore<H>,
        ui: Entity<UiStore>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        reporter: BugReports,
        cancel_failed: Rc<dyn Fn(BridgeError)>,
        unanswered: UnansweredCount,
    ) -> Self {
        Self { people, images, ui, strings, theme, reporter, cancel_failed, unanswered }
    }

    pub fn people(&self) -> &Arc<S> {
        &self.people
    }

    pub fn images(&self) -> &ImageStore<H> {
        &self.images
    }

    pub fn ui(&self) -> &Entity<UiStore> {
        &self.ui
    }

    pub fn strings(&self) -> &Entity<Strings> {
        &self.strings
    }

    pub fn theme(&self) -> &Entity<GpuiWindowTheme> {
        &self.theme
    }

    pub fn reporter(&self) -> &BugReports {
        &self.reporter
    }

    /// Counts the reads and writes that have not answered.
    pub fn unanswered(&self) -> &UnansweredCount {
        &self.unanswered
    }

    /// Show a failed call in the window `window`.
    pub fn show_error(&self, window: WindowId, error: &BridgeError, cx: &mut App) {
        ui_store::show_error(&self.ui, &self.strings, window, error, None, cx);
    }

    /// Takes the failure to cancel a live read.
    pub fn cancel_failed(&self) -> impl Fn(BridgeError) + 'static {
        let failed = self.cancel_failed.clone();
        move |error| failed(error)
    }
}
