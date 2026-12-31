//! The rows of a person's page and of the whole list of one of its sections.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{LocalizedFailure, StatusTone, Title},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    BridgeCoverImageSource, BridgeListedAlbum, BridgeListedWork, BridgeListsNotice,
    BridgePersonMember, BridgePersonSectionKind, BridgePersonSource, BridgePictureTurn,
    BridgeWorkPage,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    shot_elements::{shown_text, unspoken},
    GpuiNotice, NoticeAction, NoticeCentered, NoticeDetails, NoticeHeading, NoticeLook, NoticeRow,
    VisiblePositions,
};
use bae_gpui_components::{
    Artwork, ArtworkMask, GpuiDiscogsDataNotice, GpuiNote, PROGRESS_RING_SIDE,
};
use bae_gpui_library_kit::{
    LibraryRowAction, LibraryRowFace, LibraryRowPicture, LibraryRowPlace, LibraryRowShown,
};
use gpui::{
    div, px, AnyElement, App, Context, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, Role, SharedString, StatefulInteractiveElement, StyleRefinement, Styled,
    Window,
};

use super::{GpuiPersonPage, SIDEBAR};
use crate::{
    cut_text::GpuiCutText, page_parts::row_press, person_section_list::SectionContent,
    AlbumTileFace, GpuiArtistAlbumGrid, GpuiArtistAlbumTile, GpuiLibraryPage, GpuiListHeading,
    ListHeadingSeeAll, PersonPageCore,
};

/// The side of the header's round picture.
const PICTURE: Pixels = px(120.);
/// The widest the bio's lines grow.
const BIO_WIDTH: Pixels = px(620.);
/// The lines of a bio that shows cut.
const BIO_LINES: usize = 4;

/// One item of the page's list.
#[derive(Clone, PartialEq)]
pub(crate) enum Row {
    Head,
    /// The end of the header: the bio and Discogs' data notice.
    HeadEnd,
    /// What the page says above its sections where the lists of what the catalogs list for
    /// the person are not saved whole.
    ListsNotice(ListsLine),
    /// The section's title and person over its whole list.
    Title(BridgePersonSectionKind),
    Heading(BridgePersonSectionKind),
    /// The section's first read failed.
    Failure(BridgePersonSectionKind),
    /// A row of tiles of an album section, or the person or work at `index` of another.
    Item {
        kind: BridgePersonSectionKind,
        index: usize,
    },
    /// What is under a section's rows: Discogs' data notice, where Discogs named a membership
    /// or a lacked album that the view shows, and on the preview the space before the next
    /// section.
    SectionEnd(BridgePersonSectionKind),
}

/// Which line the page shows above its sections. It leaves out the share that the line's ring
/// fills with, which the ring follows itself, so the line's row stays the same as the share
/// moves and the list keeps its place.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum ListsLine {
    Fetching,
    Unreachable,
    NoRecord,
}

impl From<BridgeListsNotice> for ListsLine {
    fn from(notice: BridgeListsNotice) -> Self {
        match notice {
            BridgeListsNotice::Fetching { .. } => Self::Fetching,
            BridgeListsNotice::Unreachable => Self::Unreachable,
            BridgeListsNotice::NoRecord => Self::NoRecord,
        }
    }
}

/// What the page says above its sections where the lists of what the catalogs list for the
/// person are not saved whole, so that it does not pass for the page of a person whose albums
/// the library holds whole.
fn notice_words(notice: ListsLine, strings: &Strings) -> SharedString {
    let words = match notice {
        ListsLine::Fetching => {
            text!(strings, Person, "Fetching more albums and works…")
        }
        ListsLine::Unreachable => text!(
            strings,
            Person,
            "bae cannot reach MusicBrainz or Discogs, so these lists may be missing albums and works."
        ),
        ListsLine::NoRecord => text!(
            strings,
            Person,
            "bae has no MusicBrainz or Discogs record of this person, so this page lists your library only."
        ),
    };
    words.into_owned().into()
}

/// The height of a heading in the list and held at the top of the card.
pub(crate) fn heading_height() -> Pixels {
    let line = GpuiThemeTextStyle::HEADING.line_height.expect("the heading has a line height");
    ThemeSpace::INLINE + line + ThemeSpace::GROUP
}

fn lists_tiles(kind: &BridgePersonSectionKind) -> bool {
    matches!(kind, BridgePersonSectionKind::Albums | BridgePersonSectionKind::Role { .. })
}

