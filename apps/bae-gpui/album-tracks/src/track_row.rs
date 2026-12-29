use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, StarsNumber},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeOpacity, ThemeRadius,
        ThemeSpace,
    },
    BridgeCoverImageSource, BridgeCurrentTrackState, BridgeImageRef, BridgeListedTrack,
    BridgeMemberRef, BridgePictureTurn, BridgeTrackRating,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore};
use bae_gpui_bae_kit_store::Track;
use bae_gpui_bae_kit_views::{
    control::Control,
    raised_shadow,
    shot_elements::{shot_selected, shown_text},
    spoken_row_name, ButtonAction, ButtonSize, Heart, Stars, WindowAction,
};
use bae_gpui_components::{Artwork, ArtworkMask, GpuiIconButton, GpuiPersonTag, IconButtonLook};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, Div, ElementId, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, Pixels, Role, SharedString,
    StatefulInteractiveElement, Styled, Window,
};

use crate::row_save::RowSave;
use crate::{GpuiTrackLead, RowSaveSource, TrackLeadActions, TrackSaves};

/// What leads a track row.
pub enum TrackRowLead {
    /// The track's position, Play under the pointer (Pause on the current track
    /// while it plays), and the speaker on the current track, in a column `width`
    /// wide.
    Position {
        number: SharedString,
        width: Pixels,
        actions: TrackLeadActions,
    },
    /// A number or time hanging in the margin left of the list's edge,
    /// right-aligned in a column `width` wide; `text` is `None` for a row with no
    /// value in it, which still keeps the column's width.
    Hanging {
        text: Option<SharedString>,
        width: Pixels,
    },
    /// A track's position alone, in a column `width` wide, on a track that
    /// nothing plays.
    Number {
        text: SharedString,
        width: Pixels,
    },
    None,
}

/// Where a row is in its list's drag of a row.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TrackRowLift {
    Resting,
    /// Left faint in its place.
    Lifted,
    /// The copy under the pointer.
    Dragging,
}

/// Where a row is drawn, which sets what else it shows.
pub enum TrackRowPlace {
    /// The album page, whose header shows the cover.
    Album,
    /// A list other than the album page: a playlist, the queue, History, search,
    /// a work's recordings or a composer's track credits.
    Listed { cover: Option<BridgeImageRef>, listed: TrackRowListed },
}

/// What a row of a list other than the album page shows besides its track.
pub struct TrackRowListed {
    /// The person the row names before its length, with their picture.
    pub who: Option<BridgeMemberRef>,
    pub lift: TrackRowLift,
    /// Lines the cover up with a page's edge instead of the row's inset, the
    /// fill reaching past it, as a page's rows do.
    pub bleed: bool,
    /// The Remove from queue button, which shows at the row's end under the
    /// pointer; `None` draws no button.
    pub remove: Option<TrackRowRemove>,
}

pub struct TrackRowRemove {
    pub focus: FocusHandle,
    pub perform: WindowAction,
}

/// One row of a track list, as drawn: an album's tracks, a playlist's, the
/// queue's, History's, search's, a work's recordings and a composer's track
/// credits. The place sets what it shows: the album page leads with the track's
/// position and shows no cover, a playlist's or History's row hangs its number
/// or time left of the cover, and the other lists have no lead. Every row has the
/// hover fill, the slot for the track's rating after it, and, where the list lets
/// the person pick tracks, the picked fill.
pub struct GpuiTrackRow {
    /// Tells the row apart from the other rows of its window.
    pub id: ElementId,
    pub lead: TrackRowLead,
    pub title: SharedString,
    /// The line under the title: the credit line and the album joined by a comma
    /// in a list, or the artist on an album page that shows one.
    pub subtitle: Option<SharedString>,
    pub duration: SharedString,
    /// What the row's length follows to show a ring in its place while the track is saved;
    /// `None` for a track of an album the library lacks.
    pub save: Option<RowSaveSource>,
    pub place: TrackRowPlace,
    /// What playback does with the track, on the current track's row; `None` on
    /// every other row, and on each row of a list that marks none.
    pub current: Option<BridgeCurrentTrackState>,
    /// Whether the pointer is over the row.
    pub hover: bool,
    /// The opacity of the accent that the flash of a reveal of the row's track
    /// fills the row with now; `None` on a row that shows no flash.
    pub flash: Option<f32>,
    /// Whether the row is among the tracks picked together: it sits on the soft
    /// accent, and a screen reader reads it as selected.
    pub picked: bool,
    /// The person's rating of the track under the library's rating system, in
    /// the slot after the row: stars, one heart for a hearted track, or no slot
    /// at all. The slot stays empty for a track with nothing to show so every
    /// row's length lines up.
    pub rating: BridgeTrackRating,
    /// Whether the row's list reads it as one control, named by [`Self::spoken_name`], so that
    /// its stars or heart say nothing of their own.
    pub one_control: bool,
}

