//! The credits of the Details sheet: the musicians as tiles, then the works,
//! production and other credits as rows on one grid, each section under its
//! heading, in the order core gave them.

use bae_gpui_album_tracks::{GpuiCreditSection, GpuiPeopleText, OpenLink, OpenWork};
use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, NameSentence},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeCoveredTracks, BridgeCreditsSection, BridgeDetailsCredit, BridgeDetailsWork,
    BridgeImageRef, BridgeNameLink,
};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use bae_gpui_components::{Artwork, ArtworkMask, GpuiLinkText};
use gpui::{
    div, px, AnyElement, App, ElementId, IntoElement, ParentElement, Pixels, SharedString, Styled,
    Window,
};

/// The grid's first two columns, which every section shares so its roles, names
/// and tracks line up from section to section.
const ROLE_COLUMN: Pixels = px(160.);
const NAME_COLUMN: Pixels = px(240.);
/// The side of a musician's picture.
const PICTURE: Pixels = px(56.);

/// Draws the picture `image` as `artwork` shapes it, or its missing face, with
/// the strings its states are worded in.
pub type DrawPicture<'a> = dyn FnMut(
        ElementId,
        Option<&BridgeImageRef>,
        Artwork,
        &Strings,
        &mut Window,
        &mut App,
    ) -> AnyElement
    + 'a;

pub(crate) struct GpuiDetailsCredits<'a> {
    pub(crate) sections: &'a [BridgeCreditsSection],
    pub(crate) open_link: OpenLink,
    pub(crate) open_work: OpenWork,
    pub(crate) theme: GpuiTheme,
}

