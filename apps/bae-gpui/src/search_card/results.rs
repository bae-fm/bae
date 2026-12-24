//! The list of what the search found, a view for each time the card shows.

use std::rc::Rc;

use bae_gpui_album_tracks::{GpuiTrackRow, TrackRowLift, TrackRowListed};
use bae_gpui_bae_kit::{
    bridge_words::BridgeText, text, theme::ThemeSpace, BridgeAlbumSearchResult,
    BridgeArtistSummary, BridgeComposerSummary, BridgeImageRef, BridgeSearchResults,
    BridgeTrackList, BridgeTrackRow, BridgeWorkSummary, ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageCore, LibraryCalls};
use bae_gpui_bae_kit_store::SearchResults;
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    focus::{kept_focus, ConfirmControl},
    resize_run,
    view_work_counter::ViewWorkCounter,
    AnchorBounds, WindowAction,
};
use bae_gpui_components::GpuiSearchSection;
use bae_gpui_library_kit::{
    clear_picks_while_shown, GpuiLibraryRow, LibraryRowAction, LibraryRowFace, LibraryRowPicture,
    LibraryRowPlace, LibraryRowPress, LibraryRowShown, ListedTrackRow, PointerRest, TrackListing,
};
use bae_gpui_services::desktop_services::DesktopServices;
use gpui::{
    div, list, AnyElement, Context, ElementId, InteractiveElement, IntoElement, ListAlignment,
    ListSizingBehavior, ListState, ParentElement, Render, Role, SharedString,
    StatefulInteractiveElement, Styled, Subscription, WeakEntity, Window,
};

use super::{face, GpuiSearchCard, SearchCardParts, SearchPick};

/// The card's face around the rows of the answer the store has.
pub(super) struct SearchResultsCard<H: DesktopServices + LibraryCalls + ImageCore> {
    card: WeakEntity<GpuiSearchCard<H>>,
    parts: Rc<SearchCardParts<H>>,
    list: ListState,
    _subscriptions: [Subscription; 3],
}

/// One row of the list.
enum Item {
    Heading(Section),
    Album(BridgeAlbumSearchResult),
    Artist(BridgeArtistSummary),
    Track(BridgeTrackRow),
    Composer(BridgeComposerSummary),
    Work(BridgeWorkSummary),
}

#[derive(Clone, Copy)]
enum Section {
    Albums,
    Artists,
    Tracks,
    Composers,
    Works,
}

/// How many rows the list has: each section that found something, under its heading.
fn item_count(found: &BridgeSearchResults) -> usize {
    let counts = found.section_counts;
    [
        (counts.albums, found.albums.len()),
        (counts.artists, found.artists.len()),
        (counts.tracks, found.tracks.len()),
        (counts.composers, found.composers.len()),
        (counts.works, found.works.len()),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(_, rows)| rows + 1)
    .sum()
}

/// The row at `index`, the sections in the order the card shows them.
fn item(found: &BridgeSearchResults, mut index: usize) -> Option<Item> {
    fn in_section<T: Clone>(
        index: &mut usize,
        count: u64,
        rows: &[T],
        section: Section,
        row: fn(T) -> Item,
    ) -> Option<Item> {
        if count == 0 {
            return None;
        }
        if *index == 0 {
            return Some(Item::Heading(section));
        }
        *index -= 1;
        match rows.get(*index) {
            Some(found) => Some(row(found.clone())),
            None => {
                *index -= rows.len();
                None
            }
        }
    }
    let counts = found.section_counts;
    let index = &mut index;
    in_section(index, counts.albums, &found.albums, Section::Albums, Item::Album)
        .or_else(|| {
            in_section(index, counts.artists, &found.artists, Section::Artists, Item::Artist)
        })
        .or_else(|| in_section(index, counts.tracks, &found.tracks, Section::Tracks, Item::Track))
        .or_else(|| {
            let composers = &found.composers;
            in_section(index, counts.composers, composers, Section::Composers, Item::Composer)
        })
        .or_else(|| in_section(index, counts.works, &found.works, Section::Works, Item::Work))
}