impl GpuiTrackRow {
    /// The least width of the album page's lead: the play button and the playing
    /// glyph that take the number's place.
    const LEADING_SLOT_MIN_WIDTH: Pixels = px(22.);
    pub const COVER_SIZE: Pixels = px(40.);
    /// A row with a cover is as tall as the album page's two-line row.
    pub const LISTED_HEIGHT: Pixels = px(52.);
    /// The space between a row's columns.
    pub const GAP: Pixels = ThemeSpace::GROUP;
    /// A row's inset from its fill's edges.
    pub const INSET: Pixels = ThemeSpace::RELATED;
    const DURATION_WIDTH: Pixels = px(32.);
    const RATING_SIZE: Pixels = px(10.);

    /// How far a hanging lead reaches into the margin left of its list: its width
    /// and the gap after it.
    pub fn hang(lead_width: Pixels) -> Pixels {
        lead_width + Self::GAP
    }

    /// A track of an album's list. `position_width` is the widest position label
    /// in the release, so every row's number column is as wide and no label
    /// wraps.
    pub fn album(
        id: impl Into<ElementId>,
        track: &Track,
        position_width: Pixels,
        actions: TrackLeadActions,
        saves: &TrackSaves,
        strings: &Strings,
    ) -> Self {
        Self {
            id: id.into(),
            lead: TrackRowLead::Position {
                number: track.position_text.clone().into(),
                width: position_width.max(Self::LEADING_SLOT_MIN_WIDTH),
                actions,
            },
            title: track.title.clone().into(),
            subtitle: track.display_artist.as_ref().map(|artist| artist.text(strings).into()),
            duration: strings.desktop_duration(track.duration_clock).into(),
            save: Some(saves.of(&track.id)),
            place: TrackRowPlace::Album,
            current: track.current,
            hover: false,
            flash: None,
            picked: false,
            one_control: false,
            rating: track.rating,
        }
    }

    /// A track of a list other than the album page: its cover, its title over its
    /// credit line and album, its length and rating. `current` is what playback
    /// does with the track, on the current track's row. The row has no lead until
    /// its list sets one.
    pub fn listed(
        id: impl Into<ElementId>,
        track: &BridgeListedTrack,
        current: Option<BridgeCurrentTrackState>,
        listed: TrackRowListed,
        saves: &TrackSaves,
        strings: &Strings,
    ) -> Self {
        let display = &track.display;
        let artists = display.artist_line.as_ref().map(|line| line.text(strings));
        let line = listed_line(artists.as_deref(), &display.album_title, strings);
        Self {
            id: id.into(),
            lead: TrackRowLead::None,
            title: display.title.clone().into(),
            subtitle: (!line.is_empty()).then(|| line.into()),
            duration: strings.desktop_duration(track.duration_clock).into(),
            save: Some(saves.of(&track.track_id)),
            place: TrackRowPlace::Listed { cover: display.cover_image.clone(), listed },
            current,
            hover: false,
            flash: None,
            picked: false,
            one_control: false,
            rating: track.rating,
        }
    }