impl GpuiDetailsCredits<'_> {
    /// One element for each section.
    pub(crate) fn sections(
        &self,
        picture: &mut DrawPicture,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let mut drawn = Vec::new();
        for (index, section) in self.sections.iter().enumerate() {
            let rows = match section {
                BridgeCreditsSection::Musicians { credits } => {
                    vec![self.tiles(index, credits, picture, strings, window, cx)]
                }
                BridgeCreditsSection::Works { works, .. } => works
                    .iter()
                    .enumerate()
                    .map(|(row, work)| self.work_row(index, row, work, strings, cx))
                    .collect(),
                BridgeCreditsSection::Production { credits }
                | BridgeCreditsSection::Other { credits } => credits
                    .iter()
                    .enumerate()
                    .map(|(row, credit)| self.credit_row(index, row, credit, strings, cx))
                    .collect(),
            };
            let section = GpuiCreditSection {
                id: ElementId::NamedInteger("details-section".into(), index as u64),
                title: GpuiCreditSection::heading(section, strings),
                rows,
                direction: TextDirection::translated(strings),
            };
            drawn.push(section.into_any_element());
        }
        drawn
    }

    /// A tile for each musician: a round picture, the name, what they played
    /// and, when the credit covers only some tracks, which.
    fn tiles(
        &self,
        section: usize,
        credits: &[BridgeDetailsCredit],
        picture: &mut DrawPicture,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let direction = TextDirection::translated(strings);
        let mut tiles = Vec::new();
        for (row, credit) in credits.iter().enumerate() {
            for (position, person) in credit.people.iter().enumerate() {
                let id: SharedString = format!("details-tile-{section}-{row}-{position}").into();
                let face = picture(
                    ElementId::Name(id.clone()),
                    person.picture.as_ref(),
                    Artwork { mask: ArtworkMask::Round, ..Artwork::square(PICTURE, self.theme) },
                    strings,
                    window,
                    cx,
                );
                tiles.push(
                    direction
                        .row(div())
                        // A name longer than the row wraps inside its tile.
                        .min_w_0()
                        .items_center()
                        .gap(ThemeSpace::RELATED)
                        .child(div().flex_none().size(PICTURE).child(face))
                        .child(self.who(id, person, credit, strings, cx)),
                );
            }
        }
        direction
            .row(div())
            .flex_wrap()
            .gap_x(ThemeSpace::SECTION)
            .gap_y(ThemeSpace::GROUP)
            .children(tiles)
            .into_any_element()
    }

    /// The words beside a musician's picture.
    fn who(
        &self,
        id: SharedString,
        person: &BridgeNameLink,
        credit: &BridgeDetailsCredit,
        strings: &Strings,
        cx: &App,
    ) -> gpui::Div {
        let page = person.link.clone();
        let open = self.open_link.clone();
        let name = GpuiLinkText {
            id: ElementId::Name(format!("{id}-name").into()),
            text: person.name.clone().into(),
            tint: Some(self.theme.accent()),
            theme: self.theme,
            open: std::rc::Rc::new(move |window, cx| open(page.clone(), window, cx)),
        };
        let role = SharedString::from(credit.role.text(strings));
        let tracks = credit.tracks.as_ref().map(|tracks| {
            GpuiThemeTextStyle::FINE
                .styled_div(true)
                .text_color(self.theme.color(GpuiThemeColor::TEXT_TERTIARY))
                .child(shown_text(tracks.text(strings), cx))
        });
        div()
            .flex()
            .flex_col()
            .min_w_0()
            // The link is as wide as its words, and wraps them at the tile's width.
            .child(
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(name),
            )
            .child(
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .text_color(self.theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shown_text(role, cx)),
            )
            .children(tracks)
    }

    /// The role, the names, then the tracks.
    fn credit_row(
        &self,
        section: usize,
        row: usize,
        credit: &BridgeDetailsCredit,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let id: SharedString = format!("details-credit-{section}-{row}").into();
        let names = GpuiPeopleText {
            id: id.clone(),
            sentence: NameSentence::people(&credit.people, None, strings),
            tint: Some(self.theme.accent()),
            one_line: false,
            direction: TextDirection::translated(strings),
            theme: self.theme,
            open: self.open_link.clone(),
        };
        let role = div().child(
            div()
                .text_color(self.theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .child(shown_text(credit.role.text(strings), cx)),
        );
        self.row(role, names.into_any_element(), credit.tracks.as_ref(), strings, cx)
    }

    /// A work's title, which opens its page, "by" and its writers, then its
    /// tracks. A part stands in under the work it belongs to.
    fn work_row(
        &self,
        section: usize,
        row: usize,
        work: &BridgeDetailsWork,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let direction = TextDirection::translated(strings);
        let page = work.page_work_id.clone();
        let open = self.open_work.clone();
        let id: SharedString = format!("details-work-{section}-{row}").into();
        let title = GpuiLinkText {
            id: ElementId::Name(id.clone()),
            text: work.title.clone().into(),
            tint: Some(self.theme.accent()),
            theme: self.theme,
            open: std::rc::Rc::new(move |window, cx| open(page.clone(), window, cx)),
        };
        let title =
            direction.pad(div().flex(), ThemeSpace::EDGE * work.depth as f32, px(0.)).child(title);
        // "by" and the words between writers are grey.
        let writers = work.composers.as_ref().map(|composers| {
            let by = text!(strings, Localizable, "by");
            GpuiPeopleText {
                id: format!("details-writers-{section}-{row}").into(),
                sentence: NameSentence::people(&composers.people, Some(&by), strings),
                tint: Some(self.theme.accent()),
                one_line: false,
                direction,
                theme: self.theme,
                open: self.open_link.clone(),
            }
        });
        let writers =
            div().text_color(self.theme.color(GpuiThemeColor::TEXT_SECONDARY)).children(writers);
        self.row(title, writers.into_any_element(), work.tracks.as_ref(), strings, cx)
    }

    /// One row on the grid every section shares.
    fn row(
        &self,
        first: gpui::Div,
        names: AnyElement,
        tracks: Option<&BridgeCoveredTracks>,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let tracks = tracks.map(|tracks| {
            div()
                .flex_none()
                .whitespace_nowrap()
                .text_color(self.theme.color(GpuiThemeColor::TEXT_TERTIARY))
                .child(shown_text(tracks.text(strings), cx))
        });
        TextDirection::translated(strings)
            .row(GpuiThemeTextStyle::BODY.styled_div(true))
            .items_center()
            .gap(ThemeSpace::PAGE)
            .py(ThemeSpace::ROW)
            .child(first.flex_none().w(ROLE_COLUMN))
            .child(div().flex_none().w(NAME_COLUMN).child(names))
            .children(tracks)
            .into_any_element()
    }
}