/// What tells a section's elements from another's: two roles may have the same heading.
fn element_key(kind: &BridgePersonSectionKind) -> String {
    format!("{kind:?}")
}

/// What a press of an album's tile opens: the album in the library, or the page of one the
/// library lacks.
enum TileOpens {
    Album(String),
    Lacked(String),
}

impl<S: PersonPageCore, H: ImageCore> GpuiPersonPage<S, H> {
    /// The rows the preview shows: the header with its end and each section's first rows.
    pub(crate) fn preview_rows(&self, cx: &Context<Self>) -> Vec<Row> {
        let reader = self.shown.reader.read(cx);
        let mut rows = vec![Row::Head];
        if self.has_head_end(cx) {
            rows.push(Row::HeadEnd);
        }
        let notice = reader.listing().and_then(|listing| listing.notice);
        rows.extend(notice.map(|notice| Row::ListsNotice(notice.into())));
        let Some(columns) = self.columns else { return rows };
        let Some(sections) = reader.sections() else { return rows };
        let grid = GpuiArtistAlbumGrid::with_columns(columns.preview);
        for section in sections {
            let kind = &section.kind;
            rows.push(Row::Heading(kind.clone()));
            if self.section_error(kind, cx).is_some() {
                rows.push(Row::Failure(kind.clone()));
            } else {
                // A section with no rows left keeps its heading until the sections answer.
                let shown = self.positions_laid_out(section, cx);
                let count = if lists_tiles(kind) { grid.rows(shown) } else { shown };
                rows.extend((0..count).map(|index| Row::Item { kind: kind.clone(), index }));
            }
            rows.push(Row::SectionEnd(kind.clone()));
        }
        rows
    }

    /// How many positions a row of the section `kind` has in the list that shows.
    pub(crate) fn positions_per_row(&self, kind: &BridgePersonSectionKind) -> usize {
        if !lists_tiles(kind) {
            return 1;
        }
        let columns = self.columns.expect("a section's rows are built once the card has columns");
        if self.shown.see_all.is_some() {
            columns.full
        } else {
            columns.preview
        }
    }

    /// The rows of the whole list of the open section.
    pub(crate) fn see_all_rows(&self, cx: &Context<Self>) -> Vec<Row> {
        let see_all = self.shown.see_all.as_ref().expect("See all is open");
        let kind = &see_all.kind;
        let mut rows = vec![Row::Title(kind.clone())];
        if self.section_error(kind, cx).is_some() {
            rows.push(Row::Failure(kind.clone()));
        } else if let Some(columns) = self.columns {
            let index = self.list_index(kind).expect("See all has its list");
            let positions = self.shown.lists[index].1.stack_position_count(cx);
            let count = if lists_tiles(kind) {
                GpuiArtistAlbumGrid::with_columns(columns.full).rows(positions)
            } else {
                positions
            };
            rows.extend((0..count).map(|index| Row::Item { kind: kind.clone(), index }));
            rows.push(Row::SectionEnd(kind.clone()));
        }
        rows
    }

    /// Whether the header ends with the bio or with Discogs' data notice.
    fn has_head_end(&self, cx: &Context<Self>) -> bool {
        let text = self.shown.reader.read(cx).shown_text();
        text.is_some_and(|text| text.bio.is_some() || text.discogs_page.is_some())
    }

