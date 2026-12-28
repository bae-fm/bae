//! A release's or a candidate's pictures at full size, in a sheet over the window.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::AppBug,
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiWindowTheme},
    BridgeCoverKey,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore};
use bae_gpui_bae_kit_views::{
    control::{Control, ControlElement},
    error_details_opener,
    view_work_counter::ViewWorkCounter,
    ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton, PresentationId, Presentations,
    SheetFace, SheetRequest, WindowAction,
};
use bae_gpui_components::{GpuiContentUnavailable, GpuiLightbox, OpenWebPage, WindowFrame};
use bae_gpui_services::{
    artwork::PictureTextReader,
    cover_gallery_state::{CoverGalleryState, ReadFailed},
    gallery_content::GalleryContent,
    lightbox_place::{LightboxImage, LightboxPlace},
};
use gpui::{
    div, AnyElement, AnyView, App, AppContext, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, Role, SharedString, StatefulInteractiveElement,
    StyleRefinement, Styled, WeakEntity, Window,
};

/// What a lightbox draws with and reports to.
pub struct CoverLightboxParts<H> {
    images: ImageStore<H>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    text_reader: Arc<dyn PictureTextReader>,
    report_bug: Rc<dyn Fn(AppBug)>,
    open_web_page: OpenWebPage,
}

impl<H> CoverLightboxParts<H> {
    /// The lightbox reads the text of the picture it shows with `text_reader`, and
    /// `report_bug` takes the bugs it finds as it draws a picture, reads its text or keeps its
    /// tiles. `open_web_page` opens the page of Discogs' data notice.
    pub fn new(
        images: ImageStore<H>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        text_reader: Arc<dyn PictureTextReader>,
        report_bug: Rc<dyn Fn(AppBug)>,
        open_web_page: OpenWebPage,
    ) -> Self {
        Self { images, strings, theme, text_reader, report_bug, open_web_page }
    }

    pub fn images(&self) -> &ImageStore<H> {
        &self.images
    }

    pub fn strings(&self) -> &Entity<Strings> {
        &self.strings
    }

    pub fn theme(&self) -> &Entity<GpuiWindowTheme> {
        &self.theme
    }

    pub fn open_web_page(&self) -> &OpenWebPage {
        &self.open_web_page
    }
}

impl<H> Clone for CoverLightboxParts<H> {
    fn clone(&self) -> Self {
        Self {
            images: self.images.clone(),
            strings: self.strings.clone(),
            theme: self.theme.clone(),
            text_reader: self.text_reader.clone(),
            report_bug: self.report_bug.clone(),
            open_web_page: self.open_web_page.clone(),
        }
    }
}

/// Shows the picture `key` names.
pub type ShowPicture = Rc<dyn Fn(BridgeCoverKey, &mut App)>;

/// The lightbox's view, over the gallery `covers` reads.
pub struct GpuiCoverLightbox<H> {
    parts: CoverLightboxParts<H>,
    /// Opens the alert with a failed picture's causes.
    stack: WeakEntity<Presentations>,
    covers: Entity<CoverGalleryState>,
    show: ShowPicture,
    focus: FocusHandle,
    done_focus: FocusHandle,
    dismiss: WindowAction,
}

impl<H: ImageCore> GpuiCoverLightbox<H> {
    /// Open the lightbox over `stack`'s window on the picture `covers` shows. Its sheet takes
    /// the keys, the pointer and the screen reader from the window under it. `show` takes a
    /// picture the person steps to, and `dismiss` closes the lightbox: the person's Escape or
    /// Done, or a read of the gallery that failed. The caller withdraws the sheet it gets.
    pub fn open(
        stack: &Entity<Presentations>,
        parts: CoverLightboxParts<H>,
        covers: Entity<CoverGalleryState>,
        show: ShowPicture,
        dismiss: WindowAction,
        window: &mut Window,
        cx: &mut App,
    ) -> PresentationId {
        let focus = cx.focus_handle();
        let stack_of = stack.downgrade();
        let (keys, escape) = (focus.clone(), dismiss.clone());
        let lightbox =
            cx.new(|cx| Self::new(parts, stack_of, covers, show, keys, escape, window, cx));
        let face: SheetFace = Rc::new(move |_, _, _| {
            let size = StyleRefinement::default().size_full();
            AnyView::from(lightbox.clone()).cached(size).into_any_element()
        });
        let request =
            SheetRequest { face, focus, cancel: Some(dismiss), scrim: false, independent: false };
        stack.update(cx, |stack, cx| stack.open_sheet(request, window, cx))
    }