impl<H: DesktopServices + LibraryCalls + ImageCore> SearchResultsCard<H> {
    pub(super) fn new(
        card: WeakEntity<GpuiSearchCard<H>>,
        parts: Rc<SearchCardParts<H>>,
        cx: &mut Context<Self>,
    ) -> Self {
        clear_picks_while_shown(parts.actions.ui(), cx);
        let subscriptions = [
            cx.observe(&parts.projections, |_, _, cx| cx.notify()),
            cx.observe(parts.actions.ui(), |_, _, cx| cx.notify()),
            parts.actions.observe_hearts(cx, |_, cx| cx.notify()),
        ];
        let list = ListState::new(0, ListAlignment::Top, face::list_height());
        Self { card, parts, list, _subscriptions: subscriptions }
    }

    /// What pressing a result does.
    fn choose(&self, pick: impl Fn() -> SearchPick + 'static) -> WindowAction {
        let card = self.card.clone();
        Rc::new(move |window, cx| {
            // A released card has no result to open.
            drop(card.update(cx, |card, cx| card.pick(pick(), window, cx)));
        })
    }

    fn row(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let answer = self.answer(cx).and_then(|answer| {
            item(&answer.results, index).map(|item| (item, answer.query.clone()))
        });
        let Some((item, query)) = answer else {
            // The list asks for no row past the count it was given.
            return div().into_any_element();
        };
        let row = match item {
            Item::Heading(section) => self.heading(section, cx),
            Item::Album(album) => {
                let line = self
                    .parts
                    .actions
                    .strings()
                    .update(cx, |strings, _| album.artist_line.text(strings).to_string());
                let subtitle = match album.year {
                    Some(year) => format!("{line} ({year})"),
                    None => line,
                };
                let id = album.id.clone();
                self.library_row(
                    format!("search-album-{}", album.id),
                    album.cover,
                    album.title,
                    Some(subtitle),
                    self.choose(move || SearchPick::Album(id.clone())),
                    window,
                    cx,
                )
            }
            Item::Artist(artist) => {
                let id = artist.person_id.clone();
                self.library_row(
                    format!("search-artist-{}", artist.person_id),
                    artist.image,
                    artist.name,
                    None,
                    self.choose(move || SearchPick::Person(id.clone())),
                    window,
                    cx,
                )
            }
            Item::Track(track) => self.track_row(track, query, window, cx),
            Item::Composer(composer) => {
                let id = composer.person_id.clone();
                self.library_row(
                    format!("search-composer-{}", composer.person_id),
                    composer.image,
                    composer.name,
                    None,
                    self.choose(move || SearchPick::Person(id.clone())),
                    window,
                    cx,
                )
            }
            Item::Work(work) => {
                let id = work.work_id.clone();
                self.library_row(
                    format!("search-work-{}", work.work_id),
                    work.representative_cover,
                    work.title,
                    work.composer_names,
                    self.choose(move || SearchPick::Work(id.clone())),
                    window,
                    cx,
                )
            }
        };
        let row = div().w(face::row_width()).child(row);
        // The hairline between two rows.
        if index == 0 {
            row.into_any_element()
        } else {
            row.pt(ThemeSpace::HAIRLINE).into_any_element()
        }
    }

