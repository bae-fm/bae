use bae_gpui_bae_kit::{frame_checks, BridgeAlbumGridFrame, BridgeSortDirection};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use crate::grid_fixture::{album, grouping_budget, press_budget, Albums, GridFixture};
use crate::grid_motion_frame::{holds, in_both_windows};

/// Whether the row shows `first` before `second`.
fn leads(fixture: &mut GridFixture, first: &'static str, second: &'static str) -> bool {
    let mut left = |id| fixture.bounds(id).unwrap_or_else(|| panic!("no card {id}")).origin.x;
    left(first) < left(second)
}

/// The albums of `count` artists, five each, which the flat grid lists in the same order.
fn artists(count: usize) -> Albums {
    Albums::grouped(&vec![5; count])
}

/// The grid of `albums` in a window of `size`, scrolled far enough from its top and its end
/// that a change of its order or grouping can keep the card on top where it is.
async fn scrolled_to_the_middle(albums: Albums, size: (f32, f32)) -> GridFixture {
    let mut fixture = GridFixture::open_reading_around(albums).await;
    fixture.resize(size.0, size.1);
    fixture.scroll_to_the_middle();
    fixture
}

fn resort_budget() -> WorkBudget {
    WorkBudget::discrete("Sort the albums the other way up").allow_draws(
        7,
        "the sort's save, the new reads, the list's count and rows, core's places of the cards \
         the grid follows and the rows at the positions the card on top moves to",
    )
}

fn resort_with_a_detail_budget() -> WorkBudget {
    resort_budget().allow_draws(
        8,
        "a resort's seven draws, and the list's rows again for the open album's card, which the \
         new view is sent when it opens",
    )
}

/// The work limit of turning grouping on or off with a card down the list on
/// top.
fn regrouping_down_the_list() -> WorkBudget {
    grouping_budget().allow_draws(
        7,
        "a regroup's six draws, then core's place of the first card of the row that the card on \
         top lands in, which the grid follows next",
    )
}

/// Make the change that `ask` asks for within `budget`, with the grid's motions running. Gives
/// the frame before it and each frame of it: those drawn as core's answers arrive, and those of
/// any motion after them. Each frame of it scrolls inside its content and draws no card over
/// another.
fn change_list(
    fixture: &mut GridFixture,
    budget: WorkBudget,
    ask: impl FnOnce(&mut GridFixture),
) -> (BridgeAlbumGridFrame, Vec<BridgeAlbumGridFrame>) {
    fixture.allow_motion();
    let before = fixture.shown();
    let mut frames = Vec::new();
    fixture.within(budget, |fixture| {
        ask(fixture);
        frames = fixture.answer_reading_each(GridFixture::shown);
        frames.extend(fixture.motion());
    });
    holds(frame_checks::scroll_inside_content(&frames));
    holds(frame_checks::cards_in_own_rows(&frames));
    (before, frames)
}

/// Turn grouping by artist on or off, as [`change_list`] does. Each frame shows the old grid or
/// the new one.
fn regroup(
    fixture: &mut GridFixture,
    grouped: bool,
    budget: WorkBudget,
) -> (BridgeAlbumGridFrame, Vec<BridgeAlbumGridFrame>) {
    let (before, frames) = change_list(fixture, budget, |fixture| fixture.ask_to_group(grouped));
    let landed = frames.last().expect("a change has frames");
    holds(frame_checks::regroup_shows_one_grid(&frames, &before, landed));
    (before, frames)
}

/// Sort the albums in `direction`, as [`change_list`] does.
fn resort(
    fixture: &mut GridFixture,
    direction: BridgeSortDirection,
) -> (BridgeAlbumGridFrame, Vec<BridgeAlbumGridFrame>) {
    change_list(fixture, resort_budget(), |fixture| fixture.ask_to_sort(direction))
}