    /// The row's name for a screen reader that reads it as one control: its title,
    /// the line under it, its length, or *Saving* while the track is saved, and its rating.
    pub fn spoken_name(&self, strings: &Strings) -> SharedString {
        let rating = match self.rating {
            BridgeTrackRating::Stars { mine: Some(mine) } => {
                Some(Stars::words(StarsNumber::number(&mine), strings))
            }
            BridgeTrackRating::Heart { hearted: true } => Some(Heart::words(strings)),
            BridgeTrackRating::Hidden
            | BridgeTrackRating::Stars { mine: None }
            | BridgeTrackRating::Heart { hearted: false } => None,
        };
        // While the track is saved, the row shows a ring in its length's place.
        let saving: Option<SharedString> = self
            .save
            .as_ref()
            .is_some_and(RowSaveSource::runs)
            .then(|| text!(strings, Localizable, "Saving").into_owned().into());
        let length = saving.as_ref().unwrap_or(&self.duration);
        let words = [Some(&self.title), self.subtitle.as_ref(), Some(length), rating.as_ref()];
        spoken_row_name(words, strings)
    }

    /// The row, with its cover and person's picture loaded from the library's
    /// image store.
    pub fn load<H: ImageCore>(
        self,
        turn: BridgePictureTurn,
        images: &ImageStore<H>,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        self.element(
            theme,
            strings,
            |cover, style, window, cx| {
                let source =
                    cover.map(|image| BridgeCoverImageSource::Library { image: image.clone() });
                let source = source.map(Into::into);
                style.load("track-cover", source, turn, images, strings, window, cx)
            },
            |person, window, cx| {
                GpuiPersonTag::load("track-person".into(), person, false, theme, images, window, cx)
            },
            window,
            cx,
        )
    }

    /// An album page's row, which draws no cover and names no person.
    pub fn album_element(
        self,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        self.element(
            theme,
            strings,
            |_, _, _, _| unreachable!("the album page's row has no cover"),
            |_, _, _| unreachable!("the album page's row names no person"),
            window,
            cx,
        )
    }

    /// The row, with `cover` drawing a listed row's cover and `person` drawing
    /// its person.
    pub fn element(
        self,
        theme: GpuiTheme,
        strings: &Strings,
        cover: impl FnOnce(Option<&BridgeImageRef>, Artwork, &mut Window, &mut App) -> AnyElement,
        person: impl FnOnce(&BridgeMemberRef, &mut Window, &mut App) -> AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        // The pictures keep their loads under keys of their own row.
        window.with_element_namespace(self.id.clone(), |window| {
            self.draw(theme, strings, cover, person, window, cx)
        })
    }

