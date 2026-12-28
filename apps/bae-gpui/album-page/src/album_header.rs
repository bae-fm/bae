//! The open album's head: its title, then its artists and year on one line,
//! then what stands under them: the album page's release picker and buttons, or,
//! in the Details sheet, the release's lines and no buttons.

use std::rc::Rc;

use bae_gpui_album_tracks::{GpuiPeopleText, OpenLink};
use bae_gpui_bae_kit::{
    bridge_release_playability_line,
    bridge_words::{BridgeText, CreditLineText, FactList, PressingText},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeAlbumHeadDetail, BridgeAlbumRating, BridgeAlbumReleaseChoices, BridgeCreditLine,
    BridgeReleaseHead,
};
use bae_gpui_bae_kit_store::ReleaseDetail;
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control},
    focus,
    shot_elements::{shown_mark, shown_text},
    ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton, Heart, MenuLines, Presentations,
    Stars, WindowAction,
};
use bae_gpui_components::{GpuiLinkText, GpuiMoreMenu, MoreMenuLook};
use gpui::{
    div, px, AnyElement, App, Div, Entity, InteractiveElement, IntoElement, ParentElement, Role,
    SharedString, StatefulInteractiveElement, Styled, Window,
};

use crate::{GpuiAlbumMenu, GpuiReleasePicker, SelectRelease};

/// The side of a rating after the ⋯.
const RATING: gpui::Pixels = px(13.);
/// The height of the line that stands where Play would.
const UNPLAYABLE_HEIGHT: gpui::Pixels = px(28.);

pub struct GpuiAlbumHeader<'a> {
    pub title: &'a str,
    /// The album's artists, each that has a page a link.
    pub artists: &'a BridgeCreditLine,
    pub year: Option<i32>,
    /// Open the page of the artist the person chose.
    pub open_artist: OpenLink,
    pub under: HeaderUnder<'a>,
}

/// What stands under the title, artists and year.
pub enum HeaderUnder<'a> {
    /// The album page's release lines, release picker and buttons.
    Page(Box<AlbumPageActions<'a>>),
    /// The release's edition, copy and audio lines, as the Details sheet shows
    /// them, and no buttons.
    Details(&'a BridgeReleaseHead),
    /// That the library lacks the album, where the album page has Play.
    NotInLibrary,
    /// A link to the album that the library has gained since its page opened as lacked,
    /// where the album page has Play.
    InLibrary(WindowAction),
}

pub struct AlbumPageActions<'a> {
    /// The release the page shows.
    pub release: &'a ReleaseDetail,
    /// The album's releases, which the picker offers when there are several.
    pub choices: &'a BridgeAlbumReleaseChoices,
    /// How much of the release Appearance's Detail setting shows.
    pub head_detail: BridgeAlbumHeadDetail,
    pub select_release: SelectRelease,
    pub play: WindowAction,
    /// Open the release's Details sheet.
    pub show_details: WindowAction,
    pub menu: GpuiAlbumMenu,
    /// The window's presentations, where the ⋯ opens its menu.
    pub stack: Entity<Presentations>,
}

/// The lines the page's head shows under the artists and year at `level`: none
/// at Less; at More the release's edition line, then its copy line, each only
/// when the release has something to say for it.
pub fn release_lines(
    release: &ReleaseDetail,
    level: BridgeAlbumHeadDetail,
    strings: &Strings,
) -> Vec<String> {
    match level {
        BridgeAlbumHeadDetail::Less => Vec::new(),
        BridgeAlbumHeadDetail::More => [
            PressingText::line(&release.edition_terms, strings),
            PressingText::copy_line(
                &release.media_terms,
                &release.pressing_details,
                release.total_duration.as_ref(),
                strings,
            ),
        ]
        .into_iter()
        .filter(|line| !line.is_empty())
        .collect(),
    }
}

