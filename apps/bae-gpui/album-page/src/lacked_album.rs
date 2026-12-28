//! The page of an album the library lacks: its read while it shows, which has bae read the
//! album from its catalog, and the page once it arrives, with the cover, the catalogs' links
//! and the Discogs data notice at the left, and the head over the tracks and credits at the
//! right.

use std::{rc::Rc, sync::Arc};

use bae_gpui_album_tracks::{
    read_failure, CreditsParts, GpuiTrackLead, GpuiTrackRow, TrackRowLead, TrackRowPlace,
};
use bae_gpui_bae_kit::{
    bridge_catalog_name,
    bridge_words::{BridgeText, DisplayError, LocalizedFailure},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, ThemeSpace},
    BridgeCoverImageSource, BridgeCreditLine, BridgeCreditedName, BridgeError, BridgeErrorCategory,
    BridgeImageRef, BridgeKeptLackedAlbum, BridgeLackedAlbum, BridgeLackedAlbumContent,
    BridgeLackedFailure, BridgeLackedTrack, BridgeLackedTrackGroup, BridgePictureTurn,
    BridgeTrackRating, SiteMarkKind,
};
use bae_gpui_bae_kit_services::{
    AlbumDetailsReads, DetailReader, ImageContent, ImageCore, ImageStore,
};
use bae_gpui_bae_kit_store::{Delivery, UnansweredCount};
use bae_gpui_bae_kit_views::{
    shot_elements::labelled_image, view_work_counter::ViewWorkCounter, GpuiSpinner, NoticeDetails,
    WindowAction,
};
use bae_gpui_components::{
    Artwork, GpuiDiscogsDataNotice, GpuiNote, GpuiSiteLink, GpuiSiteLinks, OpenWebPage,
};
use bae_gpui_services::ui_store::UiStore;
use gpui::{
    div, point, px, AnyElement, App, Context, ElementId, Entity, EventEmitter, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, Pixels, Render, Role, ScrollEvent,
    ScrollHandle, SharedString, StatefulInteractiveElement, Styled, Window, WindowId,
};

use crate::{
    details_credits::GpuiDetailsCredits, DrawPicture, GpuiAlbumHeader, GpuiTrackColumns,
    HeaderUnder, TrackColumnsGroup,
};

/// The left column's width, and the cover's side.
const SIDE: Pixels = px(300.);
/// A track's row, and one with the track's artists under its title.
const ROW_HEIGHT: Pixels = px(40.);
const ROW_HEIGHT_WITH_ARTISTS: Pixels = px(52.);

/// How far the page is scrolled from its top, which the heading over it follows.
pub struct LackedAlbumScrolled(pub Pixels);

/// The window's parts a lacked album's page opens with.
#[derive(Clone)]
pub struct LackedAlbumParts {
    open_web_page: OpenWebPage,
    ui: Entity<UiStore>,
    unanswered: UnansweredCount,
}

impl LackedAlbumParts {
    /// The parts of a window whose `ui` shows a failed read, which counts its reads not yet
    /// answered in `unanswered`. `open_web_page` opens a catalog's page, or the page with
    /// the album's Discogs data.
    pub fn new(
        open_web_page: OpenWebPage,
        ui: Entity<UiStore>,
        unanswered: UnansweredCount,
    ) -> Self {
        Self { open_web_page, ui, unanswered }
    }
}

/// The page of the lacked album the person picked, whose read it keeps open.
pub struct GpuiLackedAlbum<R, I: ImageCore> {
    reads: Arc<R>,
    reader: DetailReader<BridgeLackedAlbum>,
    images: ImageStore<I>,
    credits: CreditsParts,
    parts: LackedAlbumParts,
    window: WindowId,
    /// The page as its read last returned it.
    page: Option<BridgeLackedAlbum>,
    /// Why the read failed, while there is no page to show.
    error: Option<DisplayError>,
    details_focus: FocusHandle,
    scroll: ScrollHandle,
}

impl<R: 'static, I: ImageCore> EventEmitter<LackedAlbumScrolled> for GpuiLackedAlbum<R, I> {}