    fn draw(
        self,
        theme: GpuiTheme,
        strings: &Strings,
        cover: impl FnOnce(Option<&BridgeImageRef>, Artwork, &mut Window, &mut App) -> AnyElement,
        person: impl FnOnce(&BridgeMemberRef, &mut Window, &mut App) -> AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self {
            id,
            lead,
            title,
            subtitle,
            duration,
            save,
            place,
            current,
            hover,
            flash,
            picked,
            rating,
            one_control,
        } = self;
        let direction = TextDirection::translated(strings);
        // The album page's row has no cover, person or remove button, and no list
        // drags it.
        let (cover_ref, who, lift, bleed, remove) = match place {
            TrackRowPlace::Album => (None, None, TrackRowLift::Resting, false, None),
            TrackRowPlace::Listed {
                cover,
                listed: TrackRowListed { who, lift, bleed, remove },
            } => (Some(cover), who, lift, bleed, remove),
        };
        let shows_cover = cover_ref.is_some();

        // The fill bleeds past the text column so the text stays aligned with the
        // header above the list: on the album page and a page's rows by the
        // inset, and in a hanging row by the lead and its gap.
        let hanging = match &lead {
            TrackRowLead::Hanging { width, .. } => Some(Self::hang(*width)),
            TrackRowLead::Position { .. } | TrackRowLead::Number { .. } | TrackRowLead::None => {
                None
            }
        };
        let inset_bleed = if bleed || !shows_cover { Self::INSET } else { px(0.) };
        let start_bleed = hanging.unwrap_or(inset_bleed);
        let start_inset = if hanging.is_some() { px(0.) } else { Self::INSET };

        let lead = match lead {
            TrackRowLead::Position { number, width, actions } => Some(
                GpuiTrackLead { number, current, hover, width }
                    .element(actions, theme, strings, cx),
            ),
            TrackRowLead::Hanging { text, width } => Some(match text {
                Some(text) => {
                    let style = GpuiThemeTextStyle::DETAIL;
                    style
                        .styled_div(true)
                        .child(shown_text(text, cx))
                        .font(style.tabular_font())
                        .flex_none()
                        .w(width)
                        .whitespace_nowrap()
                        .text_align(direction.text_end())
                        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                        .into_any_element()
                }
                None => div().flex_none().w(width).into_any_element(),
            }),
            TrackRowLead::Number { text, width } => {
                let style = GpuiThemeTextStyle::DETAIL;
                Some(
                    style
                        .styled_div(true)
                        .child(shown_text(text, cx))
                        .font(style.tabular_font())
                        .flex_none()
                        .w(width)
                        .whitespace_nowrap()
                        .text_align(direction.text_end())
                        .text_color(theme.color(GpuiThemeColor::TEXT_TERTIARY))
                        .into_any_element(),
                )
            }
            TrackRowLead::None => None,
        };
        let cover = cover_ref.map(|image| {
            let style = Artwork {
                mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
                ..Artwork::square(Self::COVER_SIZE, theme)
            };
            cover(image.as_ref(), style, window, cx)
        });

        let title_color = if current.is_some() {
            theme.accent()
        } else {
            theme.color(GpuiThemeColor::TEXT_PRIMARY)
        };
        let line = |text: SharedString, style: GpuiThemeTextStyle| {
            style
                .styled_div(true)
                .child(shown_text(text, cx))
                .min_w_0()
                .whitespace_nowrap()
                .overflow_hidden()
                .text_ellipsis()
        };
        let texts = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(ThemeSpace::LINE)
            .child(line(title, GpuiThemeTextStyle::ROW_TITLE).text_color(title_color))
            .children(subtitle.map(|subtitle| {
                line(subtitle, GpuiThemeTextStyle::DETAIL)
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            }));

        let who = who.map(|who| div().flex_none().child(person(&who, window, cx)));
        let style = GpuiThemeTextStyle::DETAIL;
        let duration = style
            .styled_div(true)
            .child(shown_text(duration, cx))
            .font(style.tabular_font())
            .flex_none()
            .when(shows_cover, |duration| duration.min_w(Self::DURATION_WIDTH))
            .text_align(direction.text_end())
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY));
        let duration = match save {
            Some(save) => RowSave::place(save, duration, one_control, strings, window, cx),
            None => duration.into_any_element(),
        };
        // The button keeps its place while hidden, so the pointer entering never
        // changes the row's layout.
        let remove = remove.map(|remove| {
            if !hover {
                return div().flex_none().size(ButtonSize::Small.height()).into_any_element();
            }
            let label = text!(strings, Localizable, "Remove from queue");
            let perform = remove.perform;
            GpuiIconButton {
                control: Control::new("track-remove", label, &remove.focus),
                icon: "close.svg",
                icon_size: GpuiThemeIcon::SMALL,
                help: None,
                value: None,
                look: IconButtonLook::Small,
                theme,
            }
            .element(ButtonAction::Press, move |window, cx| perform(window, cx), cx)
        });

        let slot = rating_slot(rating, one_control, theme, strings, cx);
        let (slot_in_row, slot_beside) = if shows_cover { (slot, None) } else { (None, slot) };

        let fill = if lift == TrackRowLift::Dragging {
            Some(theme.surfaces().elevated)
        } else if picked {
            Some(theme.accent().opacity(ThemeOpacity::TINT))
        } else if hover {
            Some(theme.color(GpuiThemeColor::HOVER))
        } else {
            None
        };
        let row = div()
            .flex()
            .relative()
            .items_center()
            .gap(Self::GAP)
            .rounded(ThemeRadius::CONTROL)
            .map(|row| direction.pad(row, start_inset, Self::INSET))
            .map(|row| direction.margin(row, -start_bleed, -inset_bleed))
            .map(|row| if shows_cover { row.h(Self::LISTED_HEIGHT) } else { row.h_full() })
            .when_some(fill, |row, fill| row.bg(fill))
            .when(lift == TrackRowLift::Dragging, |row| {
                row.shadow(raised_shadow(theme)).opacity(0.75)
            })
            // Under the row's words; a click passes through it to the row.
            .children(flash.map(|opacity| {
                div()
                    .absolute()
                    .inset_0()
                    .rounded(ThemeRadius::CONTROL)
                    .bg(theme.accent().opacity(opacity))
            }))
            .children(lead)
            .children(cover)
            .child(texts)
            .children(who)
            .child(duration)
            .children(slot_in_row)
            .children(remove)
            // A row a move left in its place fades under a veil of the pane's
            // surface, the ground it lies on.
            .when(lift == TrackRowLift::Lifted, |row| {
                row.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(ThemeRadius::CONTROL)
                        .bg(theme.surfaces().surface.opacity(0.55)),
                )
            });

        // A screen reader reads a picked row's words as selected.
        let row = if picked { shot_selected(row, cx) } else { row.into_any_element() };
        // A screen reader reads the row's pieces together, in the order the row
        // draws them.
        let group =
            |row: Div| row.id(id).role(Role::Group).when(picked, |row| row.aria_selected(true));
        match slot_beside {
            // The album page keeps the slot beside the row, outside its fill.
            Some(slot) => group(
                div()
                    .flex()
                    .h_full()
                    .items_center()
                    .gap(ThemeSpace::COMPACT)
                    .child(div().flex_1().min_w_0().h_full().flex().flex_col().child(row))
                    .child(div().flex_none().child(slot)),
            )
            .into_any_element(),
            None => {
                group(div().when(!shows_cover, |view| view.h_full().flex().flex_col()).child(row))
                    .into_any_element()
            }
        }
    }
}

