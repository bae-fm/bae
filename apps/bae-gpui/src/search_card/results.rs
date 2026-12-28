//! The list of what the search found, a view for each query whose answer the card shows.

use std::{collections::HashMap, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, PressingText},
    text,
    theme::ThemeSpace,
    BridgeAlbumSearchResult, BridgeArtistSummary, BridgeComposerSummary, BridgeImageRef,
    BridgePictureTurn, BridgeSearchResults, BridgeTrackRow, BridgeWorkSummary,
};
use bae_gpui_bae_kit_services::{ImageCore, LibraryCalls};
use bae_gpui_bae_kit_store::SearchResults;
use bae_gpui_bae_kit_views::{
    focus::{kept_focus, ConfirmControl},
    resize_run,
    view_work_counter::ViewWorkCounter,
    WindowAction,
};
use bae_gpui_components::GpuiSearchSection;
use bae_gpui_library_kit::{
    clear_picks_while_shown, listed_track_item, GpuiLibraryRow, LibraryRowAction, LibraryRowFace,
    LibraryRowPicture, LibraryRowPlace, LibraryRowPress, LibraryRowShown,
};
use bae_gpui_services::desktop_services::DesktopServices;
use gpui::{
    div, list, AnyElement, AppContext, Context, ElementId, Entity, InteractiveElement, IntoElement,
    ListAlignment, ListSizingBehavior, ListState, ParentElement, Render, SharedString, Styled,
    WeakEntity, Window,
};

use super::{
    face, pressing, track_row::SearchTrackRow, GpuiSearchCard, SearchCardParts, SearchPick,
};

/// The card's face around the rows of the answer the store has.
pub(super) struct SearchResultsCard<H: DesktopServices + LibraryCalls + ImageCore> {
    card: WeakEntity<GpuiSearchCard<H>>,
    parts: Rc<SearchCardParts<H>>,
    list: ListState,
    /// The view of each track found, by the track's id.
    tracks: HashMap<String, Entity<SearchTrackRow<H>>>,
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
        let list = ListState::new(0, ListAlignment::Top, face::list_height());
        let mut results = Self { card, parts, list, tracks: HashMap::new() };
        results.follow_answer(cx);
        results
    }

    /// Draw what the query's read answered, keeping the views of the tracks it still finds.
    pub(super) fn follow_answer(&mut self, cx: &mut Context<Self>) {
        let answer = self.answer(cx).expect("the card shows results while it has an answer");
        let (query, found) = (answer.query.clone(), answer.results.tracks.clone());
        let mut kept = std::mem::take(&mut self.tracks);
        for row in found {
            let id = row.track.track_id.clone();
            let view = match kept.remove(&id) {
                Some(view) => {
                    view.update(cx, |view, cx| view.show(&row, cx));
                    view
                }
                None => {
                    let (card, query) = (self.card.clone(), query.clone());
                    cx.new(|cx| SearchTrackRow::new(card, &self.parts, query, row, cx))
                }
            };
            self.tracks.insert(id, view);
        }
        cx.notify();
    }

    /// What pressing a result does.
    fn choose(&self, pick: impl Fn() -> SearchPick + 'static) -> WindowAction {
        pressing(self.card.clone(), pick)
    }

    fn row(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let answer = self.answer(cx).expect("the card shows results while it has an answer");
        let item = item(&answer.results, index).expect("the list asks for no row past its count");
        let row = match item {
            Item::Heading(section) => self.heading(section, cx),
            Item::Album(album) => {
                let subtitle = self.parts.actions.strings().update(cx, |strings, _| {
                    let line = album.artist_line.text(strings).to_string();
                    match album.year {
                        Some(year) => text!(
                            strings,
                            Core,
                            "ui.search.album_artists_year",
                            line,
                            PressingText::year(year, strings)
                        )
                        .into_owned(),
                        None => line,
                    }
                });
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
            Item::Track(track) => listed_track_item(&self.tracks[&track.track.track_id]),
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
                not_in_library: false,
            }),
            place: LibraryRowPlace::List,
        };
        let theme = self.parts.actions.theme().read(cx).theme();
        let images = &self.parts.images;
        let row = self.parts.actions.strings().clone().update(cx, |strings, cx| {
            row.load(BridgePictureTurn::Visible, images, theme, strings, window, cx)
        });
        div()
            .on_action(move |_: &ConfirmControl, window, cx| {
                choose(window, cx);
                cx.stop_propagation();
            })
            .child(row)
            .into_any_element()
    }
}

impl<H: DesktopServices + LibraryCalls + ImageCore> Render for SearchResultsCard<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.actions.theme().read(cx).theme();
        let answer = self.answer(cx).expect("the card shows results while it has an answer");
        let Some(count) = answer.results.found.then(|| item_count(&answer.results)) else {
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
