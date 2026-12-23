use bae_gpui_bae_kit::BridgePersonPictures;
use bae_gpui_bae_kit_services::PersonEditorReads;
use bae_gpui_bae_kit_store::{Delivery, ScreenSubscription};
use gpui::{Context, Window};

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
