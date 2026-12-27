//! The cover gallery and confirmation banners for import.

mod cover_picker_state;
mod gpui_album_change_cover;
mod gpui_cover_gallery;
mod gpui_cover_preview;
mod gpui_cover_tile;
mod import_confirmation_banners;

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::AppBug, strings::Strings, theme::GpuiWindowTheme, BridgeError,
};
use bae_gpui_bae_kit_services::{FolderImagesQuery, ImageCore, ImageStore};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{PresentationId, Presentations, WindowAction};
use bae_gpui_components::OpenWebPage;
use bae_gpui_picture_gallery::{CoverLightboxParts, GpuiFolderLightbox};
use bae_gpui_services::{
    artwork::PictureTextReader,
    folder_images_lightbox::FolderImagesLightbox,
    ui_store::{self, UiStore},
};
use gpui::{App, AppContext, Entity, Window};

pub use cover_picker_state::{CoverPickerState, CoverSaved};
pub use gpui_album_change_cover::{CoverSheetParts, GpuiAlbumChangeCover};
pub use gpui_cover_gallery::{CoverActions, FindRelease, GpuiCoverGallery, SaveCover};
pub use gpui_cover_preview::{CoverPreviewFocus, CoverPreviewSource, CoverSteps, GpuiCoverPreview};
pub use gpui_cover_tile::GpuiCoverTile;
pub use import_confirmation_banners::{
    ImportBannersFocus, ImportConfirmationBanners, ViewInLibrary,
};

/// What the cover views read and draw with, and where their failures show.
pub struct CoverServices<H> {
    /// What the gallery's lightbox draws with and reports to, whose pictures, strings and theme
    /// the cover views draw with too.
    lightbox: CoverLightboxParts<H>,
    ui: Entity<UiStore>,
    /// Counts the reads and writes that have not answered.
    unanswered: UnansweredCount,
    /// Takes the failure to cancel a live read.
    cancel_failed: Rc<dyn Fn(BridgeError)>,
}

impl<H> Clone for CoverServices<H> {
    fn clone(&self) -> Self {
        Self {
            lightbox: self.lightbox.clone(),
            ui: self.ui.clone(),
            unanswered: self.unanswered.clone(),
            cancel_failed: self.cancel_failed.clone(),
        }
    }
}

impl<H> CoverServices<H> {
    /// `unanswered` counts the reads and writes that have not answered, and `cancel_failed`
    /// takes the failure to cancel a live read. The lightbox reads a picture's text with
    /// `text_reader`, and `report_bug` takes what it finds wrong. `open_web_page` opens the page
    /// of Discogs' data notice.
    #[expect(clippy::too_many_arguments, reason = "what the cover views read and report with")]
    pub fn new(
        images: ImageStore<H>,
        ui: Entity<UiStore>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        unanswered: UnansweredCount,
        cancel_failed: Rc<dyn Fn(BridgeError)>,
        text_reader: Arc<dyn PictureTextReader>,
        report_bug: Rc<dyn Fn(AppBug)>,
        open_web_page: OpenWebPage,
    ) -> Self {
        let lightbox =
            CoverLightboxParts::new(images, strings, theme, text_reader, report_bug, open_web_page);
        Self { lightbox, ui, unanswered, cancel_failed }
    }

    /// Open the lightbox over `stack`'s window on the image with the file id `file`, among the
    /// images `query` reads of the candidate at `key`. `dismiss` closes it, and the caller
    /// withdraws the sheet it gets, which ends the read.
    #[expect(clippy::too_many_arguments, reason = "what the lightbox reads and opens over")]
    pub fn open_folder_images(
        &self,
        stack: &Entity<Presentations>,
        key: Vec<u8>,
        file: String,
        query: FolderImagesQuery,
        dismiss: WindowAction,
        window: &mut Window,
        cx: &mut App,
    ) -> PresentationId
    where
        H: ImageCore,
    {
        let strings = self.lightbox.strings().clone();
        let (ui, words) = (self.ui.clone(), strings.clone());
        let window_id = window.window_handle().window_id();
        let report = Rc::new(move |error: BridgeError, cx: &mut App| {
            ui_store::show_error(&ui, &words, window_id, &error, None, cx);
        });
        let failed = self.cancel_failed.clone();
        let images = cx.new(|cx| {
            FolderImagesLightbox::new(
                key,
                file,
                query,
                strings,
                &self.unanswered,
                report,
                move |error| failed(error),
                cx,
            )
        });
        GpuiFolderLightbox::open(stack, self.lightbox.clone(), images, dismiss, window, cx)
    }
}
