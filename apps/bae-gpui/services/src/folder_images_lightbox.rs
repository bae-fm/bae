use bae_gpui_bae_kit::{
    strings::Strings, BridgeError, BridgeFolderImages, BridgeFolderImagesRequest,
    BridgeFolderImagesSnapshot, BridgeMappingImage,
};
use bae_gpui_bae_kit_services::{FolderImagesQuery, ImportErrorReporter};
use bae_gpui_bae_kit_store::{Delivery, ScreenSubscription, UnansweredCount};
use gpui::{App, Context, Entity};

use crate::lightbox_place::{LightboxItem, LightboxNeighbors, LightboxPlace};

/// The lightbox over a candidate's folder images. It keeps only the file id of the image the
/// person moved to; core's live query says which image the lightbox shows and which images come
/// before and after it. Dropping it closes the query.
pub struct FolderImagesLightbox {
    candidate: Vec<u8>,
    /// The file id of the image the person moved to last.
    focused: String,
    images: Option<BridgeFolderImages>,
    set_request: Box<dyn Fn(Option<BridgeFolderImagesRequest>) -> Result<(), BridgeError>>,
    strings: Entity<Strings>,
    report: ImportErrorReporter,
    _read: ScreenSubscription,
}

impl FolderImagesLightbox {
    /// Follow the images of the candidate at `candidate`, showing the image whose file id is
    /// `focused`.
    pub fn new(
        candidate: Vec<u8>,
        focused: String,
        query: FolderImagesQuery,
        strings: Entity<Strings>,
        unanswered: &UnansweredCount,
        report: ImportErrorReporter,
        on_cancel_error: impl FnOnce(BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut read = ScreenSubscription::default();
        read.start_with_context(
            query.values,
            unanswered,
            cx,
            |lightbox: &mut Self, answer, cx| lightbox.receive(answer, cx),
            |_| {},
            on_cancel_error,
        );
        let mut lightbox = Self {
            candidate,
            focused,
            images: None,
            set_request: query.set_request,
            strings,
            report,
            _read: read,
        };
        lightbox.show(cx);
        lightbox
    }

    /// Where the lightbox stands, once core's read has answered.
    pub fn place(&self, cx: &App) -> Option<LightboxPlace<LightboxItem>> {
        let images = self.images.as_ref()?;
        let focus = images.focus.as_ref()?;
        Some(LightboxPlace::of_images(
            images.images.iter().map(item).collect(),
            item(&focus.image),
            focus.neighbors.as_ref().map(|around| LightboxNeighbors {
                previous: around.previous.clone(),
                next: around.next.clone(),
            }),
            self.strings.read(cx),
        ))
    }

    /// Show the image whose file id is `file`.
    pub fn focus(&mut self, file: String, cx: &mut Context<Self>) {
        if self.focused != file {
            self.focused = file;
            self.show(cx);
        }
    }

    fn request(&self) -> BridgeFolderImagesRequest {
        BridgeFolderImagesRequest {
            candidate_key: self.candidate.clone(),
            focus: Some(self.focused.clone()),
        }
    }

    fn show(&mut self, cx: &mut Context<Self>) {
        if let Err(error) = (self.set_request)(Some(self.request())) {
            self.failed(error, cx);
        }
    }

    /// Take a value only while it answers the request shown now.
    fn receive(
        &mut self,
        answer: Result<BridgeFolderImagesSnapshot, BridgeError>,
        cx: &mut Context<Self>,
    ) -> Delivery {
        match answer {
            Ok(snapshot) if snapshot.request.as_ref() == Some(&self.request()) => {
                match snapshot.images {
                    Some(images) if self.images.as_ref() != Some(&images) => {
                        self.images = Some(images);
                        Delivery::Changed
                    }
                    Some(_) => Delivery::Unchanged,
                    None => {
                        tracing::debug!("The folder whose images the lightbox shows is gone");
                        Delivery::Unchanged
                    }
                }
            }
            Ok(_) => Delivery::Stale,
            Err(error) => {
                self.failed(error, cx);
                Delivery::Unchanged
            }
        }
    }

    fn failed(&mut self, error: BridgeError, cx: &mut Context<Self>) {
        if !matches!(error, BridgeError::Cancelled | BridgeError::ShuttingDown) {
            (self.report)(error, cx);
        }
    }
}

fn item(image: &BridgeMappingImage) -> LightboxItem {
    LightboxItem {
        id: image.file_id.clone(),
        label: image.name.clone(),
        image: bae_gpui_bae_kit::BridgeCoverImageSource::Local { file: image.file.clone() }.into(),
    }
}
