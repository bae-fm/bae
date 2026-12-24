//! The lightbox the cover gallery opens over the window, in a sheet of its own.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    text,
    theme::{GpuiTheme, GpuiThemeColor},
    BridgeCoverKey,
};
use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_bae_kit_views::{
    control::{Control, ControlElement},
    error_details_opener,
    view_work_counter::ViewWorkCounter,
    ButtonAction, GpuiButton, Presentations, SheetFace, SheetRequest, WindowAction,
};
use bae_gpui_components::{GpuiContentUnavailable, GpuiLightbox};
use bae_gpui_services::{cover_gallery_state::CoverGalleryState, gallery_content::GalleryContent};
use gpui::{
    div, AnyElement, AnyView, App, AppContext, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, Role, SharedString, StatefulInteractiveElement,
    StyleRefinement, Styled, WeakEntity, Window,
};

use super::GpuiCoverGallery;
use crate::CoverServices;

impl<H: ImageCore> GpuiCoverGallery<H> {
    /// What opens the lightbox at the picture in view.
    pub(super) fn lightbox_opener(cx: &Context<Self>) -> WindowAction {
        let gallery = cx.weak_entity();
        Rc::new(move |window, cx| {
            // A released gallery has closed.
            drop(gallery.update(cx, |gallery, cx| gallery.open_lightbox(window, cx)));
        })
    }

    /// Open the lightbox over the window at the picture in view, where there is one. Its sheet
    /// takes the keys, the pointer and the screen reader from the window under it.
    pub(crate) fn open_lightbox(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.covers.read(cx).shows_picture() {
            return;
        }
        // A released stack's window is gone, with the gallery in it.
        let Some(stack) = self.stack.upgrade() else { return };
        let gallery = cx.weak_entity();
        let dismiss: WindowAction = Rc::new(move |window, cx| {
            // A released gallery's lightbox went with it.
            drop(gallery.update(cx, |gallery, cx| gallery.close_lightbox(window, cx)));
        });
        let (services, stack_of, covers) =
            (self.services.clone(), self.stack.clone(), self.covers.clone());
        let (gallery, focus) = (cx.weak_entity(), cx.focus_handle());
        let lightbox = cx.new(|cx| {
            let (focus, dismiss) = (focus.clone(), dismiss.clone());
            GpuiCoverLightbox::new(services, gallery, stack_of, covers, focus, dismiss, window, cx)
        });
        let face: SheetFace = Rc::new(move |_, _, _| {
            let size = StyleRefinement::default().size_full();
            AnyView::from(lightbox.clone()).cached(size).into_any_element()
        });
        let request = SheetRequest { face, focus, cancel: Some(dismiss), scrim: false };
        self.lightbox = Some(stack.update(cx, |stack, cx| stack.open_sheet(request, window, cx)));
    }

    /// Close the lightbox, and put the keys on the preview's picture, or on the gallery where
    /// there is none.
    fn close_lightbox(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(lightbox), Some(stack)) = (self.lightbox.take(), self.stack.upgrade()) else {
            return;
        };
        stack.update(cx, |stack, cx| stack.withdraw(lightbox, window, cx));
        let shown = self.covers.read(cx).shows_picture();
        window.focus(if shown { &self.preview_focus.view } else { &self.focus }, cx);
    }

    /// Show the picture `key` names, unless a save runs.
    fn show(&mut self, key: BridgeCoverKey, cx: &mut Context<Self>) {
        if !self.picker.read(cx).is_saving() {
            self.covers.update(cx, |covers, cx| covers.focus(key, cx));
        }
    }
}

/// The lightbox over the gallery's pictures, whose steps move the gallery's picture in view. A
/// gallery left with no picture leaves a message that closes it, and a read that fails closes it,
/// so that the sheet under it says why.
struct GpuiCoverLightbox<H> {
    services: CoverServices<H>,
    gallery: WeakEntity<GpuiCoverGallery<H>>,
    /// Opens the alert with a failed picture's causes.
    stack: WeakEntity<Presentations>,
    covers: Entity<CoverGalleryState>,
    focus: FocusHandle,
    done_focus: FocusHandle,
    dismiss: WindowAction,
    /// Whether the gallery's read had failed when it last changed.
    read_failed: bool,
}

