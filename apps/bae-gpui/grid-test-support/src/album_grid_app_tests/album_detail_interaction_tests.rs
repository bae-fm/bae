use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, TestAppContext};

use crate::grid_fixture::{
    album, opening_budget, press_budget, Albums, GridFixture, DETAIL_HEIGHT, WIDTH,
};

/// The space between a card and the detail under it.
const DETAIL_GAP: f32 = 16.;

/// Check that the detail stands under the card `card`.
fn assert_detail_under(fixture: &mut GridFixture, card: &'static str) {
    let card = fixture.bounds(card).expect("the card is in view");
    let detail = fixture.bounds("album-detail").expect("a detail shows");
    // GPUI puts each edge on a whole point, so they can round apart by one.
    let apart = detail.origin.y - card.bottom() - px(DETAIL_GAP);
    assert!(apart.abs() <= px(1.), "the detail is {apart} off its place under the card");
    assert_eq!(detail.size.height, px(DETAIL_HEIGHT));
}

#[gpui::test]
async fn an_album_of_the_next_row_moves_the_detail(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(8)).await;
    fixture.click("album-card-album-1-");
    assert_detail_under(&mut fixture, "album-card-album-1-");
    // Far enough that the detail above can go and the card still stay put.
    fixture.scroll(10_000.);
    let before = fixture.bounds("album-card-album-4-").expect("album 4 is in view");
    let switch = opening_budget("Press a card of the next row");
    fixture.within(switch, |fixture| fixture.click("album-card-album-4-"));
    assert_eq!(fixture.open_album(), Some("album-4".into()));
    assert_eq!(fixture.bounds("album-card-album-4-"), Some(before));
    assert_detail_under(&mut fixture, "album-card-album-4-");
    fixture.finish();
}

#[gpui::test]
async fn a_detail_takes_its_row_once_it_has_read_its_album(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.hold_details();
    let next_row = fixture.bounds("album-card-album-4-").expect("album 4 is in view").origin.y;
    fixture.click("album-card-album-1-");
    assert_eq!(fixture.bounds("album-detail"), None);
    assert_eq!(fixture.bounds("album-card-album-4-").map(|card| card.origin.y), Some(next_row));
    let read = WorkBudget::discrete("A detail reads its album");
    fixture.within(read, |fixture| fixture.read_detail("album-1"));
    assert_detail_under(&mut fixture, "album-card-album-1-");
    fixture.finish();
}

#[gpui::test]
async fn the_detail_open_before_stays_until_the_next_has_read(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.click("album-card-album-1-");
    fixture.hold_details();
    fixture.within(opening_budget("Press the card beside"), |fixture| {
        fixture.click("album-card-album-2-");
    });
    assert!(fixture.bounds("test-detail-album-1").is_some());
    assert_detail_under(&mut fixture, "album-card-album-1-");
    let read = WorkBudget::discrete("A detail replaces the one in its row");
    fixture.within(read, |fixture| fixture.read_detail("album-2"));
    assert_eq!(fixture.bounds("test-detail-album-1"), None);
    assert!(fixture.bounds("test-detail-album-2").is_some());
    fixture.finish();
}

#[gpui::test]
async fn pressing_the_open_card_closes_its_detail(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    let next_row = fixture.bounds("album-card-album-4-").expect("album 4 is in view").origin.y;
    fixture.click("album-card-album-1-");
    fixture.within(press_budget("Press the open card"), |fixture| {
        fixture.click("album-card-album-1-");
    });
    assert_eq!(fixture.open_album(), None);
    assert_eq!(fixture.bounds("album-detail"), None);
    assert_eq!(fixture.bounds("album-card-album-4-").map(|card| card.origin.y), Some(next_row));
    fixture.finish();
}

/// A detail on top stays on top when the albums are listed in another order,
/// and the grid follows it to its card's new place.
#[gpui::test]
async fn a_detail_on_top_follows_its_album(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.click("album-card-album-1-");
    let top = fixture.bounds("album-detail").expect("a detail shows").origin.y;
    fixture.scroll(f32::from(top) + 20.);
    let before = fixture.bounds("album-detail").expect("the detail is on top").origin.y;
    // Into the middle of the list, so that the grid can scroll the detail to
    // where it stood.
    let mut moved = Albums::flat(30);
    let first = moved.flat.remove(0);
    moved.flat.insert(15, first);
    fixture.change(moved);
    assert_eq!(fixture.bounds("album-detail").map(|detail| detail.origin.y), Some(before));
    assert!(fixture.bounds("test-detail-album-1").is_some());
    fixture.finish();
}