/// The Details sheet's lines: the edition, copy and audio lines, each only when
/// the release states one of its values.
fn details_lines(head: &BridgeReleaseHead, strings: &Strings) -> Vec<String> {
    let copy = head.copy.as_ref().map(|copy| {
        FactList::joined(
            [
                copy.medium.as_ref().map(|medium| medium.text(strings)),
                copy.length.as_ref().map(|length| length.text(strings)),
            ],
            strings,
        )
    });
    [
        head.edition.as_ref().map(|edition| edition.text(strings)),
        copy,
        head.audio.as_ref().map(|audio| audio.text(strings)),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The album's artists as one line in heading type: each artist that has a page
/// a link in the accent, with the words between them in primary text.
pub fn head_artists(
    artists: &BridgeCreditLine,
    open: OpenLink,
    theme: GpuiTheme,
    strings: &Strings,
) -> Div {
    div().min_w_0().text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY)).child(GpuiPeopleText {
        id: "album-header-artists".into(),
        sentence: artists.name_sentence(strings),
        tint: Some(theme.accent()),
        one_line: true,
        direction: TextDirection::translated(strings),
        theme,
        open,
    })
}

impl GpuiAlbumHeader<'_> {
    pub fn element(
        self,
        theme: GpuiTheme,
        strings: &Entity<Strings>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { title, artists, year, open_artist, under } = self;
        let words = strings.read(cx);
        let tertiary = theme.color(GpuiThemeColor::TEXT_TERTIARY);
        let artists_line = head_artists(artists, open_artist, theme, words);
        let year = year.map(|year| SharedString::from(PressingText::year(year, words)));
        let dot = SharedString::from(FactList::glyph(words));
        let title = GpuiThemeTextStyle::HERO
            .styled_div(true)
            .truncate()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(shown_text(SharedString::from(title.to_owned()), cx));
        let by_line = GpuiThemeTextStyle::HEADING
            .styled_div(true)
            .flex()
            .gap(ThemeSpace::GROUP)
            .whitespace_nowrap()
            .child(artists_line)
            .children(year.map(|year| {
                div()
                    .flex()
                    .flex_none()
                    .gap(ThemeSpace::GROUP)
                    .text_color(tertiary)
                    .child(shown_mark(dot, cx))
                    .child(shown_text(year, cx))
            }));
        let head = div().min_w_0().flex().flex_col().gap(ThemeSpace::INLINE).child(title);
        let head = head.child(by_line);
        match under {
            HeaderUnder::Page(actions) => {
                let lines = release_lines(actions.release, actions.head_detail, strings.read(cx));
                head.children(lines_column(lines, LineFit::One, tertiary, cx))
                    .child(actions.element(theme, strings, window, cx))
                    .into_any_element()
            }
            HeaderUnder::Details(release) => {
                let lines = details_lines(release, strings.read(cx));
                head.children(lines_column(lines, LineFit::Wrap, tertiary, cx)).into_any_element()
            }
            HeaderUnder::NotInLibrary => {
                let words = strings.read(cx);
                let line = text!(words, Person, "Not in your library").into_owned();
                head.child(where_actions_stand(theme).child(shown_text(line, cx)))
                    .into_any_element()
            }
            HeaderUnder::InLibrary(open) => {
                let words = strings.read(cx);
                let link = GpuiLinkText {
                    id: "album-head-view-in-library".into(),
                    text: text!(words, Localizable, "View in library").into_owned().into(),
                    tint: Some(theme.accent()),
                    theme,
                    open,
                };
                head.child(where_actions_stand(theme).child(link)).into_any_element()
            }
        }
    }
}

/// The line where the album page's actions stand, as its Not on this device does.
fn where_actions_stand(theme: GpuiTheme) -> Div {
    GpuiThemeTextStyle::BODY
        .styled_div(true)
        .flex()
        .items_center()
        .pt(ThemeSpace::GROUP)
        .min_h(UNPLAYABLE_HEIGHT + ThemeSpace::GROUP)
        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
}

/// What a release line does when it is wider than the head.
#[derive(Clone, Copy)]
enum LineFit {
    /// The page holds each line to one line, cut with an ellipsis.
    One,
    /// Details, where the person reads the whole line, wraps it.
    Wrap,
}

