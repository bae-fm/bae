//! The page of a work the library lacks: its read while it shows, which has bae read the
//! work from MusicBrainz, and the page once it arrives, with the head, the people who wrote
//! the work, the works that are its parts and its link to MusicBrainz.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_catalog_name,
    bridge_words::{BridgeText, DisplayError, LocalizedFailure, StatusTone},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeCatalog, BridgeError, BridgeErrorCategory, BridgeKeptLackedWork, BridgeLackedFailure,
    BridgeLackedWork, BridgeLackedWorkContent, BridgeLackedWorkPart, BridgeLackedWorkWriter,
    SiteMarkKind,
};
use bae_gpui_bae_kit_services::{DetailReader, ImageCore, WorkPageReads};
use bae_gpui_bae_kit_store::Delivery;
use bae_gpui_bae_kit_views::{
    shot_elements::shown_text, view_work_counter::ViewWorkCounter, GpuiNotice, GpuiSpinner,
    NoticeDetails, NoticeHeading, NoticeLook,
};
use bae_gpui_components::{GpuiLinkText, GpuiNote, GpuiSiteLink, GpuiSiteLinks};
use bae_gpui_library_kit::{
    LibraryRowAction, LibraryRowFace, LibraryRowPicture, LibraryRowPlace, LibraryRowShown,
};
use bae_gpui_page_heading::PageScroll;
use gpui::{
    div, point, px, AnyElement, Context, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, Role, ScrollEvent, ScrollHandle, SharedString,
    StatefulInteractiveElement, Styled, Window, WindowId,
};

use crate::{
    page_parts::row_press, GpuiLibraryPage, GpuiListHeading, LibraryPagePlace, LibraryPageServices,
};

/// The page of the lacked work the person picked, whose read it keeps open.
pub struct GpuiLackedWork<S, I: ImageCore> {
    services: LibraryPageServices<S, I>,
    reader: DetailReader<BridgeLackedWork>,
    window: WindowId,
    /// The page as its read last returned it.
    page: Option<BridgeLackedWork>,
    /// Why the read failed, while there is no page to show.
    error: Option<DisplayError>,
    details_focus: FocusHandle,
    scroll: ScrollHandle,
    heading: PageScroll,
}

