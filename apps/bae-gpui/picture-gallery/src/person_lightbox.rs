//! A person's pictures at full size, in a sheet over the window.

use std::rc::Rc;

use bae_gpui_bae_kit::{bridge_words::StatusTone, text, theme::GpuiTheme};
use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, GpuiNotice, GpuiSpinner, NoticeAction,
    NoticeHeading, NoticeLook, PresentationId, Presentations, SheetFace, SheetRequest,
    WindowAction,
};
use bae_gpui_components::GpuiEmptyLightbox;
use bae_gpui_services::person_lightbox::{PersonLightbox, PersonLightboxContent};
use gpui::{
    AnyElement, AnyView, App, AppContext, Context, Entity, FocusHandle, IntoElement, Render,
    SharedString, StyleRefinement, Styled, WeakEntity, Window,
};

use crate::{cover_lightbox::picture_stage, CoverLightboxParts};

/// The lightbox's view, over the pictures `pictures` reads: the picture the person looks at, a
/// spinner while core has none yet, or the words that say why there is none.
pub struct GpuiPersonLightbox<H> {
    parts: CoverLightboxParts<H>,
    /// Opens the alert with a failed picture's causes.
    stack: WeakEntity<Presentations>,
    pictures: Entity<PersonLightbox>,
    focus: FocusHandle,
    close_focus: FocusHandle,
    done_focus: FocusHandle,
    dismiss: WindowAction,
}

impl<H: ImageCore> GpuiPersonLightbox<H> {
    /// Open the lightbox over `stack`'s window on the pictures `pictures` reads. Its sheet takes
    /// the keys, the pointer and the screen reader from the window under it, and `dismiss`
    /// closes it: the person's Escape, Close or Done. The caller withdraws the sheet it gets,
    /// which drops `pictures` and so ends its read.
    pub fn open(
        stack: &Entity<Presentations>,
        parts: CoverLightboxParts<H>,
        pictures: Entity<PersonLightbox>,
        dismiss: WindowAction,
        window: &mut Window,
        cx: &mut App,
    ) -> PresentationId {
        let focus = cx.focus_handle();
        let (stack_of, keys, escape) = (stack.downgrade(), focus.clone(), dismiss.clone());
        let lightbox = cx.new(|cx| {
            cx.observe(&parts.strings().clone(), |_, _, cx| cx.notify()).detach();
            cx.observe(&parts.theme().clone(), |_, _, cx| cx.notify()).detach();
            cx.observe_in(&pictures, window, Self::follow).detach();
            let (close_focus, done_focus) = (cx.focus_handle(), cx.focus_handle());
            let (stack, focus, dismiss) = (stack_of, keys, escape);
            Self { parts, stack, pictures, focus, close_focus, done_focus, dismiss }
        });
        let face: SheetFace = Rc::new(move |_, _, _| {
            let size = StyleRefinement::default().size_full();
            AnyView::from(lightbox.clone()).cached(size).into_any_element()
        });
        let request =
            SheetRequest { face, focus, cancel: Some(dismiss), scrim: false, independent: false };
        stack.update(cx, |stack, cx| stack.open_sheet(request, window, cx))
    }

    /// Keep the keys on what the new state shows: Done under the words, else the lightbox. They
    /// stay with an alert that is open over the lightbox.
    fn follow(
        &mut self,
        pictures: Entity<PersonLightbox>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let content = pictures.read(cx).content(self.parts.strings().read(cx));
        match content {
            PersonLightboxContent::Message { .. } if self.focus.contains_focused(window, cx) => {
                window.focus(&self.done_focus, cx);
            }
            PersonLightboxContent::Pictures(_)
                if self.done_focus.is_focused(window) || self.close_focus.is_focused(window) =>
            {
                window.focus(&self.focus, cx);
            }
            PersonLightboxContent::Waiting if self.done_focus.is_focused(window) => {
                window.focus(&self.focus, cx);
            }
            _ => {}
        }
        cx.notify();
    }

    fn empty(
        &self,
        id: &'static str,
        label: Option<SharedString>,
        theme: GpuiTheme,
    ) -> GpuiEmptyLightbox {
        GpuiEmptyLightbox {
            id,
            label,
            theme,
            focus: self.focus.clone(),
            close: self.close_focus.clone(),
            dismiss: self.dismiss.clone(),
        }
    }

    /// The words in place of the pictures, over Done.
    fn message(
        &self,
        title: SharedString,
        detail: Option<String>,
        theme: GpuiTheme,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let strings = self.parts.strings().read(cx);
        let dismiss = self.dismiss.clone();
        let done = Control::new(
            "person-lightbox-done",
            text!(strings, Localizable, "Done"),
            &self.done_focus,
        );
        let mut notice = GpuiNotice::new(
            "person-lightbox-message",
            NoticeHeading::Titled {
                title: title.clone(),
                advice: detail.map(SharedString::from),
                listed: Vec::new(),
            },
            StatusTone::Neutral,
            NoticeLook::CenteredOnStage(Default::default()),
        );
        notice.action = Some(NoticeAction::new(done, move |window, cx| {
            cx.stop_propagation();
            dismiss(window, cx);
        }));
        self.empty("person-lightbox-empty", Some(title), theme).element(
            |theme| notice.element(theme, strings, cx).into_any_element(),
            strings,
            window,
            cx,
        )
    }
}

impl<H: ImageCore> Render for GpuiPersonLightbox<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme().read(cx).theme();
        let strings = self.parts.strings().read(cx);
        let place = match self.pictures.read(cx).content(strings) {
            PersonLightboxContent::Pictures(place) => place,
            PersonLightboxContent::Waiting => {
                return self.empty("person-lightbox-waiting", None, theme).element(
                    |theme| GpuiSpinner::unnamed(strings, theme).into_any_element(),
                    strings,
                    window,
                    cx,
                );
            }
            PersonLightboxContent::Message { title, detail } => {
                return self.message(title.into(), detail, theme, window, cx);
            }
        };
        let pictures = self.pictures.clone();
        let dismiss = self.dismiss.clone();
        picture_stage(
            place,
            &self.parts,
            theme,
            self.focus.clone(),
            move |id, _, cx| pictures.update(cx, |pictures, cx| pictures.show(id, cx)),
            move |window, cx| dismiss(window, cx),
            self.stack.clone(),
        )
        .element("person-lightbox", window, cx)
    }
}
