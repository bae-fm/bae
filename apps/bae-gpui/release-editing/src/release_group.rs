//! One found album: its card with its pressings beneath.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_catalog_name,
    bridge_words::{BridgeText, PressingText},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace},
    BridgeAlbumHeading, BridgePressing, BridgePressingSection, BridgeReleaseGroup,
    BridgeReleaseGroupSource,
};
use bae_gpui_bae_kit_views::{control::symbol, shot_elements::shown_text};
use bae_gpui_components::{GpuiDiscogsDataNotice, LinkControl};
use bae_gpui_services::candidate_picks::ReleaseSelectionFailure;
use gpui::{
    div, AnyElement, App, ElementId, IntoElement, ParentElement, SharedString, Styled, Window,
};
use url::Url;

use crate::{
    pressing_columns::INSET, GpuiPressingRow, GpuiReleaseCard, PressingActions, PressingColumns,
    RowPick,
};

/// A found album in the pressing table.
pub struct GpuiReleaseGroup<'a> {
    pub group: &'a BridgeReleaseGroup,
    /// The card's picture, as [`GpuiReleaseCard::cover`] draws it.
    pub cover: AnyElement,
    /// Whether the rows a run's agreement set aside show beneath the offered ones.
    pub shows_narrowed_out: bool,
    pub importing: bool,
    pub loading: Option<&'a RowPick<'a>>,
    pub failure: Option<&'a ReleaseSelectionFailure>,
    pub actions: &'a PressingActions,
    pub theme: GpuiTheme,
}

impl<'a> GpuiReleaseGroup<'a> {
    /// The group's rows as shown, album by album, each album with its place in the card: the
    /// offered ones, then the ones set aside while those show. A group all of whose rows were
    /// set aside shows none until then.
    pub fn shown(
        group: &'a BridgeReleaseGroup,
        shows_narrowed_out: bool,
    ) -> impl Iterator<Item = (usize, &'a BridgePressingSection, Vec<&'a BridgePressing>)> {
        group
            .sections
            .iter()
            .enumerate()
            .filter(move |(_, section)| shows_narrowed_out || section.offers_rows)
            .map(move |(place, section)| {
                let mut rows: Vec<_> = section.pressings.iter().collect();
                if shows_narrowed_out {
                    rows.extend(&section.narrowed_out);
                }
                (place, section, rows)
            })
    }

    /// The lines the group draws: its card, then each album's heading and rows, and Discogs' data
    /// notice where one of those rows is from Discogs. None while none of its rows shows.
    pub(crate) fn lines(
        group: &'a BridgeReleaseGroup,
        shows_narrowed_out: bool,
    ) -> Vec<GroupLine<'a>> {
        if !shows_narrowed_out && !group.offers_rows {
            return Vec::new();
        }
        let mut lines = vec![GroupLine::Card];
        for (place, section, rows) in Self::shown(group, shows_narrowed_out) {
            lines.extend(section.album.as_ref().map(GroupLine::Heading));
            lines.extend(rows.into_iter().map(GroupLine::Pressing));
            let page = if shows_narrowed_out {
                &section.discogs_page_with_narrowed_out
            } else {
                &section.discogs_page
            };
            lines.extend(page.as_ref().map(|page| GroupLine::DiscogsDataNotice { place, page }));
        }
        lines
    }

    /// The card that heads a group's lines.
    pub(crate) fn card(
        group: &BridgeReleaseGroup,
        cover: AnyElement,
        columns: &PressingColumns,
        theme: GpuiTheme,
        strings: &Strings,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let artists: Vec<String> =
            group.artists.iter().map(|artist| artist.text(strings)).collect();
        let card = GpuiReleaseCard {
            title: PressingText::alternatives(&group.titles, strings).into(),
            artist: (!artists.is_empty())
                .then(|| PressingText::alternatives(&artists, strings).into()),
            cover,
            unread_links: group
                .sources
                .iter()
                .filter(|source| source.album_links_unread)
                .map(|source| source.source)
                .collect(),
        };
        card.element(columns, theme, strings, window, cx).into_any_element()
    }

    /// The group, or nothing while none of its rows shows.
    pub fn element(
        self,
        columns: &PressingColumns,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let Self { group, cover, shows_narrowed_out, importing, loading, failure, actions, theme } =
            self;
        let mut cover = Some(cover);
        let lines: Vec<_> = Self::lines(group, shows_narrowed_out)
            .into_iter()
            .map(|line| match line {
                GroupLine::Card => {
                    let cover = cover.take().expect("a group has one card");
                    Self::card(group, cover, columns, theme, strings, window, cx)
                }
                GroupLine::Heading(album) => {
                    section_heading(group, album, actions, theme, strings, window, cx)
                }
                GroupLine::Pressing(pressing) => {
                    GpuiPressingRow { pressing, importing, loading, failure, actions, theme }
                        .element(columns, strings, window, cx)
                }
                GroupLine::DiscogsDataNotice { place, page } => {
                    discogs_data_notice(&group.id, place, page, actions, theme)
                }
            })
            .collect();
        (!lines.is_empty()).then(|| {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(ThemeSpace::LINE)
                .children(lines)
                .into_any_element()
        })
    }
}