impl<R, I> GpuiLackedAlbum<R, I>
where
    R: AlbumDetailsReads + 'static,
    I: ImageCore,
{
    /// The page of the lacked album `item`, which `reads` follows. `credits` opens the pages
    /// of the people and works it names.
    pub fn new(
        item: String,
        reads: Arc<R>,
        images: ImageStore<I>,
        credits: CreditsParts,
        parts: LackedAlbumParts,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&credits.theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&credits.strings, |_, _, cx| cx.notify()).detach();
        let mut page = Self {
            reads,
            reader: DetailReader::default(),
            images,
            credits,
            parts,
            window: window.window_handle().window_id(),
            page: None,
            error: None,
            details_focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
        };
        page.show(item, cx);
        page
    }

    /// Show the page of the lacked album `item` in place of the one shown before.
    pub fn show(&mut self, item: String, cx: &mut Context<Self>) {
        self.page = None;
        self.error = None;
        self.scroll.set_offset(point(px(0.), px(0.)));
        cx.emit(LackedAlbumScrolled(px(0.)));
        let reads = self.reads.clone();
        let on_cancel_error = self.credits.on_cancel_error.clone();
        let opened = self.reader.show_with_context(
            item,
            |item| reads.lacked_album(item.clone()),
            &self.parts.unanswered,
            cx,
            |page: &mut Self, _, answer, cx| {
                page.receive(answer, cx);
                Delivery::Changed
            },
            move |error| on_cancel_error(error),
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
        answer: Result<Option<BridgeLackedAlbum>, BridgeError>,
        cx: &mut Context<Self>,
    ) {
        match answer {
            Ok(page) => {
                self.page = page;
                self.error = None;
            }
            Err(error) => {
                let Some(error) = error.display_error(self.credits.strings.read(cx)) else {
                    return;
                };
                if self.page.is_some() {
                    let window = self.window;
                    self.parts.ui.update(cx, |ui, cx| ui.show_error(window, error, None, cx));
                } else {
                    self.error = Some(error);
                }
            }
        }
        cx.notify();
    }

    /// Say how far the page is scrolled from its top. A wheel turn can take the handle's
    /// offset past either end until the page lays out again.
    fn scrolled(&mut self, cx: &mut Context<Self>) {
        let top = (-self.scroll.offset().y).clamp(px(0.), self.scroll.max_offset().y);
        cx.emit(LackedAlbumScrolled(top));
    }

    fn content(&self, page: &BridgeLackedAlbum, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = self.credits.theme.read(cx).theme();
        let images = self.images.clone();
        let mut picture = move |id: ElementId,
                                image: Option<&BridgeImageRef>,
                                artwork: Artwork,
                                words: &Strings,
                                window: &mut Window,
                                cx: &mut App| {
            let source: Option<ImageContent> =
                image.cloned().map(|image| BridgeCoverImageSource::Library { image }.into());
            artwork.load(id, source, BridgePictureTurn::Visible, &images, words, window, cx)
        };
        let side = self.side(page, theme, window, cx);
        let artists = artists(page);
        let under = match &page.held_album_id {
            Some(album) => HeaderUnder::InLibrary(self.open_held(album.clone())),
            None => HeaderUnder::NotInLibrary,
        };
        let head = GpuiAlbumHeader {
            title: &page.title,
            artists: &artists,
            year: page.year,
            open_artist: self.credits.open_link.clone(),
            under,
        }
        .element(theme, &self.credits.strings, window, cx);
        let main = div().flex_1().min_w_0().flex().flex_col().gap(ThemeSpace::SECTION).child(head);
        let main = match &page.content {
            BridgeLackedAlbumContent::Fetching { .. } => {
                let words = self.credits.strings.read(cx);
                let line = text!(words, Person, "Fetching tracks and credits…").into_owned();
                let spinner = GpuiSpinner::new(line, theme);
                main.child(div().flex().justify_center().py(ThemeSpace::PAGE).child(spinner))
            }
            BridgeLackedAlbumContent::Unread { catalog, failure, .. } => {
                let line = unread_line(*failure, catalog, self.credits.strings.read(cx));
                main.child(GpuiNote(line.into()).element(theme, cx))
            }
            BridgeLackedAlbumContent::Kept { album } => {
                let tracks = self.tracks(&album.track_groups, theme, window, cx);
                let sections = self.sections(album, theme, &mut picture, window, cx);
                main.child(tracks).children(sections)
            }
        };
        div()
            .flex()
            .items_start()
            .gap(ThemeSpace::PAGE)
            .p(ThemeSpace::SECTION)
            .child(side)
            .child(main)
            .into_any_element()
    }

    /// Opens the page of the album the library holds by the id `album`.
    fn open_held(&self, album: String) -> WindowAction {
        let ui = self.parts.ui.clone();
        Rc::new(move |_, cx| {
            let album = album.clone();
            ui.update(cx, |ui, cx| ui.navigate_to_album(album, None, None, cx));
        })
    }

    /// The cover, the catalogs' links and the Discogs data notice.
    fn side(
        &self,
        page: &BridgeLackedAlbum,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let source = page.cover_url.clone().map(|url| ImageContent::CatalogCover { url });
        let cover = self.credits.strings.update(cx, |words, cx| {
            Artwork::square(SIDE, theme).load(
                "lacked-album-cover",
                source,
                BridgePictureTurn::Visible,
                &self.images,
                words,
                window,
                cx,
            )
        });
        // A picture that is missing names itself.
        let cover = match page.cover_url {
            Some(_) => {
                let words = self.credits.strings.read(cx);
                let name = text!(words, Localizable, "Cover").into_owned();
                labelled_image("lacked-album-cover-name", name.into(), cover, cx)
            }
            None => cover,
        };
        let links = page.catalogs.iter().map(|record| {
            let name = SharedString::from(bridge_catalog_name(record.catalog));
            let open = self.parts.open_web_page.clone();
            let url = record.url.clone();
            GpuiSiteLink {
                mark: SiteMarkKind::from(record.catalog),
                id: ElementId::from((ElementId::from("lacked-album-catalog"), name.clone())),
                name,
                open: Rc::new(move |window, cx| open(url.clone(), window, cx)),
            }
        });
        let discogs_page = match &page.content {
            BridgeLackedAlbumContent::Kept { album } => album.discogs_page.clone(),
            BridgeLackedAlbumContent::Fetching { .. } | BridgeLackedAlbumContent::Unread { .. } => {
                None
            }
        };
        div()
            .flex_none()
            .w(SIDE)
            .flex()
            .flex_col()
            .gap(ThemeSpace::SECTION)
            .child(div().size(SIDE).child(cover))
            .child(GpuiSiteLinks(links.collect()).element(theme))
            .children(discogs_page.map(|page| GpuiDiscogsDataNotice {
                id: "lacked-album-discogs-data-notice".into(),
                page,
                on_stage: false,
                theme,
                open: self.parts.open_web_page.clone(),
            }))
    }

    /// The album's tracks as the album page lays its own out: a group for each disc, in two
    /// columns where it has many, on rows that nothing plays.
    fn tracks(
        &self,
        groups: &[BridgeLackedTrackGroup],
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let positions = groups.iter().flat_map(|group| &group.tracks);
        let width =
            GpuiTrackLead::widest_number(positions.map(|track| track.position.as_str()), window);
        let mut columns_groups = Vec::with_capacity(groups.len());
        for (index, group) in groups.iter().enumerate() {
            let split =
                group.second_column_start.map_or(group.tracks.len(), |start| start as usize);
            let (first, second) = group.tracks.split_at(split);
            let columns = [first, second]
                .into_iter()
                .enumerate()
                .filter(|(_, tracks)| !tracks.is_empty())
                .map(|(column, tracks)| {
                    let rows: Vec<AnyElement> = tracks
                        .iter()
                        .enumerate()
                        .map(|(row, track)| {
                            let id =
                                SharedString::from(format!("lacked-track-{index}-{column}-{row}"));
                            self.row(id, track, width, theme, window, cx)
                        })
                        .collect();
                    // A screen reader reads each column from its first track to its last
                    // before the next one.
                    div()
                        .id(SharedString::from(format!("lacked-track-column-{index}-{column}")))
                        .role(Role::List)
                        .w_full()
                        .flex()
                        .flex_col()
                        .children(rows)
                        .into_any_element()
                })
                .collect();
            let heading = group
                .heading
                .as_ref()
                .map(|heading| SharedString::from(heading.text(self.credits.strings.read(cx))));
            columns_groups.push(TrackColumnsGroup { heading, columns, total: None });
        }
        GpuiTrackColumns { groups: columns_groups }.element(theme, cx)
    }

    fn row(
        &self,
        id: SharedString,
        track: &BridgeLackedTrack,
        width: Pixels,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let height = if track.artist_line.is_some() { ROW_HEIGHT_WITH_ARTISTS } else { ROW_HEIGHT };
        let row = self.credits.strings.update(cx, |words, cx| {
            GpuiTrackRow {
                id: ElementId::Name(id),
                lead: TrackRowLead::Number { text: track.position.clone().into(), width },
                title: track.title.clone().into(),
                subtitle: track.artist_line.as_ref().map(|line| line.text(words).into()),
                duration: track
                    .duration
                    .map(|duration| words.desktop_duration(duration))
                    .unwrap_or_default()
                    .into(),
                save: None,
                place: TrackRowPlace::Album,
                current: None,
                hover: false,
                flash: None,
                picked: false,
                rating: BridgeTrackRating::Hidden,
                one_control: false,
            }
            .element(
                theme,
                words,
                // The album page's row draws no cover and names no person.
                |_, _, _, _| div().into_any_element(),
                |_, _, _| div().into_any_element(),
                window,
                cx,
            )
        });
        div().h(height).child(row).into_any_element()
    }

    /// The album's credits and works, as Details draws a release's.
    fn sections(
        &self,
        album: &BridgeKeptLackedAlbum,
        theme: GpuiTheme,
        picture: &mut DrawPicture,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let credits = GpuiDetailsCredits {
            sections: &album.sections,
            open_link: self.credits.open_link.clone(),
            open_work: self.credits.open_work.clone(),
            theme,
        };
        // The credits' rows take the window while they are worded, so they borrow the
        // strings rather than read them from it.
        self.credits.strings.update(cx, |words, cx| credits.sections(picture, words, window, cx))
    }
}

