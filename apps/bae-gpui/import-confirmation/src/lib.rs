//! The cover gallery and confirmation banners for import.

mod cover_picker_state;
mod gpui_album_change_cover;
mod gpui_cover_gallery;
mod gpui_cover_preview;
mod gpui_cover_tile;

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme, BridgeError};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_services::ui_store::UiStore;
use gpui::Entity;

pub use cover_picker_state::{CoverPickerState, CoverSaved};
pub use gpui_album_change_cover::{CoverSheetParts, GpuiAlbumChangeCover};
pub use gpui_cover_gallery::{CoverActions, GpuiCoverGallery};
pub use gpui_cover_preview::{CoverPreviewFocus, CoverSteps, GpuiCoverPreview};
pub use gpui_cover_tile::GpuiCoverTile;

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
        }
    }
}

impl<H> CoverServices<H> {
    /// `unanswered` counts the reads and writes that have not answered, and `cancel_failed`
    /// takes the failure to cancel a live read.
    pub fn new(
        images: ImageStore<H>,
        ui: Entity<UiStore>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        unanswered: UnansweredCount,
        cancel_failed: Rc<dyn Fn(BridgeError)>,
    ) -> Self {
        Self { images, ui, strings, theme, unanswered, cancel_failed }
    }
}
