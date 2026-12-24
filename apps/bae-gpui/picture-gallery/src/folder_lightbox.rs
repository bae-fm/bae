//! A candidate folder's images at full size, in a sheet over the window.

use std::rc::Rc;

use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, PresentationId, Presentations, SheetFace, SheetRequest,
    WindowAction,
};
use bae_gpui_services::folder_images_lightbox::FolderImagesLightbox;
use gpui::{
    AnyView, App, AppContext, Context, Entity, FocusHandle, IntoElement, Render, StyleRefinement,
    Styled, WeakEntity, Window,
};

use crate::{
    cover_lightbox::{picture_stage, waiting_stage},
    CoverLightboxParts,
};

/// The lightbox's view, over the images `images` reads.
pub struct GpuiFolderLightbox<H> {
    parts: CoverLightboxParts<H>,
    /// Opens the alert with a failed picture's causes.
    stack: WeakEntity<Presentations>,
    images: Entity<FolderImagesLightbox>,
    focus: FocusHandle,
    dismiss: WindowAction,
}

impl<H: ImageCore> GpuiFolderLightbox<H> {
    /// Open the lightbox over `stack`'s window on the image `images` shows. Its sheet takes the
    /// keys, the pointer and the screen reader from the window under it, and `dismiss` closes it:
    /// the person's Escape or Close. The caller withdraws the sheet it gets, which drops
    /// `images` and so ends its read.
    pub fn open(
        stack: &Entity<Presentations>,
        parts: CoverLightboxParts<H>,
        images: Entity<FolderImagesLightbox>,
        dismiss: WindowAction,
        window: &mut Window,
        cx: &mut App,
    ) -> PresentationId {
        let focus = cx.focus_handle();
        let (stack_of, keys, escape) = (stack.downgrade(), focus.clone(), dismiss.clone());
        let lightbox = cx.new(|cx| {
            cx.observe(&parts.strings().clone(), |_, _, cx| cx.notify()).detach();
            cx.observe(&parts.theme().clone(), |_, _, cx| cx.notify()).detach();
            cx.observe(&images, |_, _, cx| cx.notify()).detach();
            Self { parts, stack: stack_of, images, focus: keys, dismiss: escape }
        });
        let face: SheetFace = Rc::new(move |_, _, _| {
            let size = StyleRefinement::default().size_full();
            AnyView::from(lightbox.clone()).cached(size).into_any_element()
        });
        let request =
            SheetRequest { face, focus, cancel: Some(dismiss), scrim: false, independent: false };
        stack.update(cx, |stack, cx| stack.open_sheet(request, window, cx))
    }
}

impl<H: ImageCore> Render for GpuiFolderLightbox<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme().read(cx).theme();
        let Some(place) = self.images.read(cx).place(cx) else {
            return waiting_stage("folder-lightbox-waiting", &self.focus, theme, window);
        };
        let images = self.images.clone();
        let dismiss = self.dismiss.clone();
        picture_stage(
            place,
            &self.parts,
            theme,
            self.focus.clone(),
            move |file, _, cx| images.update(cx, |images, cx| images.focus(file, cx)),
            move |window, cx| dismiss(window, cx),
            self.stack.clone(),
        )
        .element("folder-lightbox", window, cx)
    }
}
