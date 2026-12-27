use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::DisplayError,
    diagnostics::AppBug,
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, ThemeSpace},
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore};
use bae_gpui_bae_kit_views::{
    control::ControlElement, view_work_counter::ViewWorkCounter, Pasteboard,
};
use bae_gpui_services::{
    artwork::PictureTextReader,
    lightbox_place::{LightboxImage, LightboxPlace},
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, AnyView, App, AppContext, Context, ElementId,
    Entity, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, Modifiers, ParentElement,
    Pixels, Render, Role, SharedString, StatefulInteractiveElement, StyleRefinement, Styled,
    WeakEntity, Window,
};

use crate::{
    CaptionDiscogsDataNotice, GpuiDiscogsDataNotice, GpuiLightboxCaption, GpuiThumbnailStrip,
    OpenWebPage, WindowFrame,
};

mod shown_picture;
mod stage;
mod zoom;

#[cfg(feature = "test-utils")]
pub use shown_picture::FailingPicturePaint;

const CLOSE: Pixels = px(36.);
const ARROW: Pixels = px(48.);

type Select<Id> = Rc<dyn Fn(Id, &mut Window, &mut App)>;
type Dismiss = Rc<dyn Fn(&mut Window, &mut App)>;
type OpenCauses = Rc<dyn Fn(SharedString, &DisplayError, &mut Window, &mut App)>;
type ReportBug = Rc<dyn Fn(AppBug)>;

/// One picture of a place as large as the window holds on the dark backdrop, with Close and the
/// arrows, over the picture's name, the line for Discogs' data notice where the place has one,
/// and the strip of the place's pictures.
pub struct GpuiLightbox<Item: LightboxImage, H> {
    place: LightboxPlace<Item>,
    images: ImageStore<H>,
    strings: Entity<Strings>,
    theme: GpuiTheme,
    focus: FocusHandle,
    on_select: Select<Item::Id>,
    on_dismiss: Dismiss,
    open_causes: OpenCauses,
    report_bug: ReportBug,
    text_reader: Arc<dyn PictureTextReader>,
    open_web_page: OpenWebPage,
}

impl<Item: LightboxImage + 'static, H: ImageCore> GpuiLightbox<Item, H>
where
    Item::Id: 'static,
{
    /// `focus` takes the lightbox's keys, and the caller focuses it as it opens the lightbox.
    /// `on_select` answers an arrow or a thumbnail, `on_dismiss` Close, Escape and a click
    /// beside what the lightbox shows, and `open_causes` the failed picture's Details.
    /// `report_bug` takes a failure to draw the picture or to read its text, which `text_reader`
    /// reads. `open_web_page` opens the page of Discogs' data notice.
    #[expect(
        clippy::too_many_arguments,
        reason = "what the lightbox shows with, and what it asks of its caller"
    )]
    pub fn new(
        place: LightboxPlace<Item>,
        images: ImageStore<H>,
        strings: Entity<Strings>,
        theme: GpuiTheme,
        focus: FocusHandle,
        on_select: impl Fn(Item::Id, &mut Window, &mut App) + 'static,
        on_dismiss: impl Fn(&mut Window, &mut App) + 'static,
        open_causes: impl Fn(SharedString, &DisplayError, &mut Window, &mut App) + 'static,
        report_bug: impl Fn(AppBug) + 'static,
        text_reader: Arc<dyn PictureTextReader>,
        open_web_page: OpenWebPage,
    ) -> Self {
        Self {
            place,
            images,
            strings,
            theme: theme.on_stage(),
            focus,
            on_select: Rc::new(on_select),
            on_dismiss: Rc::new(on_dismiss),
            open_causes: Rc::new(open_causes),
            report_bug: Rc::new(report_bug),
            text_reader,
            open_web_page,
        }
    }

    pub fn element(
        self,
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let strings = self.strings.clone();
        let leaf = window.use_keyed_state(id.into(), cx, |_, cx| {
            cx.observe(&strings, |_, _, cx| cx.notify()).detach();
            Lightbox::<Item, H>::new(cx)
        });
        leaf.update(cx, |leaf, cx| leaf.bind(self, window, cx));
        leaf.into_any_element()
    }
}

struct Lightbox<Item: LightboxImage, H> {
    /// What each bind leaves, so none before the first.
    bound: Option<Bound<Item, H>>,
    controls: stage::Controls,
}

struct Bound<Item: LightboxImage, H> {
    /// What the caller last gave the lightbox.
    asked: GpuiLightbox<Item, H>,
    /// The shown picture, which outlasts a stage whose arrows or theme it does not follow.
    picture: Entity<shown_picture::ShownPicture<H>>,
    /// The view of the picture's pixels and the view of what the lightbox shows over them and
    /// over its foot, which each bind makes or keeps together.
    pixels: Entity<shown_picture::PictureView<H>>,
    stage: Entity<stage::Stage<Item, H>>,
}

