use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgePersonPicture, BridgePersonPictures, BridgePictureTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, PersonEditorReads};
use bae_gpui_bae_kit_store::{Delivery, ScreenSubscription};
use bae_gpui_components::Artwork;
use gpui::{AnyElement, App, Context, ElementId, Window};

use crate::PictureServices;

/// A person's kept pictures as one live read, which the pictures sheet and its caller both show.
pub struct KeptPictures {
    pictures: Option<BridgePersonPictures>,
    _read: ScreenSubscription,
}

impl KeptPictures {
    /// The kept pictures of the person `person_id`, whose failures show in `window`.
    pub fn new<S: PersonEditorReads, H: 'static>(
        services: &PictureServices<S, H>,
        person_id: &str,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let window = window.window_handle().window_id();
        let mut read = ScreenSubscription::default();
        match services.people.person_pictures(person_id.to_owned()) {
            Ok(values) => {
                let failures = services.clone();
                read.start_with_context(
                    values,
                    &services.unanswered,
                    cx,
                    move |kept: &mut Self, answer, cx| match answer {
                        Ok(pictures) if kept.pictures.as_ref() == Some(&pictures) => {
                            Delivery::Unchanged
                        }
                        Ok(pictures) => {
                            kept.pictures = Some(pictures);
                            Delivery::Changed
                        }
                        Err(error) => {
                            failures.show_error(window, &error, cx);
                            Delivery::Unchanged
                        }
                    },
                    |_| {},
                    services.cancel_failed(),
                );
            }
            Err(error) => services.show_error(window, &error, cx),
        }
        Self { pictures: None, _read: read }
    }

    /// The pictures, once the read has answered.
    pub fn pictures(&self) -> Option<&BridgePersonPictures> {
        self.pictures.as_ref()
    }
}

/// The kept picture `picture` in `style`, its thumbnail under the element `id` and loaded as
/// `turn` says.
pub fn kept_face<S, H: ImageCore>(
    services: &PictureServices<S, H>,
    id: impl Into<ElementId>,
    picture: &BridgePersonPicture,
    style: Artwork,
    turn: BridgePictureTurn,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let Some(image) = picture.image.clone() else {
        return style.face(None, None, cx);
    };
    let source = ImageContent::Picture(BridgeCoverImageSource::Library { image });
    services.strings.update(cx, |strings, cx| {
        style.load(id, Some(source), turn, &services.images, strings, window, cx)
    })
}