    #[expect(clippy::too_many_arguments, reason = "what the lightbox shows with and asks of")]
    fn new(
        parts: CoverLightboxParts<H>,
        stack: WeakEntity<Presentations>,
        covers: Entity<CoverGalleryState>,
        show: ShowPicture,
        focus: FocusHandle,
        dismiss: WindowAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&parts.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&parts.theme, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&covers, window, |lightbox: &mut Self, _, _: &ReadFailed, window, cx| {
            (lightbox.dismiss)(window, cx);
        })
        .detach();
        cx.observe_in(&covers, window, Self::follow).detach();
        let done_focus = cx.focus_handle();
        Self { parts, stack, covers, show, focus, done_focus, dismiss }
    }

    /// Keep the keys on what the gallery's new state shows.
    fn follow(
        &mut self,
        covers: Entity<CoverGalleryState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let covers = covers.read(cx);
        let shows = covers.shows_picture();
        let gone = covers.content().is_some() && !shows;
        // The picture's controls and the message's button replace each other. The keys move
        // with them, and stay with an alert that is open over the lightbox.
        if shows && self.done_focus.is_focused(window) {
            window.focus(&self.focus, cx);
        } else if gone && self.focus.contains_focused(window, cx) {
            window.focus(&self.done_focus, cx);
        }
        cx.notify();
    }

    /// The message in place of a picture that has gone.
    fn gone(&self, theme: GpuiTheme, window: &Window, cx: &App) -> AnyElement {
        let theme = theme.on_stage();
        let strings = self.parts.strings.read(cx);
        let title: SharedString =
            text!(strings, Localizable, "No cover art available").into_owned().into();
        let label = text!(strings, Localizable, "Done").into_owned();
        let control = Control::new("cover-lightbox-done", label, &self.done_focus);
        let dismiss = self.dismiss.clone();
        let done =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    control,
                    theme,
                    ButtonAction::Default,
                    move |window, cx| dismiss(window, cx),
                    cx,
                );
        let unavailable =
            GpuiContentUnavailable { title: title.clone(), description: None, actions: vec![done] };
        let view = WindowFrame::for_window(window)
            .round(div())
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
        let theme = self.parts.theme.read(cx).theme();
        let Some(content) = self.covers.read(cx).content() else {
            return waiting_stage("cover-lightbox-waiting", &self.focus, theme, window);
        };
        let Some(place) = GalleryContent::place(content) else {
            return self.gone(theme, window, cx);
        };
        let show = self.show.clone();
        let dismiss = self.dismiss.clone();
        picture_stage(
            place,
            &self.parts,
            theme,
            self.focus.clone(),
            move |key, _, cx| show(key, cx),
            move |window, cx| dismiss(window, cx),
            self.stack.clone(),
        )
        .element("cover-lightbox", window, cx)
    }
}

/// The stage before a lightbox's first answer, which takes Escape.
pub(crate) fn waiting_stage(
    id: &'static str,
    focus: &FocusHandle,
    theme: GpuiTheme,
    window: &Window,
) -> AnyElement {
    let theme = theme.on_stage();
    let view = WindowFrame::for_window(window)
        .round(div())
        .id(id)
        .debug_selector(move || id.into())
        .role(Role::Dialog)
        .track_focus(focus)
        .size_full()
        .bg(theme.color(GpuiThemeColor::BACKDROP));
    ControlElement::modal(view).into_any_element()
}

/// The lightbox over the pictures of `place`, which shows a failed picture's causes in an alert
/// over `stack`'s window.
pub(crate) fn picture_stage<Item: LightboxImage + 'static, H: ImageCore>(
    place: LightboxPlace<Item>,
    parts: &CoverLightboxParts<H>,
    theme: GpuiTheme,
    focus: FocusHandle,
    on_select: impl Fn(Item::Id, &mut Window, &mut App) + 'static,
    on_dismiss: impl Fn(&mut Window, &mut App) + 'static,
    stack: WeakEntity<Presentations>,
) -> GpuiLightbox<Item, H>
where
    Item::Id: 'static,
{
    let strings = parts.strings.clone();
    let report_bug = parts.report_bug.clone();
    let report_no_causes = report_bug.clone();
    GpuiLightbox::new(
        place,
        parts.images.clone(),
        parts.strings.clone(),
        theme,
        focus,
        on_select,
        on_dismiss,
        move |title, error, window, cx| match error_details_opener(
            error,
            title,
            None,
            stack.clone(),
            &strings,
        ) {
            Some(open) => open(window, cx),
            None => report_no_causes("The lightbox's Details had no causes to show".into()),
        },
        move |bug| report_bug(bug),
        parts.text_reader.clone(),
        parts.open_web_page.clone(),
    )
}