impl<S, I> GpuiLackedWork<S, I>
where
    S: WorkPageReads + 'static,
    I: ImageCore,
{
    /// The page of the lacked work whose MusicBrainz id is `work`.
    pub fn new(
        work: String,
        services: LibraryPageServices<S, I>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(services.pictures.strings(), |_, _, cx| cx.notify()).detach();
        cx.observe(services.pictures.theme(), |_, _, cx| cx.notify()).detach();
        let heading = PageScroll::appeared(&services.scrolls, px(0.), true, cx);
        let mut page = Self {
            window: window.window_handle().window_id(),
            services,
            reader: DetailReader::default(),
            page: None,
            error: None,
            details_focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            heading,
        };
        page.show(work, cx);
        page
    }

    /// Show the page of the lacked work `work` in place of the one shown before.
    pub fn show(&mut self, work: String, cx: &mut Context<Self>) {
        self.page = None;
        self.error = None;
        self.scroll.set_offset(point(px(0.), px(0.)));
        self.heading.moved(px(0.), cx);
        let pictures = &self.services.pictures;
        let opened = self.reader.show_with_context(
            work,
            |work| pictures.people().lacked_work(work.clone()),
            pictures.unanswered(),
            cx,
            |page: &mut Self, _, answer, cx| {
                page.receive(answer, cx);
                Delivery::Changed
            },
            pictures.cancel_failed(),
        );
        if let Err(error) = opened {
            self.receive(Err(error), cx);
        }
        cx.notify();
    }

    /// Take an answer of the read. A page that shows keeps what it has through a failure,
    /// which an alert says.
    fn receive(
        &mut self,
        answer: Result<Option<BridgeLackedWork>, BridgeError>,
        cx: &mut Context<Self>,
    ) {
        match answer {
            Ok(page) => {
                self.page = page;
                self.error = None;
            }
            Err(error) if self.page.is_some() => {
                self.services.pictures.show_error(self.window, &error, cx);
            }
            Err(error) => {
                self.error = error.display_error(self.services.pictures.strings().read(cx));
            }
        }
        cx.notify();
    }

    /// Say how far the page is scrolled from its top. A wheel turn can take the handle's
    /// offset past either end until the page lays out again.
    fn scrolled(&mut self, cx: &mut Context<Self>) {
        let top = (-self.scroll.offset().y).clamp(px(0.), self.scroll.max_offset().y);
        self.heading.moved(top, cx);
    }

    fn content(
        &self,
        page: &BridgeLackedWork,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let content = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::GROUP)
            .p(GpuiLibraryPage::INSET)
            .child(
                GpuiThemeTextStyle::TITLE
                    .styled_div(true)
                    .id("lacked-work-title")
                    .role(Role::Heading)
                    .aria_label(SharedString::from(page.title.clone()))
                    .line_clamp(2)
                    .child(shown_text(SharedString::from(page.title.clone()), cx)),
            )
            .child(self.kind(page, theme, cx));
        let content = match &page.content {
            BridgeLackedWorkContent::Fetching => {
                let words = self.services.pictures.strings().read(cx);
                let line = text!(words, Person, "Fetching credits and parts…").into_owned();
                let spinner = GpuiSpinner::new(line, theme);
                content.child(div().flex().justify_center().py(ThemeSpace::PAGE).child(spinner))
            }
            BridgeLackedWorkContent::Unread { failure } => {
                let line = unread_line(*failure, self.services.pictures.strings().read(cx));
                content.child(GpuiNote(line.into()).element(theme, cx))
            }
            BridgeLackedWorkContent::Kept { work } => self.kept(content, work, theme, window, cx),
        };
        content.child(div().pt(ThemeSpace::GROUP).child(self.link(page, theme))).into_any_element()
    }

    /// The work's type where MusicBrainz states one, over the line that says the library
    /// lacks it, or once the library holds it a link to its page there.
    fn kind(
        &self,
        page: &BridgeLackedWork,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let work_type = match &page.content {
            BridgeLackedWorkContent::Kept { work } => work.work_type.clone(),
            BridgeLackedWorkContent::Fetching | BridgeLackedWorkContent::Unread { .. } => None,
        };
        let words = self.services.pictures.strings().read(cx);
        let library = match &page.held_work_id {
            Some(work) => {
                let (ui, work) = (self.services.pictures.ui().clone(), work.clone());
                let link = GpuiLinkText {
                    id: "lacked-work-view-in-library".into(),
                    text: text!(words, Localizable, "View in library").into_owned().into(),
                    tint: Some(theme.accent()),
                    theme,
                    open: Rc::new(move |_, cx| {
                        let work = work.clone();
                        ui.update(cx, |ui, cx| ui.open_work(work, cx));
                    }),
                };
                link.into_any_element()
            }
            None => {
                let lacked = text!(words, Person, "Not in your library").into_owned();
                shown_text(SharedString::from(lacked), cx).into_any_element()
            }
        };
        div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::INLINE)
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .children(work_type.map(|work_type| {
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .child(shown_text(SharedString::from(work_type), cx))
            }))
            .child(GpuiThemeTextStyle::BODY.styled_div(true).child(library))
    }

    /// The writers under Credits and the parts under Works, each where the work has any.
    fn kept(
        &self,
        content: gpui::Div,
        work: &BridgeKeptLackedWork,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let mut content = content;
        if !work.writers.is_empty() {
            let words = self.services.pictures.strings().read(cx);
            let title = text!(words, Localizable, "Credits").into_owned();
            let rows: Vec<AnyElement> = work
                .writers
                .iter()
                .enumerate()
                .map(|(at, writer)| self.writer(at, writer, window, cx))
                .collect();
            content = content.child(self.heading(title, theme, cx)).child(rows_of(rows));
        }
        if !work.parts.is_empty() {
            let words = self.services.pictures.strings().read(cx);
            let title = text!(words, Localizable, "Works").into_owned();
            let rows: Vec<AnyElement> = work
                .parts
                .iter()
                .enumerate()
                .map(|(at, part)| self.part(at, part, window, cx))
                .collect();
            content = content.child(self.heading(title, theme, cx)).child(rows_of(rows));
        }
        content
    }

    fn heading(&self, title: String, theme: GpuiTheme, cx: &mut Context<Self>) -> AnyElement {
        let direction = TextDirection::translated(self.services.pictures.strings().read(cx));
        let heading =
            GpuiListHeading { title: title.into(), count: None, see_all: None, direction };
        heading.element(theme, cx).into_any_element()
    }

    fn writer(
        &self,
        at: usize,
        writer: &BridgeLackedWorkWriter,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = ElementId::Name(format!("lacked-writer:{at}").into());
        let ui = self.services.pictures.ui().clone();
        let link = writer.link.clone();
        let press = row_press(&id, window, cx, move |_, cx| {
            ui.update(cx, |ui, cx| ui.open_link(link.clone(), cx));
        });
        let role = writer.role.text(self.services.pictures.strings().read(cx));
        let shown = LibraryRowShown {
            picture: LibraryRowPicture::Cover(writer.picture.clone()),
            title: writer.name.clone().into(),
            subtitle: Some(role.into()),
            chip: None,
            action: LibraryRowAction::Opens(press),
            selected: false,
            dropping: false,
            not_in_library: false,
        };
        let face = LibraryRowFace::Shown(shown);
        self.services.library_row(id, face, LibraryRowPlace::Page, window, cx)
    }

    fn part(
        &self,
        at: usize,
        part: &BridgeLackedWorkPart,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = ElementId::Name(format!("lacked-part:{at}").into());
        let ui = self.services.pictures.ui().clone();
        let page = part.page.clone();
        let press = row_press(&id, window, cx, move |_, cx| {
            ui.update(cx, |ui, cx| ui.open_work_page(page.clone(), cx));
        });
        let shown = LibraryRowShown {
            picture: LibraryRowPicture::Cover(None),
            title: part.title.clone().into(),
            subtitle: part.writers.clone().map(Into::into),
            chip: None,
            action: LibraryRowAction::Opens(press),
            selected: false,
            dropping: false,
            not_in_library: false,
        };
        let face = LibraryRowFace::Shown(shown);
        self.services.library_row(id, face, LibraryRowPlace::Page, window, cx)
    }

    /// The work's page on MusicBrainz.
    fn link(&self, page: &BridgeLackedWork, theme: GpuiTheme) -> impl IntoElement {
        let name = SharedString::from(bridge_catalog_name(BridgeCatalog::MusicBrainz));
        let open = self.services.web_page_opener();
        let url = page.musicbrainz_url.clone();
        GpuiSiteLinks(vec![GpuiSiteLink {
            mark: SiteMarkKind::from(BridgeCatalog::MusicBrainz),
            id: "lacked-work-musicbrainz".into(),
            name,
            open: Rc::new(move |window, cx| open(url.clone(), window, cx)),
        }])
        .element(theme)
    }
}

