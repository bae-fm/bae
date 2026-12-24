use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use crate::grid_fixture::{album, grouping_budget, press_budget, Albums, GridFixture};

/// Album 7 starts a row in three columns, and another order puts it in a row
/// further down.
const TOP: &str = "album-card-album-7-";
/// The album listed after [`TOP`]'s, and before it once the order is reversed.
/// The two are in one row either way.
const NEXT: &str = "album-card-album-8-";

/// Whether the row shows `first` before `second`.
fn leads(fixture: &mut GridFixture, first: &'static str, second: &'static str) -> bool {
    let mut left = |id| fixture.bounds(id).unwrap_or_else(|| panic!("no card {id}")).origin.x;
    left(first) < left(second)
}

/// Six artists' albums, which the flat grid lists in the same order.
fn six_artists() -> Albums {
    Albums::grouped(&[5; 6])
}

fn resort_budget() -> WorkBudget {
    WorkBudget::discrete("Sort the albums the other way up").allow_draws(
        7,
        "the sort's save, the new reads, the list's count and rows, core's places of the cards \
         the grid follows and the rows at the positions the card on top moves to",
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

/// Turn grouping by artist on or off within `budget`, and check that the card on
/// top, which is `before` until then and `after` from then on, keeps its height
/// on screen.
fn regroup(
    fixture: &mut GridFixture,
    grouped: bool,
    before: &'static str,
    after: &'static str,
    budget: WorkBudget,
) {
    let top = fixture.top_of(before);
    fixture.within(budget, |fixture| fixture.group_by_artist(grouped));
    assert_eq!(fixture.top_of(after), top);
}

#[gpui::test]
async fn grouping_at_the_top(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(six_artists()).await;
    let (flat, grouped) = ("album-card-album-1-", "album-card-album-1-artist-1");
    let top = fixture.top_of(flat);
    // The grid stays at its top, where the first group's heading comes above its cards.
    fixture.within(grouping_budget(), |fixture| fixture.group_by_artist(true));
    assert!(fixture.top_of(grouped) > top);
    fixture.within(grouping_budget(), |fixture| fixture.group_by_artist(false));
    assert_eq!(fixture.top_of(flat), top);
    fixture.finish();
}

#[gpui::test]
async fn grouping_in_the_middle(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(six_artists()).await;
    fixture.scroll(700.);
    let budget = regrouping_down_the_list();
    regroup(&mut fixture, true, TOP, "album-card-album-7-artist-2", budget);
    // Grouped, album 7's row starts with album 6, which the grid then keeps.
    let (grouped, flat) = ("album-card-album-6-artist-2", "album-card-album-6-");
    regroup(&mut fixture, false, grouped, flat, regrouping_down_the_list());
    fixture.finish();
}

#[gpui::test]
async fn grouping_in_the_middle_with_a_detail_open(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(six_artists()).await;
    fixture.scroll(700.);
    fixture.click(TOP);
    let under = fixture.top_of("test-detail-album-7") - fixture.top_of(TOP);
    let grouped = "album-card-album-7-artist-2";
    let budget = grouping_budget().allow_draws(
        9,
        "a regroup's six draws, then core's place of the first card of the row that the card on \
         top lands in, which the grid follows next, the open detail's row at its new place, and \
         the list's rows for the open album's card",
    );
    regroup(&mut fixture, true, TOP, grouped, budget);
    assert_eq!(fixture.top_of("test-detail-album-7") - fixture.top_of(grouped), under);
    fixture.finish();
}

/// Reverse the sort of thirty albums, which the grid shows from album 1 on, and check that it
/// stays at its top and shows album 30 where album 1 was.
fn resorts_at_the_top(fixture: &mut GridFixture) {
    let top = fixture.top_of("album-card-album-1-");
    fixture.within(resort_budget(), |fixture| fixture.reverse_sort());
    assert_eq!(fixture.top_of("album-card-album-30-"), top);
    assert!(leads(fixture, "album-card-album-30-", "album-card-album-29-"));
}

#[gpui::test]
async fn sorting_at_the_top(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    resorts_at_the_top(&mut fixture);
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

#[gpui::test]
async fn sorting_in_the_middle(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.scroll(700.);
    let before = fixture.top_of(TOP);
    assert!(leads(&mut fixture, TOP, NEXT));
    fixture.within(resort_budget(), |fixture| fixture.reverse_sort());
    assert!(leads(&mut fixture, NEXT, TOP));
    assert_eq!(fixture.top_of(TOP), before);
    fixture.finish();
}

#[gpui::test]
async fn sorting_in_the_middle_with_a_detail_open(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.scroll(700.);
    fixture.click(TOP);
    let before = fixture.top_of(TOP);
    let under = fixture.top_of("test-detail-album-7") - before;
    assert!(leads(&mut fixture, TOP, NEXT));
    let budget = resort_budget().allow_draws(
        8,
        "a resort's seven draws, and the list's rows again for the open album's card, which the \
         new view is sent when it opens",
    );
    fixture.within(budget, |fixture| fixture.reverse_sort());
    assert!(leads(&mut fixture, NEXT, TOP));
    assert_eq!(fixture.top_of(TOP), before);
    assert_eq!(fixture.top_of("test-detail-album-7") - before, under);
    fixture.finish();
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
    let mut fixture = GridFixture::open(six_artists()).await;
    fixture.scroll(400.);
    let (flat, grouped) = ("album-card-album-4-", "album-card-album-4-artist-1");
    // Only the reads that grouping makes fail, so the alert says why grouping's read failed.
    fixture.fail_new_places("album-4");
    assert_eq!(fixture.bounds("alert-answer-0"), None);
    let top = fixture.top_of(flat);
    let asked = fixture.line.calls().len();
    let budget = grouping_budget().allow_draws(
        7,
        "a regroup's six draws, then the alert that says why core couldn't place the card",
    );
    fixture.within(budget, |fixture| fixture.group_by_artist(true));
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