    /// The row at `index` of the list that shows.
    pub(crate) fn row(
        &mut self,
        index: usize,
        reporters: &Rc<Vec<(BridgePersonSectionKind, VisiblePositions)>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.services.pictures.theme().read(cx).theme();
        let see_all = self.shown.see_all.as_ref();
        let rows = self.shown.shown_rows().rows();
        let row = rows[index].clone();
        let last = index + 1 == rows.len();
        let direction = TextDirection::translated(self.services.pictures.strings().read(cx));
        // The preview's rows keep the sidebar's room; the whole list takes it.
        let trailing = match see_all {
            Some(_) => GpuiLibraryPage::INSET,
            None => GpuiLibraryPage::INSET + SIDEBAR + ThemeSpace::PAGE,
        };
        let frame = direction.pad(div().w_full(), GpuiLibraryPage::INSET, trailing);
        let frame = if index == 0 { frame.pt(GpuiLibraryPage::INSET) } else { frame };
        let frame = if last { frame.pb(GpuiLibraryPage::INSET) } else { frame };
        let content = match row {
            Row::Head => {
                let below =
                    if self.has_head_end(cx) { ThemeSpace::EDGE } else { ThemeSpace::SECTION };
                div().pb(below).child(self.head(theme, window, cx)).into_any_element()
            }
            Row::HeadEnd => self.head_end(theme, cx),
            Row::ListsNotice(notice) => self.lists_notice(notice, theme, cx),
            Row::Title(kind) => self.title(&kind, theme, cx),
            Row::Heading(kind) => div()
                .pb(ThemeSpace::GROUP)
                .child(self.heading(&kind, "heading", theme, cx))
                .into_any_element(),
            Row::Failure(kind) => self.failure(&kind, window, cx),
            Row::Item { kind, index } => {
                let reporter = reporters.iter().find(|(other, _)| *other == kind);
                self.item(&kind, index, reporter.map(|(_, reporter)| reporter), window, cx)
            }
            Row::SectionEnd(kind) => self.section_end(&kind, theme, cx),
        };
        frame.child(content).into_any_element()
    }

    /// The heading held at the top of a card `width` wide, over a surface `height` tall that
    /// covers the rows that scroll under it. While the list still draws the heading's own row
    /// (`row_drawn`), a screen reader hears the words from that row.
    pub(crate) fn held_heading(
        &self,
        kind: &BridgePersonSectionKind,
        row_drawn: bool,
        height: Pixels,
        width: Pixels,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.services.pictures.theme().read(cx).theme();
        let direction = TextDirection::translated(self.services.pictures.strings().read(cx));
        let main = width - GpuiLibraryPage::INSET * 2. - SIDEBAR - ThemeSpace::PAGE;
        let heading = self.heading(kind, "held-heading", theme, cx);
        let heading = if row_drawn { unspoken(heading) } else { heading };
        // The card clips its content with square corners, so the surface rounds the card's
        // corner that it covers. GPUI limits a corner's radius to half its quad's shorter side:
        // the paint is at least two radii tall, and the surface clips it to `height`.
        let paint = div()
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(height.max(ThemeRadius::PANEL * 2.))
            .bg(theme.surfaces().surface);
        let paint = match direction {
            TextDirection::LeftToRight => paint.rounded_tl(ThemeRadius::PANEL),
            TextDirection::RightToLeft => paint.rounded_tr(ThemeRadius::PANEL),
        };
        let surface = div()
            .id("person-held-heading")
            .debug_selector(|| "person-held-heading".into())
            .relative()
            .w(main + GpuiLibraryPage::INSET)
            .h(height)
            .flex()
            .flex_col()
            .justify_end()
            .overflow_hidden()
            .occlude()
            .child(paint)
            .child(
                direction
                    .pad(div().pb(ThemeSpace::GROUP), GpuiLibraryPage::INSET, px(0.))
                    .child(heading),
            );
        div().flex().w(width).tab_group().tab_index(1).child(surface).into_any_element()
    }

    fn heading(
        &self,
        kind: &BridgePersonSectionKind,
        place: &'static str,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let strings = self.services.pictures.strings().read(cx);
        let section =
            self.preview_section(kind, cx).expect("a heading's row is built from the sections");
        let title = kind.title(strings).into_owned();
        let key = element_key(kind);
        let count = if section.held < section.count {
            let (count, held) = (section.count as i64, section.held as i64);
            text!(strings, Person, "%lld, %lld in your library", count, held).into_owned()
        } else {
            strings.integer(i128::from(section.count))
        };
        let see_all = section.shows_see_all.then(|| {
            let page = cx.weak_entity();
            let kind = kind.clone();
            let id: ElementId = ElementId::Name(format!("{place}-see-all:{key}").into());
            ListHeadingSeeAll {
                id,
                label: text!(strings, Localizable, "See all").into_owned().into(),
                open: Rc::new(move |_, cx| {
                    // A released page has no section to open.
                    page.update_unless_released(cx, |page, cx| page.open_see_all(kind.clone(), cx));
                }),
            }
        });
        let direction = TextDirection::translated(strings);
        let count = Some(count.into());
        let heading = GpuiListHeading { title: title.into(), count, see_all, direction };
        heading.element(theme, cx).into_any_element()
    }