/// What the page says of why it has no credits or parts of the work.
fn unread_line(failure: BridgeLackedFailure, words: &Strings) -> String {
    let catalog = bridge_catalog_name(BridgeCatalog::MusicBrainz);
    match failure {
        BridgeLackedFailure::Unreachable => text!(
            words,
            Person,
            "bae cannot reach %@, so there are no credits or parts yet.",
            catalog
        )
        .into_owned(),
        // MusicBrainz takes no key, so only a Discogs page meets these.
        BridgeLackedFailure::NeedsKey => BridgeErrorCategory::DiscogsKeyMissing.text(words),
        BridgeLackedFailure::KeyRefused => {
            text!(words, Person, "Discogs refused the API key. Change it in import settings.")
                .into_owned()
        }
        BridgeLackedFailure::NoRecord => text!(
            words,
            Person,
            "%@ has no record of this work, so there are no credits or parts.",
            catalog
        )
        .into_owned(),
        BridgeLackedFailure::Unreadable => text!(
            words,
            Person,
            "bae could not read this work from %@, so there are no credits or parts.",
            catalog
        )
        .into_owned(),
    }
}

/// Rows a hairline apart.
fn rows_of(rows: Vec<AnyElement>) -> impl IntoElement {
    div().flex().flex_col().gap(ThemeSpace::HAIRLINE).children(rows)
}

impl<S, I> Render for GpuiLackedWork<S, I>
where
    S: WorkPageReads + 'static,
    I: ImageCore,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.services.pictures.theme().read(cx).theme();
        let direction = TextDirection::translated(self.services.pictures.strings().read(cx));
        let content = match (&self.page, &self.error) {
            (Some(page), _) => {
                let page = page.clone();
                let content = self.content(&page, theme, window, cx);
                // The scroll's own handler moves the offset in this same event, so the page
                // reads it after.
                let wheel = cx.listener(|_, _: &ScrollEvent, window, cx| {
                    cx.defer_in(window, |page, _, cx| page.scrolled(cx));
                });
                div()
                    .id("lacked-work-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .on_scroll(wheel)
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(content)
                    .into_any_element()
            }
            (None, Some(error)) => {
                let strings = self.services.pictures.strings().read(cx);
                let title =
                    text!(strings, Localizable, "Could not load this work").into_owned().into();
                let heading = NoticeHeading::Titled { title, advice: None, listed: Vec::new() };
                let look = NoticeLook::Centered(Default::default());
                let mut notice =
                    GpuiNotice::new("lacked-work-failure", heading, StatusTone::Danger, look);
                notice.details = NoticeDetails::alert(
                    self.services.stack.downgrade(),
                    self.services.pictures.strings().clone(),
                    self.details_focus.clone(),
                    error,
                );
                notice.element(theme, strings, cx).into_any_element()
            }
            (None, None) => div().size_full().into_any_element(),
        };
        let page = GpuiLibraryPage { place: LibraryPagePlace::InPlace, theme, direction };
        page.element(content)
    }
}
