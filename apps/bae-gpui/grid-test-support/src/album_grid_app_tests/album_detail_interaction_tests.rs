use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, TestAppContext};

use crate::grid_fixture::{opening_budget, Albums, GridFixture, DETAIL_HEIGHT};

/// The space between a card and the detail under it.
const DETAIL_GAP: f32 = 16.;

fn open_album(fixture: &GridFixture) -> Option<String> {
    fixture.read(|cx| fixture.ui.read(cx).album_request().map(|request| request.album_id))
}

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
    assert_eq!(open_album(&fixture), Some("album-4".into()));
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
    fixture.click("album-card-album-2-");
    assert!(fixture.bounds("test-detail-album-1").is_some());
    assert_detail_under(&mut fixture, "album-card-album-1-");
    fixture.read_detail("album-2");
    assert_eq!(fixture.bounds("test-detail-album-1"), None);
    assert!(fixture.bounds("test-detail-album-2").is_some());
    fixture.finish();
}

#[gpui::test]
async fn pressing_the_open_card_closes_its_detail(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    let next_row = fixture.bounds("album-card-album-4-").expect("album 4 is in view").origin.y;
    fixture.click("album-card-album-1-");
    fixture.click("album-card-album-1-");
    assert_eq!(open_album(&fixture), None);
    assert_eq!(fixture.bounds("album-detail"), None);
    assert_eq!(fixture.bounds("album-card-album-4-").map(|card| card.origin.y), Some(next_row));
    fixture.finish();
}

/// The detail on top stays where it stands when the columns under it change.
#[gpui::test]
async fn a_detail_on_top_stays_there_as_the_columns_change(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.click("album-card-album-1-");
    let top = fixture.bounds("album-detail").expect("a detail shows").origin.y;
    fixture.scroll(f32::from(top) + 20.);
    fixture.window.resize(gpui::size(px(560.), px(600.)));
    fixture.settle();
    assert_eq!(fixture.bounds("album-detail").map(|detail| detail.origin.y), Some(px(0.)));
    fixture.finish();
}