impl<H: ImageCore> GpuiCoverLightbox<H> {
    #[expect(clippy::too_many_arguments, reason = "what the lightbox shows with and asks of")]
    fn new(
        services: CoverServices<H>,
        gallery: WeakEntity<GpuiCoverGallery<H>>,
        stack: WeakEntity<Presentations>,
        covers: Entity<CoverGalleryState>,
        focus: FocusHandle,
        dismiss: WindowAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&services.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&services.theme, |_, _, cx| cx.notify()).detach();
        cx.observe_in(&covers, window, Self::follow).detach();
        let done_focus = cx.focus_handle();
        let read_failed = covers.read(cx).read_failure().is_some();
        Self { services, gallery, stack, covers, focus, done_focus, dismiss, read_failed }
    }

    /// Take the gallery's new state: close on a read that failed, and keep the keys on what
    /// shows.
    fn follow(
        &mut self,
        covers: Entity<CoverGalleryState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let covers = covers.read(cx);
        let (failed, shows) = (covers.read_failure().is_some(), covers.shows_picture());
        if failed && !std::mem::replace(&mut self.read_failed, failed) {
            (self.dismiss)(window, cx);
            return;
        }
        self.read_failed = failed;
        // The picture's controls and the message's button replace each other. The keys move
        // with them, and stay with an alert that is open over the lightbox.
        if shows && self.done_focus.is_focused(window) {
            window.focus(&self.focus, cx);
        } else if !shows && self.focus.contains_focused(window, cx) {
            window.focus(&self.done_focus, cx);
        }
        cx.notify();
    }

    /// The message in place of a picture that has gone.
    fn gone(&self, theme: GpuiTheme, cx: &App) -> AnyElement {
        let theme = theme.on_stage();
        let strings = self.services.strings.read(cx);
        let title: SharedString =
            text!(strings, Localizable, "No cover art available").into_owned().into();
        let label = text!(strings, Localizable, "Done").into_owned();
        let control = Control::new("cover-lightbox-done", label, &self.done_focus);
        let dismiss = self.dismiss.clone();
        let done = GpuiButton::default().element(
            control,
            theme,
            ButtonAction::Default,
            move |window, cx| dismiss(window, cx),
            cx,
        );
        let unavailable =
            GpuiContentUnavailable { title: title.clone(), description: None, actions: vec![done] };
        let view = div()
            .id("cover-lightbox-gone")
            .role(Role::Dialog)
            .aria_label(title)
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .justify_center()
            .bg(theme.color(GpuiThemeColor::BACKDROP))
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(unavailable.element(theme, cx));
        ControlElement::modal(view).into_any_element()
    }
}

impl<H: ImageCore> Render for GpuiCoverLightbox<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.services.theme.read(cx).theme();
        let Some(place) = self.covers.read(cx).content().and_then(GalleryContent::place) else {
            return self.gone(theme, cx);
        };
        let gallery = self.gallery.clone();
        let dismiss = self.dismiss.clone();
        let (stack, strings) = (self.stack.clone(), self.services.strings.clone());
        let report_bug = self.services.report_bug.clone();
        let report_no_causes = report_bug.clone();
        GpuiLightbox::new(
            place,
            self.services.images.clone(),
            self.services.strings.clone(),
            theme,
            self.focus.clone(),
            move |key, _, cx| {
                // A released gallery's lightbox went with it.
                drop(gallery.update(cx, |gallery, cx| gallery.show(key, cx)));
            },
            move |window, cx| dismiss(window, cx),
            move |title, error, window, cx| match error_details_opener(
                error,
                title,
                None,
                stack.clone(),
                &strings,
            ) {
                Some(open) => open(window, cx),
                None => report_no_causes("The lightbox's Details had no causes to show"),
            },
            move |bug| report_bug(bug),
            self.services.text_reader.clone(),
        )
        .element("cover-lightbox", window, cx)
    }
}