    /// The section's title and the person's name over the whole list.
    fn title(
        &self,
        kind: &BridgePersonSectionKind,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let strings = self.services.pictures.strings().read(cx);
        let title: SharedString = kind.title(strings).into_owned().into();
        let head = self.shown.head.read(cx).value();
        let name = head.map(|head| SharedString::from(head.name.clone()));
        div()
            .pb(ThemeSpace::SECTION)
            .flex()
            .flex_col()
            .gap(ThemeSpace::INLINE)
            .child(
                GpuiThemeTextStyle::TITLE
                    .styled_div(true)
                    .id("person-see-all-title")
                    .role(Role::Heading)
                    .aria_label(title.clone())
                    .child(shown_text(title, cx)),
            )
            .children(name.map(|name| {
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(name, cx))
            }))
            .into_any_element()
    }

    /// The round picture, the name and the other names.
    fn head(&self, theme: GpuiTheme, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let head = self.shown.head.read(cx).value();
        let head = head.expect("the page shows its rows once the head arrived");
        let opens_pictures = head.opens_pictures();
        let person_id = head.person_id.clone();
        let (name, picture) = (SharedString::from(head.name.clone()), head.picture.clone());
        let other_names: Option<Vec<String>> = head
            .also_known_as
            .as_ref()
            .map(|names| names.iter().map(|other| other.name.clone()).collect());
        let strings = self.services.pictures.strings().read(cx);
        let other_names = other_names.map(|names| {
            let names = strings.names_together(&names);
            SharedString::from(text!(strings, Localizable, "Also known as %@", names).into_owned())
        });
        let source: Option<ImageContent> =
            picture.map(|image| BridgeCoverImageSource::Library { image }.into());
        let artwork = Artwork { mask: ArtworkMask::Round, ..Artwork::square(PICTURE, theme) };
        let images = self.services.pictures.images().clone();
        let picture = match source {
            // A person has no cover to miss, and the name beside the circle says who it is for.
            None => artwork.face(None, None, cx),
            Some(source) => self.services.pictures.strings().update(cx, |strings, cx| {
                let (source, turn) = (Some(source), BridgePictureTurn::Visible);
                artwork.load("person-picture", source, turn, &images, strings, window, cx)
            }),
        };
        let picture = if opens_pictures {
            let control = Control::new("person-pictures", name.clone(), &self.picture_focus);
            let face = div().flex_none().size(PICTURE).rounded_full().child(picture);
            let (page, person) = (cx.weak_entity(), name.to_string());
            let open = move |window: &mut Window, cx: &mut App| {
                let (id, name) = (person_id.clone(), person.clone());
                // A released page shows no picture to press.
                page.update_unless_released(cx, |page, cx| {
                    page.open_pictures(id, name, window, cx)
                });
            };
            let view = control.element(face, Role::Button, theme);
            control.pressed_button(view, OnReturn::PassOn, open, cx)
        } else {
            div().flex_none().child(picture).into_any_element()
        };
        div()
            .flex()
            .items_center()
            .gap(ThemeSpace::SECTION)
            .child(picture)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::LINE)
                    .child(
                        GpuiThemeTextStyle::TITLE
                            .styled_div(true)
                            .id("person-name")
                            .role(Role::Heading)
                            .aria_label(name.clone())
                            .pb(ThemeSpace::INLINE)
                            .line_clamp(2)
                            .child(shown_text(name, cx)),
                    )
                    .children(other_names.map(|names| {
                        GpuiThemeTextStyle::DETAIL
                            .styled_div(true)
                            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                            .child(shown_text(names, cx))
                    })),
            )
            .into_any_element()
    }

    /// The bio cut at four lines with where it came from, and Discogs' data notice while the
    /// bio or the main picture is Discogs'.
    fn head_end(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> AnyElement {
        let text = self.shown.reader.read(cx).shown_text();
        let text = text.expect("the header's end is built from the shown text");
        let (bio, page) = (text.bio.clone(), text.discogs_page.clone());
        let bio = bio.map(|bio| {
            let strings = self.services.pictures.strings().read(cx);
            (SharedString::from(bio.text), credit(bio.source, strings))
        });
        let bio = bio.map(|(text, credit)| {
            let strings = self.services.pictures.strings().read(cx);
            let more_label = text!(strings, Localizable, "More").into_owned().into();
            let page = cx.weak_entity();
            let cut = GpuiCutText {
                text,
                lines: BIO_LINES,
                expanded: self.shown.bio_expanded,
                more: "person-bio-more".into(),
                more_label,
                expand: Rc::new(move |_, cx| {
                    // A released page has no bio to show whole.
                    page.update_unless_released(cx, |page, cx| {
                        page.shown.bio_expanded = true;
                        cx.notify();
                    });
                }),
                theme,
            };
            (cut, credit)
        });
        let (cut, credit) = bio.map_or((None, None), |(cut, credit)| (Some(cut), credit));
        let notice = page.map(|page| GpuiDiscogsDataNotice {
            id: "person-head-discogs-data-notice".into(),
            page,
            on_stage: false,
            theme,
            open: self.services.web_page_opener(),
        });
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .max_w(BIO_WIDTH)
            .pb(ThemeSpace::SECTION)
            .flex()
            .flex_col()
            .gap(ThemeSpace::INLINE)
            .children(cut)
            .children(credit.map(|credit| {
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
                    .child(shown_text(credit, cx))
            }))
            .children(notice)
            .into_any_element()
    }

    fn lists_notice(
        &self,
        notice: ListsLine,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let words = notice_words(notice, self.services.pictures.strings().read(cx));
        let content = match notice {
            ListsLine::Fetching => {
                let ring = StyleRefinement::default().size(PROGRESS_RING_SIDE);
                let words = GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .min_w_0()
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(words, cx));
                div()
                    .flex()
                    .items_center()
                    .gap(ThemeSpace::RELATED)
                    .child(self.lists_ring.clone().cached(ring))
                    .child(words)
                    .into_any_element()
            }
            ListsLine::Unreachable | ListsLine::NoRecord => {
                GpuiNote(words).element(theme, cx).into_any_element()
            }
        };
        div().pb(ThemeSpace::SECTION).child(content).into_any_element()
    }

    /// Discogs' data notice under the rows of a section, when Discogs named a membership, or an
    /// album the library lacks, that the view shows, and on the preview the space before the
    /// next section.
    fn section_end(
        &self,
        kind: &BridgePersonSectionKind,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let on_person_page = self.shown.see_all.is_none();
        let section = self.shown.reader.read(cx).sections();
        let section = section.and_then(|all| all.iter().find(|section| section.kind == *kind));
        let page = self.list_index(kind).and_then(|index| {
            self.shown.lists[index].1.discogs_notice_page(section, on_person_page, cx)
        });
        let notice = page.map(|page| {
            let notice = GpuiDiscogsDataNotice {
                id: ElementId::Name(
                    format!("person-{}-discogs-data-notice", element_key(kind)).into(),
                ),
                page,
                on_stage: false,
                theme,
                open: self.services.web_page_opener(),
            };
            // A membership's notice reads as a line of its rows; a grid of tiles stands apart
            // from its notice, further on the whole list.
            let above = match (lists_tiles(kind), on_person_page) {
                (false, _) => ThemeSpace::INLINE,
                (true, true) => ThemeSpace::GROUP,
                (true, false) => ThemeSpace::SECTION,
            };
            div().pt(above).child(notice)
        });
        let below = if on_person_page { ThemeSpace::SECTION } else { px(0.) };
        div().children(notice).child(div().h(below)).into_any_element()
    }

    /// The notice of a section whose first read failed: boxed in the preview, centered where
    /// the list is the whole view.
    fn failure(
        &self,
        kind: &BridgePersonSectionKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.services.pictures.theme().read(cx).theme();
        let strings = self.services.pictures.strings().read(cx);
        let whole = self.shown.see_all.is_some();
        let error = self
            .section_error(kind, cx)
            .expect("a failure's row is built from the failure")
            .display_error(strings);
        // A cancelled read says nothing.
        let Some(error) = error else { return div().into_any_element() };
        let key = element_key(kind);
        let focus = |name: &str, window: &mut Window, cx: &mut Context<Self>| -> FocusHandle {
            let id = ElementId::Name(format!("{name}:{key}").into());
            window.use_keyed_state(id, cx, |_, cx| cx.focus_handle()).read(cx).clone()
        };
        let retry_focus = focus("section-retry", window, cx);
        let details_focus = focus("section-details", window, cx);
        let look = if whole {
            NoticeLook::Centered(NoticeCentered::default())
        } else {
            NoticeLook::Filled(NoticeRow::default())
        };
        let mut notice = GpuiNotice::new(
            ElementId::Name(format!("section-failure:{key}").into()),
            NoticeHeading::Line(error.line.clone().into()),
            StatusTone::Danger,
            look,
        );
        let page = cx.weak_entity();
        let retried = kind.clone();
        let strings = self.services.pictures.strings().read(cx);
        notice.action = NoticeAction::retry(
            &error,
            ElementId::Name(format!("section-retry:{key}").into()),
            &retry_focus,
            strings,
            move |_, cx| {
                // A released page has no list to read again.
                page.update_unless_released(cx, |page, cx| page.retry_section(&retried, cx));
            },
        );
        notice.details = NoticeDetails::alert(
            self.services.stack.downgrade(),
            self.services.pictures.strings().clone(),
            details_focus,
            &error,
        );
        notice.element(theme, strings, cx)
    }

    fn retry_section(&mut self, kind: &BridgePersonSectionKind, cx: &mut Context<Self>) {
        if let Some(index) = self.list_index(kind) {
            self.shown.lists[index].1.retry(cx);
        }
    }

    /// The row of tiles, or the person or work, at `index` of a section.
    fn item(
        &mut self,
        kind: &BridgePersonSectionKind,
        index: usize,
        reporter: Option<&VisiblePositions>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let whole = self.shown.see_all.is_some();
        let per_row = self.positions_per_row(kind);
        let shown = (!whole).then(|| {
            let section = self.preview_section(kind, cx);
            self.positions_laid_out(section.expect("a row is built from the sections"), cx)
        });
        let grid = GpuiArtistAlbumGrid::with_columns(per_row);
        let list = self.list_index(kind).map(|index| &self.shown.lists[index].1);
        let shown = shown.unwrap_or_else(|| {
            list.expect("the whole list has its own list").stack_position_count(cx)
        });
        let positions = if lists_tiles(kind) {
            grid.positions(index..index + 1, shown)
        } else {
            index..index + 1
        };
        let marker = reporter.map(|reporter| reporter.marker(positions.clone()));
        let content = match list.map(|list| list.content(positions.clone(), cx)) {
            Some(SectionContent::Albums(entries)) => {
                self.tiles(kind, grid, index, shown, entries, window, cx)
            }
            Some(SectionContent::Member(member)) => self.member(kind, index, member, window, cx),
            Some(SectionContent::Work(work)) => self.work(kind, index, work, window, cx),
            None if lists_tiles(kind) => {
                let entries = positions.map(|position| (position, None)).collect();
                self.tiles(kind, grid, index, shown, entries, window, cx)
            }
            None => self.loading_row(kind, index, window, cx),
        };
        // The space between two rows is under the upper one, so a row's item starts where the
        // row does, and keeping a row's offset keeps the row in place whatever its index.
        let gap = match (index + 1 < grid.rows(shown), lists_tiles(kind)) {
            (false, _) => px(0.),
            (true, true) => ThemeSpace::GROUP,
            (true, false) => ThemeSpace::HAIRLINE,
        };
        div().relative().pb(gap).child(content).children(marker).into_any_element()
    }

    fn tiles(
        &self,
        kind: &BridgePersonSectionKind,
        grid: GpuiArtistAlbumGrid,
        index: usize,
        shown: usize,
        entries: Vec<(usize, Option<BridgeListedAlbum>)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.services.pictures.theme().read(cx).theme();
        let strings = self.services.pictures.strings().clone();
        let key = element_key(kind);
        grid.row(index, shown, |position| {
            let item = entries.iter().find(|(other, _)| *other == position)?.1.as_ref()?;
            let words = strings.read(cx);
            let (id, face, opens) = match item {
                BridgeListedAlbum::Held { album: entry } => (
                    format!("{key}:{}", entry.album.id),
                    AlbumTileFace::held(entry, words),
                    TileOpens::Album(entry.album.id.clone()),
                ),
                BridgeListedAlbum::Lacked { item } => (
                    format!("{key}:lacked:{}", item.id),
                    AlbumTileFace::lacked(item, words),
                    TileOpens::Lacked(item.id.clone()),
                ),
            };
            let id = ElementId::Name(id.into());
            let focus = window.use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle());
            let name = face.name(strings.read(cx));
            let tile = GpuiArtistAlbumTile {
                control: Control::new(id, name, focus.read(cx)),
                face,
                theme,
            };
            let ui = self.services.pictures.ui().clone();
            let open = move |_: &mut Window, cx: &mut gpui::App| {
                ui.update(cx, |ui, cx| match &opens {
                    TileOpens::Album(id) => ui.navigate_to_album(id.clone(), None, None, cx),
                    TileOpens::Lacked(id) => ui.open_lacked_album(id.clone(), cx),
                });
            };
            let images = self.services.pictures.images().clone();
            Some(strings.update(cx, |strings, cx| {
                let turn = BridgePictureTurn::Visible;
                tile.load(grid.widest_tile(), turn, &images, strings, open, window, cx)
            }))
        })
    }

    fn member(
        &self,
        kind: &BridgePersonSectionKind,
        index: usize,
        member: Option<BridgePersonMember>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(member) = member else { return self.loading_row(kind, index, window, cx) };
        let id = ElementId::Name(format!("member:{}", member.person_id).into());
        let ui = self.services.pictures.ui().clone();
        let person = member.person_id.clone();
        let strings = self.services.pictures.strings().read(cx);
        let instruments =
            (!member.instruments.is_empty()).then(|| strings.names_together(&member.instruments));
        let shown = LibraryRowShown {
            picture: LibraryRowPicture::Cover(member.picture),
            title: member.name.into(),
            subtitle: instruments.map(Into::into),
            chip: None,
            action: LibraryRowAction::Opens(row_press(&id, window, cx, move |_, cx| {
                ui.update(cx, |ui, cx| ui.open_person(person.clone(), cx));
            })),
            selected: false,
            dropping: false,
            not_in_library: false,
        };
        self.services.library_row(
            id,
            LibraryRowFace::Shown(shown),
            LibraryRowPlace::Page,
            window,
            cx,
        )
    }

    /// A row of the *Works* section: a work the library's credits list, one the library holds
    /// that a catalog lists for the person, or one the library lacks, dimmed.
    fn work(
        &self,
        kind: &BridgePersonSectionKind,
        index: usize,
        item: Option<BridgeListedWork>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(item) = item else { return self.loading_row(kind, index, window, cx) };
        let (id, place, picture, title, subtitle, opens) = match item {
            BridgeListedWork::Credited { work } => (
                format!("work:{}", work.id),
                if work.part { LibraryRowPlace::PagePart } else { LibraryRowPlace::Page },
                work.work.representative_cover,
                work.work.title,
                work.work.composer_names,
                BridgeWorkPage::Held { work_id: work.page_work_id },
            ),
            BridgeListedWork::Catalogued { work } => (
                format!("catalogued:{}", work.work_id),
                LibraryRowPlace::Page,
                work.representative_cover,
                work.title,
                work.composer_names,
                BridgeWorkPage::Held { work_id: work.work_id },
            ),
            BridgeListedWork::Lacked { item } => (
                format!("lacked:{}", item.id),
                LibraryRowPlace::Page,
                None,
                item.title,
                item.credit,
                BridgeWorkPage::Lacked { work_key: item.id },
            ),
        };
        let id = ElementId::Name(id.into());
        let ui = self.services.pictures.ui().clone();
        let not_in_library = matches!(opens, BridgeWorkPage::Lacked { .. });
        let shown = LibraryRowShown {
            picture: LibraryRowPicture::Cover(picture),
            title: title.into(),
            subtitle: subtitle.map(Into::into),
            chip: None,
            action: LibraryRowAction::Opens(row_press(&id, window, cx, move |_, cx| {
                ui.update(cx, |ui, cx| ui.open_work_page(opens.clone(), cx));
            })),
            selected: false,
            dropping: false,
            not_in_library,
        };
        self.services.library_row(id, LibraryRowFace::Shown(shown), place, window, cx)
    }

    fn loading_row(
        &self,
        kind: &BridgePersonSectionKind,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = element_key(kind);
        let id = ElementId::Name(format!("loading:{key}:{index}").into());
        self.services.library_row(id, LibraryRowFace::Loading, LibraryRowPlace::Page, window, cx)
    }
}

/// The line under a bio that says where it came from; none for Discogs, whose data notice says
/// so.
fn credit(source: BridgePersonSource, strings: &Strings) -> Option<SharedString> {
    let words = match source {
        BridgePersonSource::Wikipedia => text!(strings, Localizable, "From Wikipedia"),
        BridgePersonSource::Discogs => return None,
        BridgePersonSource::MusicBrainz => text!(strings, Localizable, "From MusicBrainz"),
    };
    Some(words.into_owned().into())
}