/// Release lines in detail type, closer together than the head's other parts.
fn lines_column(lines: Vec<String>, fit: LineFit, color: gpui::Rgba, cx: &App) -> Option<Div> {
    (!lines.is_empty()).then(|| {
        let lines = lines.into_iter().map(|line| {
            let view = GpuiThemeTextStyle::DETAIL.styled_div(true);
            let view = match fit {
                LineFit::One => view.truncate(),
                LineFit::Wrap => view,
            };
            view.child(shown_text(SharedString::from(line), cx))
        });
        div().flex().flex_col().gap(ThemeSpace::LINE).text_color(color).children(lines)
    })
}

impl AlbumPageActions<'_> {
    /// The release picker when the album has several releases, then Play,
    /// Details and ⋯ with the person's rating after it.
    fn element(
        self,
        theme: GpuiTheme,
        strings: &Entity<Strings>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { release, choices, select_release, play, show_details, menu, stack, .. } = self;
        let play_focus = focus::kept_focus("album-header-play", window, cx);
        let details_focus = focus::kept_focus("album-header-details", window, cx);
        let menu_focus = focus::kept_focus("album-header-menu", window, cx);
        let words = strings.read(cx);
        let direction = TextDirection::translated(words);
        let play_label = SharedString::from(text!(words, Localizable, "Play").into_owned());
        let details_label = SharedString::from(text!(words, Localizable, "Details").into_owned());
        let options_label =
            SharedString::from(text!(words, Localizable, "Album options").into_owned());
        let elsewhere =
            SharedString::from(text!(words, Localizable, "Not on this device").into_owned());
        let unplayable = bridge_release_playability_line(&release.playability)
            .map(|line| SharedString::from(words.message(&line).into_owned()));
        let rating = menu.rating.clone();
        let picker = choices.shows_release_choices.then(|| {
            let picker = GpuiReleasePicker { choices, select: select_release };
            // In a row the picker takes the width of its segments.
            div()
                .flex()
                .pt(ThemeSpace::INLINE)
                .pb(ThemeSpace::LINE)
                .child(picker.element(theme, strings, window, cx))
        });
        let play_or_why = match unplayable {
            None => {
                GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
                    .element(
                        Control::new("album-header-play", play_label, &play_focus),
                        theme,
                        ButtonAction::Press,
                        move |window, cx| play(window, cx),
                        cx,
                    )
            }
            // The words are the node's value, beside why, its description.
            Some(line) => GpuiThemeTextStyle::BODY
                .styled_div(true)
                .id("album-header-unplayable")
                .role(Role::Label)
                .aria_value(elsewhere.clone())
                .flex()
                .items_center()
                .min_h(UNPLAYABLE_HEIGHT)
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .child(shown_text(elsewhere, cx))
                .aria_description(line.clone())
                .tooltip(help_tip(line, theme))
                .into_any_element(),
        };
        let details =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("album-header-details", details_label, &details_focus),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| show_details(window, cx),
                    cx,
                );
        let entries_strings = strings.clone();
        let menu_entries: MenuLines = Rc::new(move |cx| menu.entries(entries_strings.read(cx)));
        let more = GpuiMoreMenu {
            control: Control::new("album-header-options", options_label, &menu_focus),
            look: MoreMenuLook::Boxed,
            concealed: false,
            entries: menu_entries,
            stack,
            theme,
        };
        let mark = match rating {
            BridgeAlbumRating::Stars { mine: Some(mine), .. } => {
                Some(Stars::Number(mine).element(RATING, theme, strings.read(cx), cx))
            }
            BridgeAlbumRating::Heart { hearted: true, .. } => {
                Some(Heart::element(true, RATING, theme, strings.read(cx), cx))
            }
            BridgeAlbumRating::Stars { mine: None, .. }
            | BridgeAlbumRating::Heart { hearted: false, .. }
            | BridgeAlbumRating::Hidden => None,
        };
        let row = div()
            .flex()
            .pt(ThemeSpace::GROUP)
            .items_center()
            .gap(ThemeSpace::RELATED)
            .child(play_or_why)
            .child(details)
            .child(more)
            .children(
                mark.map(|mark| direction.pad(div(), ThemeSpace::INLINE, px(0.)).child(mark)),
            );
        div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::INLINE)
            .children(picker)
            .child(row)
            .into_any_element()
    }
}