/// Each of `frames` shows the grid at its top.
#[track_caller]
fn stays_at_the_top(frames: &[BridgeAlbumGridFrame]) {
    let offsets: Vec<_> = frames.iter().map(|frame| frame.offset).collect();
    assert!(offsets.iter().all(|offset| *offset == 0.), "left the top for {offsets:?}");
}

/// Each of `frames` draws the album of the card `before` draws as `card` at the height it has
/// there. Grouping changes the card's name.
#[track_caller]
fn album_stays(frames: &[BridgeAlbumGridFrame], before: &BridgeAlbumGridFrame, card: &str) {
    let album = card.split_once("artist-").map_or(card, |(album, _)| album);
    let top = before.cards[card].rect.top;
    let moved = frames.iter().enumerate().filter_map(|(index, frame)| {
        let drawn = frame.cards.iter().find(|(name, _)| name.starts_with(album));
        let drawn = drawn.map(|(_, card)| card.rect.top);
        (drawn != Some(top)).then(|| format!("frame {index}: {album} at {drawn:?}, not {top}"))
    });
    holds(moved.collect());
}

async fn groups_at_the_top(size: (f32, f32)) {
    let mut fixture = GridFixture::open_reading_around(artists(6)).await;
    fixture.resize(size.0, size.1);
    let (flat, grouped) = ("album-card-album-1-", "album-card-album-1-artist-1");
    let top = fixture.top_of(flat);
    // The grid stays at its top, where the first group's heading comes above its cards.
    let (_, frames) = regroup(&mut fixture, true, grouping_budget());
    stays_at_the_top(&frames);
    assert!(fixture.top_of(grouped) > top);
    let (_, frames) = regroup(&mut fixture, false, grouping_budget());
    stays_at_the_top(&frames);
    assert_eq!(fixture.top_of(flat), top);
    fixture.finish();
}

/// Turn grouping by artist on or off, and check that the card on top keeps its height on screen.
fn regroups_keeping_the_card(fixture: &mut GridFixture, grouped: bool) {
    let (before, frames) = regroup(fixture, grouped, regrouping_down_the_list());
    album_stays(&frames, &before, fixture.top_card(&before));
}

async fn groups_in_the_middle(size: (f32, f32)) {
    let mut fixture = scrolled_to_the_middle(artists(18), size).await;
    regroups_keeping_the_card(&mut fixture, true);
    regroups_keeping_the_card(&mut fixture, false);
    fixture.finish();
}

async fn groups_in_the_middle_with_a_detail_open(size: (f32, f32)) {
    let mut fixture = scrolled_to_the_middle(artists(18), size).await;
    let opened = fixture.rows()[0][0];
    fixture.click(opened);
    let budget = grouping_budget().allow_draws(
        9,
        "a regroup's six draws, then core's place of the first card of the row that the card on \
         top lands in, which the grid follows next, the open detail's row at its new place, and \
         the list's rows for the open album's card",
    );
    let (before, frames) = regroup(&mut fixture, true, budget);
    album_stays(&frames, &before, fixture.top_card(&before));
    holds(frame_checks::detail_stays(&frames, &before, frames.last().expect("frames")));
    fixture.finish();
}

/// Reverse the sort of thirty albums, which the grid shows from album 1 on, and check that it
/// stays at its top and shows album 30 where album 1 was.
fn resorts_at_the_top(fixture: &mut GridFixture) {
    let top = fixture.top_of("album-card-album-1-");
    let (_, frames) = resort(fixture, BridgeSortDirection::Ascending);
    stays_at_the_top(&frames);
    assert_eq!(fixture.top_of("album-card-album-30-"), top);
    assert!(leads(fixture, "album-card-album-30-", "album-card-album-29-"));
}

async fn sorts_at_the_top(size: (f32, f32)) {
    let mut fixture = GridFixture::open_reading_around(Albums::flat(30)).await;
    fixture.resize(size.0, size.1);
    let top = fixture.top_of("album-card-album-1-");
    resorts_at_the_top(&mut fixture);
    let (_, frames) = resort(&mut fixture, BridgeSortDirection::Descending);
    stays_at_the_top(&frames);
    assert_eq!(fixture.top_of("album-card-album-1-"), top);
    assert!(leads(&mut fixture, "album-card-album-1-", "album-card-album-2-"));
    fixture.finish();
}

