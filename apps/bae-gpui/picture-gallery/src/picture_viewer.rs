use bae_gpui_bae_kit::bridge_words::SourceNamed;
use bae_gpui_bae_kit::{
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    BridgeCoverImageSource, BridgeError, BridgeFetchedSource, BridgePersonPicture, ImageTurn,
};
use bae_gpui_bae_kit_services::{
    ImageContent, ImageCore, PersonEditorReads, PersonSources, PersonWrites,
};
use bae_gpui_bae_kit_store::{Delivery, PulledValues, ScreenSubscription};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shot_text, view_work_counter::ViewWorkCounter, ButtonAction,
    ButtonKind, GpuiButton,
};
use bae_gpui_components::{Artwork, ArtworkMask};
use gpui::{
    div, px, AnyElement, Context, Entity, EventEmitter, FocusHandle, IntoElement, ParentElement,
    Pixels, Render, Styled, Window, WindowId,
};
use std::sync::Arc;

use crate::{PictureServices, PictureWriter, RemotePicture};

/// A picture the person picked: one the person keeps, or one a source shows at an address.
#[derive(Clone, PartialEq)]
pub enum PicturePick {
    Kept { picture_id: String },
    Source { source: BridgeFetchedSource, url: String },
}

/// The picture the viewer shows, with what its read answered about it.
#[derive(PartialEq)]
enum Shown {
    Kept(BridgePersonPicture),
    Source { source: BridgeFetchedSource, url: String, kept: bool },
}

/// The person removed the picked picture, so nothing is picked.
pub(crate) struct PickRemoved;

const PICTURE: Pixels = px(300.);
const WIDTH: Pixels = px(400.);

/// The picture picked in the pictures sheet, large, with whose it is and where it is from, then
/// its actions: a kept picture offers Remove and Use as main, a source's picture offers Keep.
pub struct GpuiPictureViewer<S, H> {
    services: PictureServices<S, H>,
    person_id: String,
    person_name: String,
    writer: Entity<PictureWriter<S, H>>,
    pick: Option<PicturePick>,
    /// The last answer, which stays until the next pick's read answers.
    shown: Option<Shown>,
    read: ScreenSubscription,
    remove_focus: FocusHandle,
    keep_focus: FocusHandle,
}

impl<S: 'static, H: 'static> EventEmitter<PickRemoved> for GpuiPictureViewer<S, H> {}

