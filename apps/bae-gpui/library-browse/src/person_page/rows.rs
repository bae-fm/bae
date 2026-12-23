//! The rows of a person's page and of the whole list of one of its sections.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure, SourceNamed, StatusTone, Title},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeAlbumAppearance, BridgeCoverImageSource, BridgePersonMember, BridgePersonSectionKind,
    BridgePersonSource, BridgePersonWork, BridgeWebLink, ImageTurn, SiteMarkKind,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, PersonReads};
use bae_gpui_bae_kit_views::{
    control::Control, error_details_alert, shot_elements::shot_text, GpuiMenuItem, GpuiNotice,
    MenuEntry, NoticeAction, NoticeCentered, NoticeDetails, NoticeHeading, NoticeLook,
    NoticeOpening, NoticeRow, VisiblePositions,
};
use bae_gpui_components::{
    Artwork, ArtworkMask, GpuiMoreMenu, GpuiSiteLink, GpuiSiteLinks, MoreMenuLook,
};
use bae_gpui_library_kit::{
    GpuiLibraryRow, LibraryRowAction, LibraryRowFace, LibraryRowPicture, LibraryRowPlace,
    LibraryRowPress, LibraryRowShown,
};
use gpui::{
    div, px, AnyElement, Context, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

use super::{GpuiPersonPage, SIDEBAR};
use crate::{
    cut_text::GpuiCutText, person_section_list::SectionContent, GpuiArtistAlbumGrid,
    GpuiArtistAlbumTile, GpuiLibraryPage, GpuiListHeading, ListHeadingSeeAll,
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
    Bio,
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
    /// The space under a section's rows.
    SectionEnd(BridgePersonSectionKind),
}

/// The height of a heading in the list and held at the top of the card.
pub(crate) fn heading_height() -> Pixels {
    let line = GpuiThemeTextStyle::HEADING.line_height.expect("the heading has a line height");
    ThemeSpace::INLINE + line + ThemeSpace::GROUP
}

fn lists_tiles(kind: &BridgePersonSectionKind) -> bool {
    matches!(kind, BridgePersonSectionKind::Albums | BridgePersonSectionKind::Role { .. })
}

fn element_key(kind: &BridgePersonSectionKind, strings: &Strings) -> String {
    format!("{}", kind.title(strings))
}

impl<S: PersonReads, H: ImageCore> GpuiPersonPage<S, H> {
    /// The rows the preview shows: the header, the bio and each section's first rows.
    pub(crate) fn preview_rows(&self, cx: &Context<Self>) -> Vec<Row> {
        let reader = self.reader.read(cx);
        let mut rows = vec![Row::Head];
        if reader.shown_text().is_some_and(|text| text.bio.is_some()) {
            rows.push(Row::Bio);
        }
        let Some(columns) = self.columns else { return rows };
        let grid = GpuiArtistAlbumGrid::with_columns(columns.preview);
        for section in reader.sections() {
            let kind = &section.kind;
            rows.push(Row::Heading(kind.clone()));
            if self.section_error(kind, cx).is_some() {
                rows.push(Row::Failure(kind.clone()));
            } else {
                let shown = section.shown as usize;
                let count = if lists_tiles(kind) { grid.rows(shown) } else { shown };
                rows.extend((0..count).map(|index| Row::Item { kind: kind.clone(), index }));
            }
            rows.push(Row::SectionEnd(kind.clone()));
        }
        rows
    }

    /// The rows of the whole list of the open section.
    pub(crate) fn see_all_rows(&self, cx: &Context<Self>) -> Vec<Row> {
        let see_all = self.see_all.as_ref().expect("See all is open");
        let kind = &see_all.kind;
        let mut rows = vec![Row::Title(kind.clone())];
        if self.section_error(kind, cx).is_some() {
            rows.push(Row::Failure(kind.clone()));
        } else if let Some(columns) = self.columns {
            let index = self.list_index(kind).expect("See all has its list");
            let positions = self.lists[index].1.position_count(cx);
            let count = if lists_tiles(kind) {
                GpuiArtistAlbumGrid::with_columns(columns.full).rows(positions)
            } else {
                positions
            };
            rows.extend((0..count).map(|index| Row::Item { kind: kind.clone(), index }));
        }
        rows
    }

    /// The row at `index` of the list that shows.
    pub(crate) fn row(
        &mut self,
        index: usize,
        reporters: &Rc<Vec<(BridgePersonSectionKind, VisiblePositions)>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.services.theme.read(cx).theme();
        let see_all = self.see_all.as_ref();
        let rows = see_all.map_or(&self.page, |see_all| &see_all.rows);
        let row = rows.rows[index].clone();
        let last = index + 1 == rows.rows.len();
        let direction = TextDirection::translated(self.services.strings.read(cx));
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
                let has_bio =
                    self.reader.read(cx).shown_text().is_some_and(|text| text.bio.is_some());
                let below = if has_bio { ThemeSpace::EDGE } else { ThemeSpace::SECTION };
                div().pb(below).child(self.head(theme, direction, window, cx)).into_any_element()
            }
            Row::Bio => self.bio(theme, cx),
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
            Row::SectionEnd(_) => div().h(ThemeSpace::SECTION).into_any_element(),
        };
        frame.child(content).into_any_element()
    }

    /// The heading held at the top of a card `width` wide, over a surface `height` tall that
    /// covers the rows that scroll under it.
    pub(crate) fn held_heading(
        &self,
        kind: &BridgePersonSectionKind,
        height: Pixels,
        width: Pixels,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.services.theme.read(cx).theme();
        let direction = TextDirection::translated(self.services.strings.read(cx));
        let main = width - GpuiLibraryPage::INSET * 2. - SIDEBAR - ThemeSpace::PAGE;
        let heading = self.heading(kind, "held-heading", theme, cx);
        let surface = div()
            .id("person-held-heading")
            .debug_selector(|| "person-held-heading".into())
            .w(main + GpuiLibraryPage::INSET)
            .h(height)
            .flex()
            .flex_col()
            .justify_end()
            .overflow_hidden()
            .occlude()
            .bg(theme.surfaces().surface)
            .child(
                direction
                    .pad(div().pb(ThemeSpace::GROUP), GpuiLibraryPage::INSET, px(0.))
                    .child(heading),
            );
        direction.row(div()).w(width).tab_group().tab_index(1).child(surface).into_any_element()
    }

    fn heading(
        &self,
        kind: &BridgePersonSectionKind,
        place: &'static str,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let strings = self.services.strings.read(cx);
        let section = self
            .reader
            .read(cx)
            .sections()
            .iter()
            .find(|section| section.kind == *kind)
            .expect("a heading's row is built from the sections");
        let title = kind.title(strings).into_owned();
        let count = strings.integer(i128::from(section.count));
        let see_all = section.shows_see_all.then(|| {
            let page = cx.weak_entity();
            let kind = kind.clone();
            let id: ElementId = ElementId::Name(format!("{place}-see-all:{title}").into());
            ListHeadingSeeAll {
                id,
                label: text!(strings, Localizable, "See all").into_owned().into(),
                open: Rc::new(move |_, cx| {
                    // A released page has no section to open.
                    drop(page.update(cx, |page, cx| page.open_see_all(kind.clone(), cx)));
                }),
            }
        });
        let heading = GpuiListHeading { title: title.into(), count: Some(count.into()), see_all };
        heading.element(theme, cx).into_any_element()
    }

    /// The section's title and the person's name over the whole list.
    fn title(
        &self,
        kind: &BridgePersonSectionKind,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let strings = self.services.strings.read(cx);
        let title: SharedString = kind.title(strings).into_owned().into();
        let head = self.head.read(cx).value();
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
                    .child(shot_text(title, cx)),
            )
            .children(name.map(|name| {
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shot_text(name, cx))
            }))
            .into_any_element()
    }

    /// The round picture, the name and the other names.
    fn head(
        &self,
        theme: GpuiTheme,
        direction: TextDirection,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let head = self.head.read(cx).value();
        let head = head.expect("the page shows its rows once the head arrived");
        let (name, picture) = (SharedString::from(head.name.clone()), head.picture.clone());
        let other_names: Option<Vec<String>> = head
            .also_known_as
            .as_ref()
            .map(|names| names.iter().map(|other| other.name.clone()).collect());
        let strings = self.services.strings.read(cx);
        let other_names = other_names.map(|names| {
            let names = strings.names_together(&names);
            SharedString::from(text!(strings, Localizable, "Also known as %@", names).into_owned())
        });
        let source: Option<ImageContent> =
            picture.map(|image| BridgeCoverImageSource::Library { image }.into());
        let artwork = Artwork { mask: ArtworkMask::Round, ..Artwork::square(PICTURE, theme) };
        let images = self.services.images.clone();
        let picture = match source {
            // A person has no cover to miss, and the name beside the circle says who it is for.
            None => artwork.face(None, None, cx),
            Some(source) => self.services.strings.update(cx, |strings, cx| {
                let (source, turn) = (Some(source), ImageTurn::Visible);
                artwork.load("person-picture", source, turn, &images, strings, window, cx)
            }),
        };
        direction
            .row(div())
            .items_center()
            .gap(ThemeSpace::SECTION)
            .child(div().flex_none().child(picture))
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
                            .child(shot_text(name, cx)),
                    )
                    .children(other_names.map(|names| {
                        GpuiThemeTextStyle::DETAIL
                            .styled_div(true)
                            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                            .child(shot_text(names, cx))
                    })),
            )
            .into_any_element()
    }

    /// The bio cut at four lines, with where it came from.
    fn bio(&self, theme: GpuiTheme, cx: &mut Context<Self>) -> AnyElement {
        let text = self.reader.read(cx).shown_text();
        let bio =
            text.and_then(|text| text.bio.as_ref()).expect("the bio's row is built from the bio");
        let strings = self.services.strings.read(cx);
        let credit = credit(bio.source, strings);
        let text = SharedString::from(bio.text.clone());
        let page = cx.weak_entity();
        let more = GpuiCutText {
            text,
            lines: BIO_LINES,
            expanded: self.bio_expanded,
            more: "person-bio-more".into(),
            more_label: text!(strings, Localizable, "More").into_owned().into(),
            expand: Rc::new(move |_, cx| {
                // A released page has no bio to show whole.
                drop(page.update(cx, |page, cx| {
                    page.bio_expanded = true;
                    cx.notify();
                }));
            }),
            theme,
        };
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .max_w(BIO_WIDTH)
            .pb(ThemeSpace::SECTION)
            .flex()
            .flex_col()
            .gap(ThemeSpace::INLINE)
            .child(more)
            .child(
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
                    .child(shot_text(credit, cx)),
            )
            .into_any_element()
    }

    /// The column beside the page's rows, `scrolled` points up: the menu over the links.
    pub(crate) fn sidebar(
        &self,
        direction: TextDirection,
        scrolled: Pixels,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.services.theme.read(cx).theme();
        let strings = self.services.strings.read(cx);
        let more = text!(strings, Localizable, "More").into_owned();
        let edit: SharedString = text!(strings, Localizable, "Edit…").into_owned().into();
        let merge: SharedString = text!(strings, Localizable, "Merge…").into_owned().into();
        let links: Vec<BridgeWebLink> = self
            .reader
            .read(cx)
            .shown_text()
            .and_then(|text| text.links.clone())
            .unwrap_or_default();
        let failed = self.link_failure.clone();
        let mut shown = Vec::new();
        // The links up to the one that did not open, with the notice under it, then the rest.
        let mut blocks = Vec::new();
        for link in links {
            let page = cx.weak_entity();
            let name = link.site.name(strings).into_owned().into();
            let mark = SiteMarkKind::from(link.site.clone());
            let id = ElementId::Name(link.url.clone().into());
            let failure = failed.as_ref().filter(|(url, _)| *url == link.url).map(|(_, f)| *f);
            let open = Rc::new(move |window: &mut Window, cx: &mut gpui::App| {
                // A released page has no link to open.
                drop(page.update(cx, |page, cx| page.request_link(link.clone(), window, cx)));
            });
            shown.push(GpuiSiteLink { mark, name, id, open });
            if let Some(failure) = failure {
                blocks.push(site_links(std::mem::take(&mut shown), theme, direction));
                let line = NoticeHeading::Line(failure.message(strings).into_owned().into());
                let look = NoticeLook::Quiet(NoticeRow::default());
                let notice = GpuiNotice::new("person-link-failure", line, StatusTone::Danger, look);
                blocks.push(notice.element(theme, strings, cx));
            }
        }
        blocks.push(site_links(shown, theme, direction));
        let page = cx.weak_entity();
        let menu = GpuiMoreMenu {
            control: Control::new("person-more", more, &self.menu_focus),
            look: MoreMenuLook::Plain,
            concealed: false,
            entries: Rc::new(move |_| {
                let (on_edit, on_merge) = (page.clone(), page.clone());
                vec![
                    MenuEntry::Item(GpuiMenuItem::new(edit.clone(), move |window, cx| {
                        // A released page has no person to edit.
                        drop(on_edit.update(cx, |page, cx| page.edit(window, cx)));
                    })),
                    MenuEntry::Item(GpuiMenuItem::new(merge.clone(), move |window, cx| {
                        // A released page has no person to merge.
                        drop(on_merge.update(cx, |page, cx| page.merge(window, cx)));
                    })),
                ]
            }),
            stack: self.services.stack.clone(),
            theme,
        };
        let links = div().flex().flex_col().gap(ThemeSpace::INLINE).children(blocks);
        let column = div()
            .absolute()
            .top(GpuiLibraryPage::INSET + scrolled)
            .w(SIDEBAR)
            .tab_group()
            .tab_index(0)
            .child(div().absolute().top(px(-6.)).right_0().child(menu))
            .child(links);
        let column = match direction {
            TextDirection::LeftToRight => column.right(GpuiLibraryPage::INSET),
            TextDirection::RightToLeft => column.left(GpuiLibraryPage::INSET),
        };
        column.into_any_element()
    }

    /// The notice of a section whose first read failed: boxed in the preview, centered where
    /// the list is the whole view.
    fn failure(
        &self,
        kind: &BridgePersonSectionKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.services.theme.read(cx).theme();
        let strings = self.services.strings.read(cx);
        let whole = self.see_all.is_some();
        let error = self
            .section_error(kind, cx)
            .expect("a failure's row is built from the failure")
            .display_error(strings);
        // A cancelled read says nothing.
        let Some(error) = error else { return div().into_any_element() };
        let key = element_key(kind, strings);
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
        let strings = self.services.strings.read(cx);
        notice.action = NoticeAction::retry(
            &error,
            ElementId::Name(format!("section-retry:{key}").into()),
            &retry_focus,
            strings,
            move |_, cx| {
                // A released page has no list to read again.
                drop(page.update(cx, |page, cx| page.retry_section(&retried, cx)));
            },
        );
        notice.details = error.detail.is_some().then(|| self.details(&error, details_focus));
        notice.element(theme, strings, cx)
    }

    fn retry_section(&mut self, kind: &BridgePersonSectionKind, cx: &mut Context<Self>) {
        if let Some(index) = self.list_index(kind) {
            self.lists[index].1.retry(cx);
        }
    }

    /// The notice's way into the causes behind a failed read.
    fn details(&self, error: &DisplayError, focus: FocusHandle) -> NoticeDetails {
        let stack = self.services.stack.clone();
        let strings = self.services.strings.clone();
        let failure = error.clone();
        NoticeDetails {
            opening: NoticeOpening::Button,
            focus,
            tab_stop: true,
            open: Rc::new(move |window, cx| {
                let title = failure.line.clone().into();
                let alert = error_details_alert(&failure, title, None, strings.read(cx))
                    .expect("a failure with a detail has causes to show");
                stack.update(cx, |stack, cx| stack.open_alert(alert, window, cx));
            }),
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
        let whole = self.see_all.is_some();
        let columns = self.columns.expect("a section's rows are built once the card has columns");
        let columns = if whole { columns.full } else { columns.preview };
        let shown = if whole {
            None
        } else {
            let sections = self.reader.read(cx).sections();
            let section = sections.iter().find(|section| section.kind == *kind);
            Some(section.expect("a row is built from the sections").shown as usize)
        };
        let grid = GpuiArtistAlbumGrid::with_columns(columns);
        let list = self.list_index(kind).map(|index| &self.lists[index].1);
        let shown = shown
            .unwrap_or_else(|| list.expect("the whole list has its own list").position_count(cx));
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
        let gap = match (index, lists_tiles(kind)) {
            (0, _) => px(0.),
            (_, true) => ThemeSpace::GROUP,
            (_, false) => ThemeSpace::HAIRLINE,
        };
        div().relative().pt(gap).child(content).children(marker).into_any_element()
    }

    fn tiles(
        &self,
        kind: &BridgePersonSectionKind,
        grid: GpuiArtistAlbumGrid,
        index: usize,
        shown: usize,
        entries: Vec<(usize, Option<BridgeAlbumAppearance>)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.services.theme.read(cx).theme();
        let strings = self.services.strings.clone();
        let key = element_key(kind, strings.read(cx));
        grid.row(index, shown, |position| {
            let entry = entries.iter().find(|(other, _)| *other == position)?.1.as_ref()?;
            let id = ElementId::Name(format!("{key}:{}", entry.album.id).into());
            let focus = window.use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle());
            let name = GpuiArtistAlbumTile::name(entry, strings.read(cx));
            let tile = GpuiArtistAlbumTile {
                control: Control::new(id, name, focus.read(cx)),
                entry,
                theme,
            };
            let ui = self.services.ui.clone();
            let album = entry.album.id.clone();
            let open = move |_: &mut Window, cx: &mut gpui::App| {
                ui.update(cx, |ui, cx| ui.navigate_to_album(album.clone(), None, None, cx));
            };
            let images = self.services.images.clone();
            Some(strings.update(cx, |strings, cx| {
                let turn = ImageTurn::Visible;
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
        let ui = self.services.ui.clone();
        let person = member.person_id.clone();
        let instruments = (!member.instruments.is_empty()).then(|| member.instruments.join(", "));
        let shown = LibraryRowShown {
            picture: LibraryRowPicture::Cover(member.picture),
            title: member.name.into(),
            subtitle: instruments.map(Into::into),
            chip: None,
            action: LibraryRowAction::Opens(self.press(&id, window, cx, move |_, cx| {
                ui.update(cx, |ui, cx| ui.open_person(person.clone(), cx));
            })),
            selected: false,
            dropping: false,
        };
        self.library_row(id, LibraryRowFace::Shown(shown), LibraryRowPlace::Page, window, cx)
    }

    fn work(
        &self,
        kind: &BridgePersonSectionKind,
        index: usize,
        work: Option<BridgePersonWork>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(work) = work else { return self.loading_row(kind, index, window, cx) };
        let id = ElementId::Name(format!("work:{}", work.id).into());
        let ui = self.services.ui.clone();
        let page_work = work.page_work_id.clone();
        let place = if work.part { LibraryRowPlace::PagePart } else { LibraryRowPlace::Page };
        let shown = LibraryRowShown {
            picture: LibraryRowPicture::Cover(work.work.representative_cover),
            title: work.work.title.into(),
            subtitle: work.work.composer_names.map(Into::into),
            chip: None,
            action: LibraryRowAction::Opens(self.press(&id, window, cx, move |_, cx| {
                ui.update(cx, |ui, cx| ui.open_work(page_work.clone(), cx));
            })),
            selected: false,
            dropping: false,
        };
        let row = self.library_row(id, LibraryRowFace::Shown(shown), place, window, cx);
        // A part stands in from the work it is part of.
        if work.part {
            div().pl(ThemeSpace::EDGE).child(row).into_any_element()
        } else {
            row
        }
    }

    fn loading_row(
        &self,
        kind: &BridgePersonSectionKind,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = element_key(kind, self.services.strings.read(cx));
        let id = ElementId::Name(format!("loading:{key}:{index}").into());
        self.library_row(id, LibraryRowFace::Loading, LibraryRowPlace::Page, window, cx)
    }

    fn press(
        &self,
        id: &ElementId,
        window: &mut Window,
        cx: &mut Context<Self>,
        perform: impl Fn(&mut Window, &mut gpui::App) + 'static,
    ) -> LibraryRowPress {
        let focus = window.use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle());
        LibraryRowPress { perform: Rc::new(perform), focus: focus.read(cx).clone() }
    }

    fn library_row(
        &self,
        id: ElementId,
        face: LibraryRowFace,
        place: LibraryRowPlace,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.services.theme.read(cx).theme();
        let strings = self.services.strings.clone();
        let images = self.services.images.clone();
        let row = GpuiLibraryRow { id, face, place };
        strings.update(cx, |strings, cx| {
            row.load(ImageTurn::Visible, &images, theme, strings, window, cx)
        })
    }
}

/// The sidebar's link rows, each as wide as its words, so that none lies under the page's menu.
fn site_links(links: Vec<GpuiSiteLink>, theme: GpuiTheme, direction: TextDirection) -> AnyElement {
    let links = GpuiSiteLinks(links).element(theme, direction);
    let links = match direction {
        TextDirection::LeftToRight => links.items_start(),
        TextDirection::RightToLeft => links.items_end(),
    };
    links.into_any_element()
}

/// The line under a bio that says where it came from.
fn credit(source: BridgePersonSource, strings: &Strings) -> SharedString {
    match source {
        BridgePersonSource::Wikipedia => text!(strings, Localizable, "From Wikipedia"),
        BridgePersonSource::Discogs => text!(strings, Localizable, "From Discogs"),
        BridgePersonSource::MusicBrainz => text!(strings, Localizable, "From MusicBrainz"),
    }
    .into_owned()
    .into()
}