#[gpui::test]
async fn sorting_at_the_top_after_scrolling_back(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.scroll(700.);
    fixture.scroll(-700.);
    resorts_at_the_top(&mut fixture);
    fixture.finish();
}

/// Sort the albums in `direction`, and check that the card on top keeps its height on screen
/// and that the card after it in its row now comes before it.
fn resorts_keeping_the_card(fixture: &mut GridFixture, direction: BridgeSortDirection) {
    let row = fixture.rows().swap_remove(0);
    let (top, next) = (row[0], row[1]);
    let (before, frames) = resort(fixture, direction);
    holds(frame_checks::held_card_stays(&frames, top, &before, &before));
    assert!(leads(fixture, next, top));
}

async fn sorts_in_the_middle(size: (f32, f32)) {
    // 89, the place of the last album, is prime, so a card that starts a row does not start one
    // in the reversed order, and the card after it stays in its row.
    let mut fixture = scrolled_to_the_middle(Albums::flat(90), size).await;
    resorts_keeping_the_card(&mut fixture, BridgeSortDirection::Ascending);
    resorts_keeping_the_card(&mut fixture, BridgeSortDirection::Descending);
    fixture.finish();
}

async fn sorts_in_the_middle_with_a_detail_open(size: (f32, f32)) {
    let mut fixture = scrolled_to_the_middle(Albums::flat(90), size).await;
    let row = fixture.rows().swap_remove(0);
    let (top, next) = (row[0], row[1]);
    fixture.click(top);
    let (before, frames) = change_list(&mut fixture, resort_with_a_detail_budget(), |fixture| {
        fixture.ask_to_sort(BridgeSortDirection::Ascending);
    });
    holds(frame_checks::held_card_stays(&frames, top, &before, &before));
    holds(frame_checks::detail_stays(&frames, &before, &before));
    assert!(leads(&mut fixture, next, top));
    // A click on a card two rows below the one on top has the grid keep that card instead.
    fixture.reduce_motion();
    fixture.click(top);
    let lower = fixture.rows()[2][0];
    fixture.click(lower);
    let (before, frames) = change_list(&mut fixture, resort_with_a_detail_budget(), |fixture| {
        fixture.ask_to_sort(BridgeSortDirection::Descending);
    });
    holds(frame_checks::held_card_stays(&frames, lower, &before, &before));
    fixture.finish();
}

in_both_windows! {
    grouping_at_the_top: groups_at_the_top();
    grouping_in_the_middle: groups_in_the_middle();
    grouping_in_the_middle_with_a_detail_open: groups_in_the_middle_with_a_detail_open();
    sorting_at_the_top: sorts_at_the_top();
    sorting_in_the_middle: sorts_in_the_middle();
    sorting_in_the_middle_with_a_detail_open: sorts_in_the_middle_with_a_detail_open();
}

/// Three albums arrive ahead of the first while the grid is at its top with that album open:
/// the grid stays at its top and shows the new albums, and the open album's row moves down.
#[gpui::test]
async fn albums_arriving_at_the_top_show_first(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.click("album-card-album-1-");
    let top = fixture.top_of("album-card-album-1-");
    let mut added = Albums::flat(30);
    added.flat.splice(0..0, (31..=33).map(|number| album(number, "Mara Quill")));
    let budget = WorkBudget::discrete("Three albums arrive").allow_draws(
        3,
        "the list's new rows, core's places of the cards the grid follows and the open detail \
         under its card's new place",
    );
    fixture.within(budget, |fixture| fixture.change(added));
    assert_eq!(fixture.top_of("album-card-album-31-"), top);
    assert!(fixture.top_of("album-card-album-1-") > top);
    assert_eq!(fixture.open_album().as_deref(), Some("album-1"));
    fixture.finish();
}

