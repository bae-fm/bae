//! The cover gallery and confirmation banners for import.

mod cover_picker_state;
mod gpui_album_change_cover;
mod gpui_cover_gallery;
mod gpui_cover_preview;
mod gpui_cover_tile;
mod import_confirmation_banners;

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme, BridgeError};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_picture_gallery::CoverLightboxParts;
use bae_gpui_services::{artwork::PictureTextReader, ui_store::UiStore};
use gpui::Entity;

pub use cover_picker_state::{CoverPickerState, CoverSaved};
pub use gpui_album_change_cover::{CoverSheetParts, GpuiAlbumChangeCover};
pub use gpui_cover_gallery::{CoverActions, GpuiCoverGallery};
pub use gpui_cover_preview::{CoverPreviewFocus, CoverSteps, GpuiCoverPreview};
pub use gpui_cover_tile::GpuiCoverTile;
pub use import_confirmation_banners::{
    ImportBannersFocus, ImportConfirmationBanners, ViewInLibrary,
};

/// What the cover views read and draw with, and where their failures show.
pub struct CoverServices<H> {
    images: ImageStore<H>,
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    /// Counts the reads and writes that have not answered.
    unanswered: UnansweredCount,
    /// Takes the failure to cancel a live read.
    cancel_failed: Rc<dyn Fn(BridgeError)>,
    /// Reads the text of a picture the lightbox shows.
    text_reader: Arc<dyn PictureTextReader>,
    /// Takes the bugs the lightbox finds as it draws a picture or reads its text.
    report_bug: Rc<dyn Fn(&str)>,
}

impl<H> Clone for CoverServices<H> {
    fn clone(&self) -> Self {
        Self {
            images: self.images.clone(),
            ui: self.ui.clone(),
            strings: self.strings.clone(),
            theme: self.theme.clone(),
            unanswered: self.unanswered.clone(),
            cancel_failed: self.cancel_failed.clone(),
            text_reader: self.text_reader.clone(),
            report_bug: self.report_bug.clone(),
        }
    }
}

impl<H> CoverServices<H> {
    /// `unanswered` counts the reads and writes that have not answered, and `cancel_failed`
    /// takes the failure to cancel a live read. The lightbox reads a picture's text with
    /// `text_reader`, and `report_bug` takes what it finds wrong.
    #[expect(clippy::too_many_arguments, reason = "what the cover views read and report with")]
    pub fn new(
        images: ImageStore<H>,
        ui: Entity<UiStore>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        unanswered: UnansweredCount,
        cancel_failed: Rc<dyn Fn(BridgeError)>,
        text_reader: Arc<dyn PictureTextReader>,
        report_bug: Rc<dyn Fn(&str)>,
    ) -> Self {
        Self { images, ui, strings, theme, unanswered, cancel_failed, text_reader, report_bug }
    }

    /// What the gallery's lightbox draws with and reports to.
    fn lightbox(&self) -> CoverLightboxParts<H> {
        CoverLightboxParts {
            images: self.images.clone(),
            strings: self.strings.clone(),
            theme: self.theme.clone(),
            text_reader: self.text_reader.clone(),
            report_bug: self.report_bug.clone(),
        }
    }
}