/// The detail on top stays where it stands when the columns under it change.
#[gpui::test]
async fn a_detail_on_top_stays_there_as_the_columns_change(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.click("album-card-album-1-");
    let top = fixture.bounds("album-detail").expect("a detail shows").origin.y;
    fixture.scroll(f32::from(top) + 20.);
    let before = fixture.bounds("album-detail").expect("the detail is on top").origin.y;
    fixture.change_columns(560.);
    assert_eq!(fixture.bounds("album-detail").map(|detail| detail.origin.y), Some(before));
    fixture.finish();
}

/// An album added before the open one moves its card to the next row. The grid
/// keeps the detail under that card, whichever of the list and core's place of
/// the card answers the write first.
#[gpui::test]
async fn a_detail_stays_under_its_card_as_an_album_comes_before(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(8)).await;
    // Tall enough to show the detail under the second row.
    fixture.window.resize(size(px(WIDTH), px(900.)));
    fixture.settle();
    fixture.click("album-card-album-3-");
    // The first album is then the one the grid keeps on top, and it stays.
    fixture.scroll(10.);
    let mut added = Albums::flat(8);
    added.flat.insert(1, album(9, "Mara Quill"));
    fixture.change_by_steps(added, |fixture| {
        assert_detail_under(fixture, "album-card-album-3-");
    });
    fixture.finish();
}

/// A detail on top whose album moves far down the list keeps its old rows
/// around it until the rows at the album's new place have loaded.
#[gpui::test]
async fn a_detail_moves_with_its_rows(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(60)).await;
    fixture.click("album-card-album-1-");
    let top = fixture.bounds("album-detail").expect("a detail shows").origin.y;
    fixture.scroll(f32::from(top) + 20.);
    let detail = fixture.bounds("album-detail").expect("the detail is on top");
    let below = fixture.bounds("album-card-album-4-").expect("album 4 is in view");
    let scrolls = fixture.offsets.borrow().len();
    let mut moved = Albums::flat(60);
    let first = moved.flat.remove(0);
    moved.flat.insert(45, first);
    // Album 1 is then first in its row, above the one album 49 starts.
    fixture.change_by_steps(moved, |fixture| {
        assert_eq!(fixture.bounds("album-detail"), Some(detail));
        let kept = fixture.bounds("album-card-album-4-") == Some(below)
            && fixture.offsets.borrow().len() == scrolls;
        let followed = fixture.bounds("album-card-album-49-") == Some(below);
        assert!(kept || followed, "the detail has neither its old rows nor its new ones");
    });
    assert_eq!(fixture.bounds("album-card-album-49-"), Some(below));
    fixture.finish();
}

/// The detail of the album open before stays while the next one reads. When
/// core can't place its card, it goes, and the grid keeps that card where it
/// is.
#[gpui::test]
async fn a_detail_that_cant_be_placed_leaves_the_grid_on_its_card(_cx: &mut TestAppContext) {
    const CARD: &str = "album-card-album-10-";
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.scroll(800.);
    fixture.click(CARD);
    let top = fixture.bounds("album-detail").expect("a detail shows").origin.y;
    fixture.scroll(f32::from(top) + 20.);
    let detail = fixture.bounds("album-detail").expect("the detail is on top");
    // The card is just above the view, where GPUI records no bounds.
    let height = fixture.bounds("album-card-album-13-").expect("album 13 is in view").size.height;
    let above = detail.origin.y - px(DETAIL_GAP) - height;
    fixture.hold_details();
    fixture.open_elsewhere("album-2");
    assert!(fixture.bounds("test-detail-album-10").is_some());
    fixture.fail_places("album-10");
    assert_eq!(fixture.bounds("album-detail"), None);
    // Wider cards, which bring the card into view from where it stands.
    fixture.change_columns(690.);
    let kept = fixture.bounds(CARD).expect("the card reaches into view").origin.y;
    assert!((kept - above).abs() <= px(1.), "the card is at {kept}, not at {above}");
    fixture.read_detail("album-2");
    assert_eq!(fixture.bounds(CARD).map(|card| card.origin.y), Some(kept));
    fixture.finish();
}