/// A new artist's group arrives above the card clicked in the second group while the grid is at
/// its top: the grid stays there, and follows no card.
#[gpui::test]
async fn the_top_follows_no_card_past_a_new_group(_cx: &mut TestAppContext) {
    const FIRST: &str = "album-card-album-1-artist-1";
    const CLICKED: &str = "album-card-album-2-artist-2";
    let mut fixture = GridFixture::open(Albums::grouped(&[1, 30])).await;
    // Tall enough to show the clicked card under the new group.
    fixture.resize_height(1150.);
    fixture.group_by_artist();
    let top = fixture.top_of(FIRST);
    fixture.click(CLICKED);
    let clicked = fixture.top_of(CLICKED);
    let mut added = Albums::grouped(&[1, 30]);
    let arrived: Vec<_> = (32..=34).map(|number| album(number, "artist-3")).collect();
    added.flat.splice(1..1, arrived.clone());
    added.groups.insert(1, ("artist-3".into(), arrived));

    fixture.change(added);

    assert_eq!(fixture.scroll_place().0, 0.);
    assert_eq!(fixture.top_of(FIRST), top);
    assert!(fixture.top_of(CLICKED) > clicked);
    fixture.finish();
}

#[gpui::test]
async fn sorting_at_the_top_with_a_detail_open(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    let first = "album-card-album-1-";
    fixture.click(first);
    let under = fixture.top_of("test-detail-album-1") - fixture.top_of(first);
    assert_eq!(fixture.scroll_place().0, 0.);
    resorts_at_the_top(&mut fixture);
    assert_eq!(fixture.scroll_place().0, 0.);
    assert_eq!(fixture.open_album().as_deref(), Some("album-1"));
    // The open album, now the last, keeps its detail under its card.
    fixture.scroll(10_000.);
    assert_eq!(fixture.top_of("test-detail-album-1") - fixture.top_of(first), under);
    fixture.finish();
}

#[gpui::test]
async fn grouping_when_the_place_read_fails(_cx: &mut TestAppContext) {
    // Six artists' albums, which the flat and the grouped list give in the same order, so the
    // card on top has the same position in both.
    let mut fixture = GridFixture::open(artists(6)).await;
    fixture.scroll(400.);
    let (flat, grouped) = ("album-card-album-4-", "album-card-album-4-artist-1");
    // Only the reads that grouping makes fail, so the alert says why grouping's read failed.
    fixture.fail_new_places("album-4");
    assert_eq!(fixture.bounds("alert-answer-0"), None);
    let asked = fixture.line.calls().len();
    let budget = grouping_budget().allow_draws(
        7,
        "a regroup's six draws, then the alert that says why core couldn't place the card",
    );
    let top = fixture.top_of(flat);
    let (before, frames) = regroup(&mut fixture, true, budget);
    album_stays(&frames, &before, flat);
    assert_eq!(fixture.top_of(grouped), top);
    let asked_for_the_card = fixture.line.calls()[asked..].iter().any(|call| {
        call.name == "subscribe_album_place"
            && call.arguments.contains("group_by_artist: true")
            && call.arguments.contains("\"album-4\"")
    });
    assert!(asked_for_the_card, "{:?}", &fixture.line.calls()[asked..]);
    // The alert keeps its last two words on one line with a non-breaking space.
    let words: Vec<_> =
        fixture.window.painted_words().iter().map(|word| word.replace('\u{a0}', " ")).collect();
    let why = "The list fixture can't place this card";
    assert!(words.iter().any(|word| word.contains(why)), "{words:?}");
    fixture.within(press_budget("Press the alert's OK"), |fixture| {
        fixture.click("alert-answer-0");
    });
    assert_eq!(fixture.bounds("alert-answer-0"), None);
    assert_eq!(fixture.top_of(grouped), top);
    fixture.finish();
}