/// One line of a group, which the table draws in a column and a list draws one at a time.
#[derive(Clone, Copy)]
pub(crate) enum GroupLine<'a> {
    Card,
    Heading(&'a BridgeAlbumHeading),
    Pressing(&'a BridgePressing),
    /// Discogs' data notice under an album's rows, with the album's place in the card and
    /// the page the notice opens.
    DiscogsDataNotice {
        place: usize,
        page: &'a Url,
    },
}

/// The album a section of a card's rows are pressings of: its own title, and its catalog's
/// name opening its page there.
pub(crate) fn section_heading(
    group: &BridgeReleaseGroup,
    album: &BridgeAlbumHeading,
    actions: &PressingActions,
    theme: GpuiTheme,
    strings: &Strings,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let direction = TextDirection::translated(strings);
    let title = GpuiThemeTextStyle::STRONG
        .styled_div(true)
        .min_w_0()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_ellipsis()
        .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
        .child(shown_text(album.title.clone(), cx));
    let link = source_link(&group.id, &album.source, actions, theme, strings, window, cx);
    let row = div().flex().items_center().gap(ThemeSpace::RELATED).child(title).child(link);
    direction
        .pad(div(), ThemeSpace::RELATED, gpui::Pixels::ZERO)
        .w_full()
        .pt(ThemeSpace::RELATED)
        .pb(ThemeSpace::LINE)
        .child(row)
        .into_any_element()
}

/// Discogs' data notice under an album's rows, starting where their words do.
pub(crate) fn discogs_data_notice(
    group_id: &str,
    place: usize,
    page: &Url,
    actions: &PressingActions,
    theme: GpuiTheme,
) -> AnyElement {
    let notice = GpuiDiscogsDataNotice {
        // A card's albums have a notice each, and two can open one page, so the album's
        // place in the card tells them apart.
        id: SharedString::from(format!("discogs-data-notice:{group_id}:{place}")).into(),
        page: page.clone(),
        on_stage: false,
        theme,
        open: actions.open_link.clone(),
    };
    div().px(INSET).child(notice).into_any_element()
}

/// One source's name, opening its editorial page for the album. A source that returned the
/// release ungrouped has no page, so its name is text.
fn source_link(
    group_id: &str,
    source: &BridgeReleaseGroupSource,
    actions: &PressingActions,
    theme: GpuiTheme,
    strings: &Strings,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let name: SharedString = bridge_catalog_name(source.source).into();
    let words = GpuiThemeTextStyle::CHIP
        .styled_div(true)
        .flex_none()
        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY));
    let Some(url) = source.group_url.clone() else {
        return words.child(shown_text(name, cx)).into_any_element();
    };
    // A card holds two albums of one catalog and both can have one title, so the page
    // tells their links apart.
    let id = ElementId::from(SharedString::from(format!("album-link:{group_id}:{url}")));
    let help = text!(strings, Localizable, "Open this album on %@", &name).into_owned();
    let line = words
        .flex()
        .items_center()
        .gap(ThemeSpace::INLINE)
        .child(shown_text(name.clone(), cx))
        .child(symbol(
            "north_east.svg",
            GpuiThemeIcon::SMALL.symbol_size(),
            theme.color(GpuiThemeColor::TEXT_TERTIARY),
        ));
    let open = actions.open_link.clone();
    LinkControl {
        id,
        name,
        help: Some(help.into()),
        view: line,
        theme,
        open: Rc::new(move |window, cx| open(url.clone(), window, cx)),
    }
    .element(window, cx)
}