/// The credit line and the album joined by a comma, the line under a title in
/// every track list but the album page.
fn listed_line(artists: Option<&str>, album: &str, strings: &Strings) -> String {
    artists
        .into_iter()
        .chain([album])
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(&text!(strings, Core, "core.label.list_separator"))
}

/// The slot for the track's rating, empty when there is nothing to show; `None`
/// under the rating system that shows none.
fn rating_slot(
    rating: BridgeTrackRating,
    one_control: bool,
    theme: GpuiTheme,
    strings: &Strings,
    cx: &App,
) -> Option<AnyElement> {
    let size = GpuiTrackRow::RATING_SIZE;
    match rating {
        BridgeTrackRating::Hidden => None,
        BridgeTrackRating::Stars { mine: Some(mine) } => {
            let stars = Stars::Scale(Some(mine));
            Some(if one_control {
                stars.graphic(size, theme, strings).into_any_element()
            } else {
                stars.element(size, theme, strings, cx)
            })
        }
        BridgeTrackRating::Stars { mine: None } => {
            Some(div().flex_none().w(Stars::scale_width(size)).h(size).into_any_element())
        }
        BridgeTrackRating::Heart { hearted: true } => Some(if one_control {
            Heart::graphic(true, size, theme).into_any_element()
        } else {
            Heart::element(true, size, theme, strings, cx)
        }),
        BridgeTrackRating::Heart { hearted: false } => Some(
            div()
                .invisible()
                .child(Heart::element(false, size, theme, strings, cx))
                .into_any_element(),
        ),
    }
}
