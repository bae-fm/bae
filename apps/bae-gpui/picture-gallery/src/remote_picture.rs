use std::sync::Arc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{diagnostics::report_bug, text, BridgeError};
use bae_gpui_bae_kit_services::{ImageCore, ImageFailure, ImageStore, PersonSources};
use bae_gpui_bae_kit_views::{rounded, view_work_counter::ViewWorkCounter, GpuiSpinner};
use bae_gpui_components::Artwork;
use gpui::{
    div, AnyElement, App, Context, ElementId, IntoElement, ParentElement, Render, RenderImage,
    Styled, Task, Window, WindowId,
};

use crate::PictureServices;

/// The picture a source shows at an address, as core fetches it: a spinner until its bytes
/// arrive.
pub struct RemotePicture<S, H> {
    services: PictureServices<S, H>,
    style: Artwork,
    /// The address asked for and the pixels its picture is decoded to.
    asked: Option<(String, u32)>,
    image: Option<Arc<RenderImage>>,
    read: Task<()>,
}

impl<S: PersonSources, H: ImageCore> RemotePicture<S, H> {
    /// The picture at `address` drawn as `style`, kept while its window draws `id`. A new
    /// address ends the read of the earlier one.
    pub fn element(
        services: &PictureServices<S, H>,
        id: impl Into<ElementId>,
        address: &str,
        style: Artwork,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let leaf = window.use_keyed_state(id, cx, |_, _| Self {
            services: services.clone(),
            style,
            asked: None,
            image: None,
            read: Task::ready(()),
        });
        leaf.update(cx, |leaf, cx| leaf.bind(address, style, window, cx));
        leaf.into_any_element()
    }

    fn bind(&mut self, address: &str, style: Artwork, window: &Window, cx: &mut Context<Self>) {
        self.style = style;
        let pixels = ImageStore::<H>::pixel_width(style.side.into(), window.scale_factor());
        if self.asked.as_ref().is_some_and(|(asked, size)| asked == address && *size == pixels) {
            return;
        }
        // The picture of the same address stays until its copy at the new size arrives.
        if self.asked.as_ref().is_some_and(|(asked, _)| asked != address) {
            self.image = None;
        }
        let address = address.to_owned();
        self.asked = Some((address.clone(), pixels));
        let people = self.services.people.clone();
        let images = self.services.images.clone();
        let fit = style.picture_fit();
        let pending = self.services.unanswered.begin();
        let window = window.window_handle().window_id();
        self.read = cx.spawn(async move |picture, cx| {
            let answer = match people.picture_bytes(address.clone()).await {
                Ok(bytes) => images.decode(bytes, pixels, fit).await,
                Err(error) => Err(error.into()),
            };
            drop(pending);
            picture.update_unless_released(cx, |picture, cx| {
                picture.answer(window, &address, answer, cx)
            });
        });
    }

    fn answer(
        &mut self,
        window: WindowId,
        address: &str,
        answer: Result<Arc<RenderImage>, ImageFailure>,
        cx: &mut Context<Self>,
    ) {
        match answer {
            Ok(image) => {
                self.image = Some(image);
                cx.notify();
            }
            Err(ImageFailure::Read(error)) => self.services.show_error(window, &error, cx),
            Err(ImageFailure::Decode(why)) => {
                let detail = "core gave bytes for a source's picture that are no image";
                report_bug(
                    self.services.reporter.as_ref(),
                    "show a source's picture",
                    format_args!("{detail}: {address}: {why}"),
                    detail,
                );
                self.services.show_error(window, &BridgeError::internal(detail), cx);
            }
        }
    }
}

impl<S: PersonSources, H: ImageCore> Render for RemotePicture<S, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        if let Some(image) = &self.image {
            return self.style.face(Some(image.clone()), None, cx);
        }
        let theme = self.style.theme;
        let label = text!(self.services.strings.read(cx), Localizable, "Fetching pictures…");
        let corners = self.style.mask.corners(self.style.side);
        rounded(div(), corners)
            .size(self.style.side)
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.surfaces().elevated)
            .child(GpuiSpinner::new(label.into_owned(), theme))
            .into_any_element()
    }
}