/// What the page says of why it has no tracks or credits of the album.
fn unread_line(failure: BridgeLackedFailure, catalog: &str, words: &Strings) -> String {
    match failure {
        BridgeLackedFailure::Unreachable => text!(
            words,
            Person,
            "bae cannot reach %@, so there are no tracks or credits yet.",
            catalog
        )
        .into_owned(),
        BridgeLackedFailure::NeedsKey => BridgeErrorCategory::DiscogsKeyMissing.text(words),
        BridgeLackedFailure::KeyRefused => {
            text!(words, Person, "Discogs refused the API key. Change it in import settings.")
                .into_owned()
        }
        BridgeLackedFailure::NoRecord => text!(
            words,
            Person,
            "%@ has no record of this album, so there are no tracks or credits.",
            catalog
        )
        .into_owned(),
        BridgeLackedFailure::Unreadable => text!(
            words,
            Person,
            "bae could not read this album from %@, so there are no tracks or credits.",
            catalog
        )
        .into_owned(),
    }
}

/// The kept release's artists, else the line the lists print.
fn artists(page: &BridgeLackedAlbum) -> BridgeCreditLine {
    match &page.content {
        BridgeLackedAlbumContent::Kept { album } => album.artist_line.clone(),
        BridgeLackedAlbumContent::Fetching { credit }
        | BridgeLackedAlbumContent::Unread { credit, .. } => BridgeCreditLine {
            names: credit
                .iter()
                .map(|name| BridgeCreditedName { name: name.clone(), join: None, link: None })
                .collect(),
        },
    }
}

impl<R, I> Render for GpuiLackedAlbum<R, I>
where
    R: AlbumDetailsReads + 'static,
    I: ImageCore,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.credits.theme.read(cx).theme();
        let content = match (&self.page, &self.error) {
            (Some(page), _) => {
                let page = page.clone();
                let content = self.content(&page, window, cx);
                // The scroll's own handler moves the offset in this same event, so the page
                // reads it after.
                let wheel = cx.listener(|_, _: &ScrollEvent, window, cx| {
                    cx.defer_in(window, |page, _, cx| page.scrolled(cx));
                });
                let scroll = div()
                    .id("lacked-album-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .on_scroll(wheel)
                    .child(content);
                Some(scroll.into_any_element())
            }
            (None, Some(error)) => {
                let causes = NoticeDetails::alert(
                    self.credits.stack.downgrade(),
                    self.credits.strings.clone(),
                    self.details_focus.clone(),
                    error,
                );
                let notice = read_failure("lacked-album-failure", error, causes);
                Some(notice.element(theme, self.credits.strings.read(cx), cx).into_any_element())
            }
            (None, None) => None,
        };
        // The page's words are in the primary text color wherever a part sets none.
        div()
            .size_full()
            .flex()
            .flex_col()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .children(content)
    }
}
