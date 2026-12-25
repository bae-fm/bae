//! Searching the library from the title bar's field, in the app's main window over a fake
//! library, and the library behind those tests.

mod edit_menu_clipboard_tests;
mod search_card_tests;
mod search_interaction_tests;

use std::{sync::Arc, time::Duration};

use bae_gpui_app_host::{
    people_fixtures::{add_person, work_pages, work_summary, WORK},
    FakeApp,
};
use bae_gpui_bae_kit::{
    BridgeAlbumDetailRequest, BridgeAlbumSearchResult, BridgeArtistSummary, BridgeComposerSummary,
    BridgeCountLabel, BridgeDurationClock, BridgeListedTrack, BridgeSearchResults,
    BridgeTrackDisplay, BridgeTrackRating, BridgeTrackRow, BridgeWorkSummary,
};
use bae_gpui_bae_kit_services::LibrarySessionHandle;
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_fake_core::{FakeLibrary, FakePeopleFixtures};
use gpui::{Bounds, Pixels, Point};

use super::app_stage::{self, click, redraw, times_painted};
use crate::{
    album_page::stage::{page, tracks},
    grid_fixture::credits,
};

const ARTIST: &str = "Guest One";
const COMPOSER: &str = "Composer One";

/// The app's main window over a library of forty albums, with an artist, a composer and a
/// work to search for.
async fn open(script: impl FnOnce(&mut FakeLibrary)) -> FakeApp {
    open_in("en-US", script).await
}

/// [`open`] on a computer whose language is `language`.
async fn open_in(language: &'static str, script: impl FnOnce(&mut FakeLibrary)) -> FakeApp {
    app_stage::open_in(language, |library| {
        let mut people = FakePeopleFixtures { works: Some(work_pages()), ..Default::default() };
        add_person(&mut people, "guest", ARTIST, Vec::new(), Vec::new());
        add_person(&mut people, "composer", COMPOSER, Vec::new(), Vec::new());
        library.people = Arc::new(people);
        script(library);
    })
    .await
}

fn album(number: usize) -> BridgeAlbumSearchResult {
    BridgeAlbumSearchResult {
        id: format!("album-{number}"),
        title: format!("Album {number}"),
        year: Some(1990),
        artist_line: credits(&["Mara Quill"]),
        cover: None,
    }
}

/// Track `number` of album `album`, as the album's page lists it.
fn track(album: usize, number: usize) -> BridgeTrackRow {
    let track = BridgeListedTrack {
        track_id: format!("track-{album}-1-{number}"),
        display: BridgeTrackDisplay {
            title: format!("Album {album} Track 1-{number:02}"),
            artist_line: Some(credits(&["Mara Quill"])),
            album_id: format!("album-{album}"),
            release_id: format!("release-{album}"),
            album_title: format!("Album {album}"),
            cover_image: None,
        },
        duration_clock: BridgeDurationClock {
            negative: false,
            hours: None,
            minutes: 3,
            seconds: 0,
        },
        duration_ms: 180_000,
        rating: BridgeTrackRating::Hidden,
    };
    BridgeTrackRow { track, current: None }
}

fn count_of(key: &str) -> BridgeCountLabel {
    BridgeCountLabel { key: key.into(), count: 1 }
}

fn artist() -> BridgeArtistSummary {
    BridgeArtistSummary {
        person_id: "guest".into(),
        name: ARTIST.into(),
        count_line: count_of("core.library.album_count"),
        image: None,
    }
}

fn composer() -> BridgeComposerSummary {
    BridgeComposerSummary {
        person_id: "composer".into(),
        name: COMPOSER.into(),
        count_line: count_of("core.library.work_count"),
        image: None,
    }
}

fn work() -> BridgeWorkSummary {
    work_summary("work-0", WORK)
}

/// What a search found, each section as long as its rows.
#[derive(Default)]
struct Found {
    albums: Vec<BridgeAlbumSearchResult>,
    artists: Vec<BridgeArtistSummary>,
    tracks: Vec<BridgeTrackRow>,
    composers: Vec<BridgeComposerSummary>,
    works: Vec<BridgeWorkSummary>,
}

impl Found {
    fn results(self) -> BridgeSearchResults {
        let Self { albums, artists, tracks, composers, works } = self;
        let mut results = BridgeSearchResults::default();
        let counts = &mut results.section_counts;
        counts.albums = albums.len() as u64;
        counts.artists = artists.len() as u64;
        counts.tracks = tracks.len() as u64;
        counts.composers = composers.len() as u64;
        counts.works = works.len() as u64;
        results.found = *counts != Default::default();
        BridgeSearchResults { albums, artists, tracks, composers, works, ..results }
    }
}