impl<S, H> GpuiPictureViewer<S, H>
where
    S: PersonEditorReads + PersonSources + PersonWrites,
    H: ImageCore,
{
    /// The viewer of the pictures of the person `person_id`, with nothing picked. `writer` runs
    /// its actions.
    pub fn new(
        services: PictureServices<S, H>,
        person_id: String,
        person_name: String,
        writer: Entity<PictureWriter<S, H>>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&services.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&services.theme, |_, _, cx| cx.notify()).detach();
        Self {
            services,
            person_id,
            person_name,
            writer,
            pick: None,
            shown: None,
            read: ScreenSubscription::default(),
            remove_focus: cx.focus_handle(),
            keep_focus: cx.focus_handle(),
        }
    }

    pub fn show(&mut self, pick: Option<PicturePick>, window: &Window, cx: &mut Context<Self>) {
        if self.pick == pick {
            return;
        }
        self.pick = pick.clone();
        let window = window.window_handle().window_id();
        let person = self.person_id.clone();
        match pick {
            None => {
                drop(self.read.stop());
                self.shown = None;
                cx.notify();
            }
            Some(PicturePick::Kept { picture_id }) => {
                let values = self.services.people.person_picture(person, picture_id);
                self.follow(values, |picture| picture.map(Shown::Kept), window, cx);
            }
            Some(PicturePick::Source { source, url }) => {
                let values = self.services.people.source_picture_kept(person, url.clone());
                let shown = move |kept| Some(Shown::Source { source, url: url.clone(), kept });
                self.follow(values, shown, window, cx);
            }
        }
    }

    /// Follow the read of the new pick, which ends the read of the earlier one.
    fn follow<V: Send + 'static>(
        &mut self,
        values: Result<Arc<PulledValues<V>>, BridgeError>,
        shown: impl Fn(V) -> Option<Shown> + 'static,
        window: WindowId,
        cx: &mut Context<Self>,
    ) {
        let values = match values {
            Ok(values) => values,
            Err(error) => {
                drop(self.read.stop());
                return self.services.show_error(window, &error, cx);
            }
        };
        self.read.start_with_context(
            values,
            &self.services.unanswered,
            cx,
            move |viewer, answer, cx| match answer {
                Ok(value) => {
                    let next = shown(value);
                    if viewer.shown == next {
                        return Delivery::Unchanged;
                    }
                    viewer.shown = next;
                    Delivery::Changed
                }
                Err(error) => {
                    viewer.services.show_error(window, &error, cx);
                    Delivery::Unchanged
                }
            },
            |_| {},
            self.services.cancel_failed(),
        );
    }

    fn remove(&mut self, picture_id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.show(None, window, cx);
        cx.emit(PickRemoved);
        self.writer.update(cx, |writer, cx| writer.remove(picture_id, window, cx));
    }

    fn button(
        &self,
        control: Control,
        kind: ButtonKind,
        theme: GpuiTheme,
        action: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        cx: &Context<Self>,
    ) -> AnyElement {
        let viewer = cx.weak_entity();
        GpuiButton { kind, ..Default::default() }.element(
            control,
            theme,
            ButtonAction::Press,
            move |window, cx| drop(viewer.update(cx, |viewer, cx| action(viewer, window, cx))),
            cx,
        )
    }

    fn detail(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let theme = self.services.theme.read(cx).theme();
        let style = Artwork {
            mask: ArtworkMask::Rounded(ThemeRadius::COVER),
            ..Artwork::square(PICTURE, theme)
        };
        let (picture, from, actions) = match self.shown.as_ref()? {
            Shown::Kept(shown) => {
                let id = shown.picture_id.clone();
                let is_main = shown.is_main;
                let source = shown
                    .image
                    .clone()
                    .map(|image| ImageContent::Picture(BridgeCoverImageSource::Library { image }));
                let picture = match source {
                    Some(source) => {
                        let images = self.services.images.clone();
                        self.services.strings.update(cx, |strings, cx| {
                            let key = "viewer-kept-picture";
                            style.load(
                                key,
                                Some(source),
                                ImageTurn::Focused,
                                &images,
                                strings,
                                window,
                                cx,
                            )
                        })
                    }
                    None => style.face(None, None, cx),
                };
                let strings = self.services.strings.read(cx);
                let from = text!(strings, Localizable, "Kept in your library").into_owned();
                let remove = Control::new(
                    "picture-remove",
                    text!(strings, Localizable, "Remove"),
                    &self.remove_focus,
                );
                let main = Control::new(
                    "picture-use-as-main",
                    text!(strings, Localizable, "Use as main"),
                    &self.keep_focus,
                )
                .enabled(!is_main);
                let removed = id.clone();
                let actions = vec![
                    self.button(
                        remove,
                        ButtonKind::Secondary,
                        theme,
                        move |viewer, window, cx| viewer.remove(removed.clone(), window, cx),
                        cx,
                    ),
                    self.button(
                        main,
                        ButtonKind::Primary,
                        theme,
                        move |viewer, window, cx| {
                            viewer
                                .writer
                                .update(cx, |writer, cx| writer.set_main(id.clone(), window, cx));
                        },
                        cx,
                    ),
                ];
                (picture, from, actions)
            }
            Shown::Source { source, url, kept } => {
                let (kept, url) = (*kept, url.clone());
                let strings = self.services.strings.read(cx);
                let name = source.name(strings);
                let from =
                    text!(strings, Localizable, "From %@, not kept", name.as_ref()).into_owned();
                let label = if kept {
                    text!(strings, Localizable, "Kept")
                } else {
                    text!(strings, Localizable, "Keep")
                };
                let keep = Control::new("picture-keep", label, &self.keep_focus).enabled(!kept);
                let picture = RemotePicture::element(
                    &self.services,
                    "viewer-source-picture",
                    &url,
                    style,
                    window,
                    cx,
                );
                let keep = self.button(
                    keep,
                    ButtonKind::Primary,
                    theme,
                    move |viewer, window, cx| {
                        viewer.writer.update(cx, |writer, cx| {
                            writer.keep_source_picture(url.clone(), window, cx)
                        });
                    },
                    cx,
                );
                (picture, from, vec![keep])
            }
        };
        Some(
            div()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .gap(ThemeSpace::COMPACT)
                .child(picture)
                .child(
                    GpuiThemeTextStyle::HEADING
                        .styled_div(true)
                        .child(shot_text(self.person_name.clone(), cx)),
                )
                .child(
                    GpuiThemeTextStyle::DETAIL
                        .styled_div(true)
                        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                        .child(shot_text(from, cx)),
                )
                .child(
                    div().flex().gap(ThemeSpace::RELATED).pt(ThemeSpace::GROUP).children(actions),
                )
                .into_any_element(),
        )
    }
}

impl<S, H> Render for GpuiPictureViewer<S, H>
where
    S: PersonEditorReads + PersonSources + PersonWrites,
    H: ImageCore,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let detail = self.detail(window, cx);
        let theme = self.services.theme.read(cx).theme();
        div()
            .h_full()
            .flex_none()
            .w(WIDTH + ThemeSpace::SECTION * 2.)
            .p(ThemeSpace::SECTION)
            .bg(theme.surfaces().well)
            .children(detail)
    }
}
