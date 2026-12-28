use bae_gpui_bae_kit::bridge_words::SourceNamed;
use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    BridgeFetchedSource, BridgePersonPicture, BridgePictureTurn,
};
use bae_gpui_bae_kit_services::{
    ImageCore, KeyedRead, PersonEditorReads, PersonSources, PersonWrites,
};
use bae_gpui_bae_kit_store::PulledValues;
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shown_text, view_work_counter::ViewWorkCounter, ButtonAction,
    ButtonKind, ButtonSize, ButtonTone, GpuiButton, GpuiDivider,
};
use bae_gpui_components::{Artwork, ArtworkMask, GpuiDiscogsDataNotice, OpenWebPage};
use gpui::{
    div, px, AnyElement, Context, Entity, EventEmitter, FocusHandle, IntoElement, ParentElement,
    Pixels, Render, StyleRefinement, Styled, Window,
};
use url::Url;

use crate::{kept_pictures::kept_face, PictureServices, PictureWriter, RemotePicture};

/// A picture the person picked: one the person keeps, or one a source shows at an address.
#[derive(Clone, PartialEq)]
pub enum PicturePick {
    Kept {
        picture_id: String,
    },
    /// `discogs_page` is the page the Discogs data notice beside a picture from Discogs opens.
    Source {
        source: BridgeFetchedSource,
        url: String,
        discogs_page: Option<Url>,
    },
}

/// The picture the viewer shows, with what its read answered about it.
#[derive(Clone, PartialEq)]
enum ViewedPicture {
    Kept(BridgePersonPicture),
    Source { source: BridgeFetchedSource, url: String, discogs_page: Option<Url>, kept: bool },
}

/// The person removed the picked picture, so nothing is picked.
pub(crate) struct PickRemoved;

const PICTURE: Pixels = px(300.);
/// The width of the viewer's column, with the hairline on its left.
pub(crate) const COLUMN: Pixels = px(449.);

/// The picture picked in the pictures sheet, large, with whose it is, where it is from and
/// Discogs' data notice for a picture from Discogs, then its actions: a kept picture offers
/// Remove and Use as main, a source's picture offers Keep.
pub struct GpuiPictureViewer<S, H> {
    services: PictureServices<S, H>,
    person_id: String,
    person_name: String,
    writer: Entity<PictureWriter<S, H>>,
    open_web_page: OpenWebPage,
    /// The read of the picked picture, whose answer is nothing for a kept picture that is gone.
    read: KeyedRead<PicturePick, Option<ViewedPicture>>,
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
    /// its actions, and `open_web_page` opens the page of a Discogs data notice.
    pub fn new(
        services: PictureServices<S, H>,
        person_id: String,
        person_name: String,
        writer: Entity<PictureWriter<S, H>>,
        open_web_page: OpenWebPage,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&services.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&services.theme, |_, _, cx| cx.notify()).detach();
        let read = KeyedRead::new(cx);
        cx.observe(read.shown(), |_, _, cx| cx.notify()).detach();
        Self {
            services,
            person_id,
            person_name,
            writer,
            open_web_page,
            read,
            remove_focus: cx.focus_handle(),
            keep_focus: cx.focus_handle(),
        }
    }

    /// The viewer as the sheet embeds it: a column of the sheet's height, drawn again only when
    /// what it shows changes.
    pub(crate) fn column(viewer: Entity<Self>) -> impl IntoElement {
        viewer.cached(StyleRefinement::default().flex_none().w(COLUMN).h_full())
    }

    pub fn show(&mut self, pick: Option<PicturePick>, window: &Window, cx: &mut Context<Self>) {
        let Some(pick) = pick else {
            drop(self.read.hide(cx));
            return;
        };
        let window = window.window_handle().window_id();
        let person = self.person_id.clone();
        let people = &self.services.people;
        let opened = self.read.show(
            pick,
            |pick| match pick {
                PicturePick::Kept { picture_id } => {
                    let values = people.person_picture(person, picture_id.clone())?;
                    Ok(PulledValues::map(values, |picture| picture.map(ViewedPicture::Kept)))
                }
                PicturePick::Source { source, url, discogs_page } => {
                    let values = people.source_picture_kept(person, url.clone())?;
                    let (source, url) = (*source, url.clone());
                    let discogs_page = discogs_page.clone();
                    Ok(PulledValues::map(values, move |kept| {
                        let (url, discogs_page) = (url.clone(), discogs_page.clone());
                        Some(ViewedPicture::Source { source, url, discogs_page, kept })
                    }))
                }
            },
            &self.services.unanswered,
            cx,
            |viewer| &mut viewer.read,
            move |viewer, error, cx| viewer.services.show_error(window, &error, cx),
            self.services.cancel_failed(),
        );
        if let Err(error) = opened {
            self.services.show_error(window, &error, cx);
        }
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
        GpuiButton::new(kind, ButtonSize::Regular, ButtonTone::Inherited).element(
            control,
            theme,
            ButtonAction::Press,
            move |window, cx| {
                viewer.update_unless_released(cx, |viewer, cx| action(viewer, window, cx))
            },
            cx,
        )
    }

    fn detail(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let theme = self.services.theme.read(cx).theme();
        let style = Artwork {
            mask: ArtworkMask::Rounded(ThemeRadius::COVER),
            ..Artwork::square(PICTURE, theme)
        };
        let viewed = self.read.shown().read(cx).as_ref()?.value.clone()?;
        // `from` is the line that says where the picture is from, which a source's picture from
        // Discogs leaves to the data notice.
        let (picture, from, discogs_page, actions) = match viewed {
            ViewedPicture::Kept(shown) => {
                let id = shown.picture_id.clone();
                let is_main = shown.is_main;
                let picture = kept_face(
                    &self.services,
                    "viewer-kept-picture",
                    &shown,
                    style,
                    BridgePictureTurn::Focused,
                    window,
                    cx,
                );
                let strings = self.services.strings.read(cx);
                let from = text!(strings, Localizable, "Kept in your library").into_owned();
                let discogs_page = shown.discogs_page.clone();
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
                (picture, Some(from), discogs_page, actions)
            }
            ViewedPicture::Source { source, url, discogs_page, kept } => {
                let strings = self.services.strings.read(cx);
                let from = discogs_page.is_none().then(|| {
                    let name = source.name(strings);
                    text!(strings, Localizable, "From %@, not kept", name.as_ref()).into_owned()
                });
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
                (picture, from, discogs_page, vec![keep])
            }
        };
        let notice = discogs_page.map(|page| GpuiDiscogsDataNotice {
            id: "picture-viewer-discogs-data-notice".into(),
            page,
            on_stage: false,
            theme,
            open: self.open_web_page.clone(),
        });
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
                        .child(shown_text(self.person_name.clone(), cx)),
                )
                .children(from.map(|from| {
                    GpuiThemeTextStyle::DETAIL
                        .styled_div(true)
                        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                        .child(shown_text(from, cx))
                }))
                .children(notice)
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
        let well = div()
            .flex_1()
            .min_w_0()
            .p(ThemeSpace::SECTION)
            .bg(theme.surfaces().well)
            .children(detail);
        div()
            .h_full()
            .flex_none()
            .w(COLUMN)
            .flex()
            .child(GpuiDivider::vertical().element(theme, window))
            .child(well)
    }
}