impl<Item: LightboxImage + 'static, H: ImageCore> Lightbox<Item, H>
where
    Item::Id: 'static,
{
    fn new(cx: &mut Context<Self>) -> Self {
        Self { bound: None, controls: stage::Controls::new(cx) }
    }

    fn bind(
        &mut self,
        lightbox: GpuiLightbox<Item, H>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The notice leaves with a picture that is not from Discogs, so the lightbox takes back
        // its keys.
        let no_notice = lightbox.place.discogs_line.as_ref().is_none_or(|line| line.page.is_none());
        if no_notice && self.controls.discogs_focused(window, cx) {
            window.focus(&lightbox.focus, cx);
        }
        let source = lightbox.place.current.image();
        let (picture, stage) = match self.bound.take() {
            Some(bound) if bound.picture.read(cx).shows(source) => {
                (bound.picture, Some((bound.pixels, bound.stage)))
            }
            replaced => {
                // A failed picture's controls leave with it, so the lightbox takes back their
                // keys.
                if replaced.is_some() && self.controls.failure_focused(window) {
                    window.focus(&lightbox.focus, cx);
                }
                let reader = lightbox.text_reader.clone();
                (cx.new(|_| shown_picture::ShownPicture::new(source.clone(), reader)), None)
            }
        };
        let (pixels, stage) = match stage {
            Some((pixels, stage)) if stage.read(cx).draws(&lightbox, &picture) => (pixels, stage),
            _ => {
                let (images, theme) = (lightbox.images.clone(), lightbox.theme);
                let report_bug = lightbox.report_bug.clone();
                let pixels = cx.new(|cx| {
                    let picture = picture.clone();
                    shown_picture::PictureView::new(picture, images, theme, report_bug, cx)
                });
                let (picture, controls) = (picture.clone(), self.controls.clone());
                let owner = cx.weak_entity();
                let stage = cx.new(|cx| stage::Stage::new(&lightbox, picture, controls, owner, cx));
                (pixels, stage)
            }
        };
        self.bound = Some(Bound { asked: lightbox, picture, pixels, stage });
        cx.notify();
    }

    /// Read what the caller last gave `lightbox`, for a control of its stage.
    fn asked<T>(
        lightbox: &WeakEntity<Self>,
        cx: &App,
        read: impl FnOnce(&GpuiLightbox<Item, H>) -> T,
    ) -> T {
        let lightbox = lightbox.upgrade().expect("a lightbox lasts while its stage is drawn");
        let bound = lightbox.read(cx).bound.as_ref();
        read(&bound.expect("a lightbox binds before its stage draws").asked)
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let bound = self.bound.as_ref().expect("a lightbox binds before its keys");
        if event.keystroke.modifiers == Modifiers::secondary_key(cx) && event.keystroke.key == "c" {
            if let Some(text) = bound.picture.read(cx).selected_text() {
                cx.stop_propagation();
                Pasteboard::copy(&text, cx);
            }
            return;
        }
        if event.keystroke.modifiers.modified() {
            return;
        }
        let lightbox = &bound.asked;
        let neighbors = lightbox.place.neighbors.as_ref();
        let (select, dismiss) = (lightbox.on_select.clone(), lightbox.on_dismiss.clone());
        // A key shows the picture that the arrow on its side shows.
        let rtl = TextDirection::translated(lightbox.strings.read(cx)).is_rtl();
        let neighbor = match event.keystroke.key.as_str() {
            "escape" => {
                cx.stop_propagation();
                return dismiss(window, cx);
            }
            key @ ("left" | "right") => neighbors.map(|neighbors| {
                if (key == "left") != rtl {
                    neighbors.previous.clone()
                } else {
                    neighbors.next.clone()
                }
            }),
            _ => return,
        };
        cx.stop_propagation();
        if let Some(neighbor) = neighbor {
            select(neighbor, window, cx);
        }
    }
}

impl<Item: LightboxImage + 'static, H: ImageCore> Render for Lightbox<Item, H>
where
    Item::Id: 'static,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let bound = self.bound.as_ref().expect("a lightbox binds before it renders");
        let lightbox = &bound.asked;
        let theme = lightbox.theme;
        let label = SharedString::from(lightbox.place.current.label().to_owned());
        let focus = lightbox.focus.clone();
        let strings = lightbox.strings.clone();
        let on_dismiss = lightbox.on_dismiss.clone();
        let strip = lightbox.place.shows_strip.then(|| {
            let (select, dismiss) = (lightbox.on_select.clone(), on_dismiss.clone());
            GpuiThumbnailStrip::new(
                lightbox.place.groups.clone(),
                lightbox.place.current.id().clone(),
                lightbox.images.clone(),
                theme,
                move |id, window, cx| select(id, window, cx),
                move |window, cx| {
                    // The click beside the thumbnails closes the lightbox once.
                    cx.stop_propagation();
                    dismiss(window, cx);
                },
            )
        });
        let strip =
            strip.map(|strip| strings.update(cx, |s, cx| strip.element("strip", s, window, cx)));
        let discogs = lightbox.place.discogs_line.as_ref().map(|line| CaptionDiscogsDataNotice {
            notice: line.page.clone().map(|page| GpuiDiscogsDataNotice {
                id: "lightbox-discogs-data-notice".into(),
                page,
                on_stage: true,
                theme,
                open: lightbox.open_web_page.clone(),
            }),
            focus: self.controls.discogs().clone(),
        });
        let filling = StyleRefinement::default().size_full();
        let pixels = AnyView::from(bound.pixels.clone()).cached(filling.clone());
        let stage = AnyView::from(bound.stage.clone()).cached(filling);
        let view = WindowFrame::for_window(window)
            .round(div())
            .id("lightbox")
            .role(Role::Dialog)
            .aria_label(label.clone())
            .track_focus(&focus)
            .size_full()
            .flex()
            .flex_col()
            .pb(ThemeSpace::GROUP)
            .bg(theme.color(GpuiThemeColor::BACKDROP))
            .on_key_down(cx.listener(Self::key))
            .on_click(move |event, window, cx| {
                // GPUI makes Space and Enter on the focused lightbox a click too.
                if !event.is_keyboard() {
                    on_dismiss(window, cx);
                }
            })
            .child(
                div()
                    .relative()
                    .w_full()
                    .flex_grow(1.)
                    .min_h_0()
                    .child(div().absolute().inset_0().child(pixels))
                    .child(stage),
            )
            .child(GpuiLightboxCaption::element(label, discogs, theme, cx))
            .when_some(strip, |view, strip| view.child(strip));
        ControlElement::modal(view)
    }
}