/// Where the search field takes text, found by its role, as its name follows the language.
fn field_bounds(app: &mut FakeApp) -> Bounds<Pixels> {
    let mut painted = app.window.painted_elements().into_iter();
    painted.find(|(role, ..)| *role == Role::Field).expect("a search field").2
}

/// Clicks the search field, and returns where it was clicked.
fn focus_field(app: &mut FakeApp) -> Point<Pixels> {
    let field = field_bounds(app).center();
    app.counted(bae_gpui_work_budgets::focus_search_by_click(), |app| {
        click(&mut app.window, field)
    });
    field
}

/// Whether the search field has the keys.
fn field_has_keys(app: &mut FakeApp) -> bool {
    app.window.activate_accessibility();
    redraw(app);
    // No element has the keys until the person gives them to one. The window has one search
    // input, and its name follows the language.
    app.window.node_with_keys().is_some_and(|node| node["aria"]["role"] == "SearchInput")
}

/// Types `typed` into the field that has the keys, waits for the typing to pause, and has core
/// answer `query`, the search's `revision`th.
fn type_and_answer(
    app: &mut FakeApp,
    typed: &str,
    query: &str,
    revision: u64,
    results: BridgeSearchResults,
) {
    app.window.type_text(typed);
    pause_typing(app);
    app.host.opened_library().search().answer(query, revision, results);
}

fn pause_typing(app: &mut FakeApp) {
    app.cx.executor().advance_clock(Duration::from_millis(300));
    app.cx.run_until_parked();
}

/// Searches for `query` from the field, which the card answers with `results`.
fn search(app: &mut FakeApp, query: &str, results: BridgeSearchResults) {
    focus_field(app);
    app.counted(bae_gpui_work_budgets::search_typed(query.len()), |app| {
        type_and_answer(app, query, query, 1, results)
    });
    assert_eq!(searches(app), [query]);
}

/// The queries the app asked core for.
fn searches(app: &FakeApp) -> Vec<String> {
    app.host.line.arguments("subscribe_library_search.set_query")
}

/// Whether the window draws the control `id`.
fn draws(app: &mut FakeApp, id: &'static str) -> bool {
    app.window.visual.debug_bounds(id).is_some()
}

/// Where the middle of the control `id` is.
fn middle(app: &mut FakeApp, id: &'static str) -> Point<Pixels> {
    app.window
        .visual
        .debug_bounds(id)
        .unwrap_or_else(|| panic!("the window draws no {id}"))
        .center()
}

/// Has core answer the reads of the page of album `number`, which has four tracks, or sixty
/// where it opens at `track`.
fn answer_album_page(app: &mut FakeApp, number: usize, at_track: Option<usize>) {
    app.cx.run_until_parked();
    let release = format!("release-{number}");
    let request = BridgeAlbumDetailRequest {
        album_id: format!("album-{number}"),
        chosen_release_id: at_track.map(|_| release.clone()),
        track_id: at_track.map(|track| format!("track-{number}-1-{track}")),
    };
    let mut detail = page(number, &[&release], &release);
    if let Some(track) = at_track {
        // Long enough that the track is below the window until the grid scrolls to it, in the
        // two columns of thirty that core splits sixty tracks into.
        detail.track_list = tracks(number, 1, 60);
        let index = track - 1;
        detail.track_list.revealed_place = Some(bae_gpui_bae_kit::BridgeRevealedTrackPlace {
            item_index: index as u32,
            group: 0,
            column: (index / 30) as u32,
            row: (index % 30) as u32,
        });
    }
    let handle = app.host.opened_library();
    let reads = handle.album_page_reads();
    reads.answer_head(request.album_id.clone(), Some(detail.head.clone()));
    reads.answer_release(request.clone(), Some(detail.release.clone()));
    reads.answer_choices_and_tracks(&request, Some(&detail));
}

/// Whether the grid draws the album `title` with its detail open: the title stands on the
/// album's card and in the detail beside its cover.
fn shows_open_album(app: &mut FakeApp, title: &str) -> bool {
    times_painted(app, title) == 2 && draws(app, "album-panel-cover")
}

/// The text in the search field.
fn field_text(app: &mut FakeApp) -> String {
    redraw(app);
    let mut painted = app.window.painted_semantics().into_iter();
    // The field is the window's one text input, and its name follows the language.
    let field = painted.find(|(said, _)| said.native == "TextInput");
    field.expect("the title bar draws the search field").0.value.expect("a field says its text")
}

/// The card is gone, its field is empty, and the keys have left the field: typing asks core
/// for nothing more.
fn expect_dismissed_search(app: &mut FakeApp, query: &str, row: &'static str) {
    assert!(!draws(app, row), "the card is gone");
    assert_eq!(field_text(app), "");
    app.window.type_text("x");
    pause_typing(app);
    app.settle().unwrap();
    assert_eq!(searches(app), [query]);
}
