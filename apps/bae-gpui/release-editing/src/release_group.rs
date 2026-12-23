//! One found album: its card with its pressings beneath.

use bae_gpui_bae_kit::{
    bridge_catalog_name,
    bridge_words::{BridgeText, PressingText},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace},
    BridgeAlbumHeading, BridgePressing, BridgeReleaseGroup, BridgeReleaseGroupSource,
};
use bae_gpui_bae_kit_views::{
    control::{help_tip, symbol, Control},
    shot_elements::{shot_button, shot_text, Role as ShotRole, Semantics},
};
use bae_gpui_services::candidate_picks::{LoadingPick, ReleaseSelectionFailure};
use gpui::{
    div, AnyElement, App, ElementId, IntoElement, ParentElement, Role, SharedString,
    StatefulInteractiveElement, Styled, Window,
};

use crate::{GpuiPressingRow, GpuiReleaseCard, PressingActions, PressingColumns};

/// A found album in the pressing table.
pub struct GpuiReleaseGroup<'a> {
    pub group: &'a BridgeReleaseGroup,
    /// The card's picture, as [`GpuiReleaseCard::cover`] draws it.
    pub cover: AnyElement,
    /// Whether the rows a run's agreement set aside show beneath the offered ones.
    pub shows_narrowed_out: bool,
    pub importing: bool,
    pub loading: Option<&'a LoadingPick<'a>>,
    pub failure: Option<&'a ReleaseSelectionFailure>,
    pub actions: &'a PressingActions,
    pub theme: GpuiTheme,
}

impl<'a> GpuiReleaseGroup<'a> {
    /// The group's rows as shown, album by album: the offered ones, then the ones set aside
    /// while those show. A group all of whose rows were set aside shows none until then.
    pub fn shown(
        group: &'a BridgeReleaseGroup,
        shows_narrowed_out: bool,
    ) -> impl Iterator<Item = (Option<&'a BridgeAlbumHeading>, Vec<&'a BridgePressing>)> {
        group.sections.iter().filter_map(move |section| {
            let mut rows: Vec<_> = section.pressings.iter().collect();
            if shows_narrowed_out {
                rows.extend(&section.narrowed_out);
            }
            (!rows.is_empty()).then_some((section.album.as_ref(), rows))
        })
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
        let mut sections = Self::shown(group, shows_narrowed_out).peekable();
        sections.peek()?;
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
        let mut lines = vec![card.element(columns, theme, strings, window, cx).into_any_element()];
        for (album, rows) in sections {
            if let Some(album) = album {
                lines.push(section_heading(group, album, actions, theme, strings, window, cx));
            }
            for pressing in rows {
                let row = GpuiPressingRow { pressing, importing, loading, failure, actions, theme };
                lines.push(row.element(columns, strings, window, cx));
            }
        }
        Some(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(ThemeSpace::LINE)
                .children(lines)
                .into_any_element(),
        )
    }
}

/// The album a section of a card's rows are pressings of: its own title, and its catalog's
/// name opening its page there.
fn section_heading(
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
        .child(shot_text(album.title.clone(), cx));
    let id: ElementId = SharedString::from(format!(
        "album-link:{}:{:?}:{}",
        group.id, album.source.source, album.title
    ))
    .into();
    let link = source_link(id, &album.source, actions, theme, strings, window, cx);
    let row = direction.row(div()).items_center().gap(ThemeSpace::RELATED).child(title).child(link);
    direction
        .pad(div(), ThemeSpace::RELATED, gpui::Pixels::ZERO)
        .w_full()
        .pt(ThemeSpace::RELATED)
        .pb(ThemeSpace::LINE)
        .child(row)
        .into_any_element()
}

/// One source's name, opening its editorial page for the album. A source that returned the
/// release ungrouped has no page, so its name is text.
fn source_link(
    id: ElementId,
    source: &BridgeReleaseGroupSource,
    actions: &PressingActions,
    theme: GpuiTheme,
    strings: &Strings,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let direction = TextDirection::translated(strings);
    let name: SharedString = bridge_catalog_name(source.source).into();
    let words = GpuiThemeTextStyle::CHIP
        .styled_div(true)
        .flex_none()
        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY));
    let Some(url) = source.group_url.clone() else {
        return words.child(shot_text(name, cx)).into_any_element();
    };
    let focus = window.use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle()).read(cx).clone();
    let help = text!(strings, Localizable, "Open this album on %@", &name).into_owned();
    let line = direction
        .row(words)
        .items_center()
        .gap(ThemeSpace::INLINE)
        .child(shot_text(name.clone(), cx))
        .child(symbol(
            "north_east.svg",
            GpuiThemeIcon::SMALL.symbol_size(),
            theme.color(GpuiThemeColor::TEXT_TERTIARY),
        ));
    let control = Control::new(id, name, &focus);
    let view = control
        .element(line, Role::Link, theme)
        .aria_description(help.clone())
        .tooltip(help_tip(help.into(), theme));
    let open = actions.open_link.clone();
    let mut semantics = Semantics::new(ShotRole::Link, "Link");
    semantics.label = Some(control.label.to_string());
    shot_button(
        control.action(view, false, move |window, cx| open(url.clone(), window, cx)),
        semantics,
        &control.focus,
        cx,
    )
}