    fn answer<'a>(&self, cx: &'a Context<Self>) -> Option<&'a SearchResults> {
        self.parts.projections.read(cx).search()?.answer().flatten()
    }

    fn heading(&self, section: Section, cx: &mut Context<Self>) -> AnyElement {
        let actions = &self.parts.actions;
        let strings = actions.strings().read(cx);
        let title = match section {
            Section::Albums => text!(strings, Localizable, "Albums"),
            Section::Artists => text!(strings, Localizable, "Artists"),
            Section::Tracks => text!(strings, Localizable, "Tracks"),
            Section::Composers => text!(strings, Localizable, "Composers"),
            Section::Works => text!(strings, Localizable, "Works"),
        };
        let title: SharedString = title.into_owned().into();
        let theme = actions.theme().read(cx).theme();
        GpuiSearchSection(title).element(theme, cx).into_any_element()
    }

    /// An album's, a person's or a work's row, which Return presses too.
    fn library_row(
        &self,
        id: String,
        picture: Option<BridgeImageRef>,
        title: String,
        subtitle: Option<String>,
        choose: WindowAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = SharedString::from(id);
        let focus = kept_focus(ElementId::Name(id.clone()), window, cx);
        let row = GpuiLibraryRow {
            id: ElementId::Name(id),
            face: LibraryRowFace::Shown(LibraryRowShown {
                picture: LibraryRowPicture::Cover(picture),
                title: title.into(),
                subtitle: subtitle.map(Into::into),
                chip: None,
                action: LibraryRowAction::Opens(LibraryRowPress { perform: choose.clone(), focus }),
                selected: false,
                dropping: false,
            }),
            place: LibraryRowPlace::List,
        };
        let theme = self.parts.actions.theme().read(cx).theme();
        let images = &self.parts.images;
        let row = self.parts.actions.strings().clone().update(cx, |strings, cx| {
            row.load(ImageTurn::Visible, images, theme, strings, window, cx)
        });
        div()
            .on_action(move |_: &ConfirmControl, window, cx| {
                choose(window, cx);
                cx.stop_propagation();
            })
            .child(row)
            .into_any_element()
    }

    /// A track's row: a plain press opens it, Ctrl or Shift with a press picks it among the
    /// tracks found, and its menu and drag are a track list's.
    fn track_row(
        &self,
        track: BridgeTrackRow,
        query: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let actions = self.parts.actions.clone();
        let track_id = track.track.track_id.clone();
        let id = SharedString::from(format!("search-track-{track_id}"));
        let focus = kept_focus(ElementId::Name(id.clone()), window, cx);
        let rest = window.use_keyed_state((ElementId::Name(id.clone()), "rest"), cx, |_, _| {
            PointerRest::default()
        });
        let anchor = window
            .use_keyed_state((ElementId::Name(id.clone()), "anchor"), cx, |_, _| {
                AnchorBounds::default()
            })
            .read(cx)
            .clone();
        let hover = rest.read(cx).fills();
        let picked = actions.ui().read(cx).picked_tracks(cx).contains(&track_id);
        let rating = actions.shown_rating(&track_id, track.track.rating, cx);
        let theme = actions.theme().read(cx).theme();
        let images = &self.parts.images;
        let (name, row) = actions.strings().clone().update(cx, |strings, cx| {
            let listed = TrackRowListed {
                who: None,
                lift: TrackRowLift::Resting,
                bleed: false,
                remove: None,
            };
            let element_id = ElementId::Name(format!("{id}-row").into());
            let mut row =
                GpuiTrackRow::listed(element_id, &track.track, track.current, listed, strings);
            row.hover = hover;
            row.picked = picked;
            row.rating = rating;
            let name = row.spoken_name(strings);
            (name, row.load(ImageTurn::Visible, images, theme, strings, window, cx))
        });
        let list = BridgeTrackList::Search { query };
        let control = Control::new(ElementId::Name(id), name, &focus);
        let view = control
            .element(div().w_full().child(row), Role::Button, theme)
            .on_hover(move |over, _, cx| rest.update(cx, |rest, cx| rest.follow(*over, cx)));
        let view = actions.attach_picks(view, track_id.clone(), list.clone(), true, window, cx);
        let listing = TrackListing { list, play: None, removal: None };
        let (album, release) =
            (track.track.display.album_id.clone(), track.track.display.release_id.clone());
        let menu = ListedTrackRow::Listed { track: track.track, listing };
        let view = actions.attach_menu(view, menu, control.focus.clone(), anchor);
        let choose = self.choose(move || SearchPick::Track {
            album: album.clone(),
            release: release.clone(),
            track: track_id.clone(),
        });
        control.pressed_button(
            view,
            OnReturn::PressItself,
            move |window, cx| {
                // A press with Ctrl or Shift picks, which the row's own click did.
                let modifiers = window.modifiers();
                if !modifiers.control && !modifiers.shift {
                    choose(window, cx);
                }
            },
            cx,
        )
    }
}

impl<H: DesktopServices + LibraryCalls + ImageCore> Render for SearchResultsCard<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.actions.theme().read(cx).theme();
        let Some(found) =
            self.answer(cx).map(|answer| answer.results.found.then(|| item_count(&answer.results)))
        else {
            return div().into_any_element();
        };
        let Some(count) = found else {
            let strings = self.parts.actions.strings().read(cx);
            return face::search_card_no_matches(strings, theme, cx).into_any_element();
        };
        resize_run(&self.list, 0..self.list.item_count(), count);
        let rows = list(self.list.clone(), cx.processor(Self::row))
            .with_sizing_behavior(ListSizingBehavior::Infer)
            .w_full()
            .max_h(face::list_height());
        face::search_card_results(rows, theme).into_any_element()
    }
}
