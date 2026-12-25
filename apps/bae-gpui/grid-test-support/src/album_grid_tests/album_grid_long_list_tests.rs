//! The grid's work over a list of 100,000 albums: it builds the cards of the
//! rows near its view and no others.

use gpui::TestAppContext;

use crate::grid_fixture::{shaped_cards, Albums, GridFixture, NEAR};

const COUNT: usize = 100_000;

#[gpui::test]
async fn flat_pass(_cx: &mut TestAppContext) {
    let cards = ("album-card-album-1-", "album-card-album-50001-");
    pass(Albums::flat(COUNT), false, cards).await;
}

#[gpui::test]
async fn grouped_pass(_cx: &mut TestAppContext) {
    let cards = ("album-card-album-1-artist-1", "album-card-album-50001-artist-10001");
    pass(Albums::grouped(&[5; COUNT / 5]), true, cards).await;
}

/// Scroll far down the list and count the cards the grid builds and the rows it asks for
/// there, then show the detail of the album half way down under its card.
async fn pass(
    albums: Albums,
    by_artist: bool,
    (first_card, middle_card): (&'static str, &'static str),
) {
    let mut fixture = GridFixture::open(albums).await;
    if by_artist {
        fixture.group_by_artist();
    }
    assert!(fixture.bounds(first_card).is_some());
    fixture.work();
    let before = fixture.line.calls().len();
    fixture.scroll(3_000_000.);
    let built = shaped_cards(&fixture.work());
    assert!((1..=NEAR).contains(&built), "the grid built {built} cards");
    assert!(fixture.bounds(first_card).is_none());
    let asked: Vec<_> = fixture
        .line
        .calls()
        .split_off(before)
        .into_iter()
        .filter(|call| call.name == "albums_list_view.set_visible")
        .collect();
    assert!(!asked.is_empty(), "the grid asked for no rows");
    for call in asked {
        let (first, last) = call.arguments.split_once(", ").expect("a first and a last row");
        let rows = last.parse::<usize>().unwrap() - first.parse::<usize>().unwrap() + 1;
        assert!(rows <= NEAR, "the grid asked for rows {}", call.arguments);
    }
    fixture.reveal("album-50001", None);
    let card = fixture.bounds(middle_card).expect("the open album's card is in view");
    let detail = fixture.bounds("album-detail").expect("a detail shows");
    assert!(detail.top() >= card.bottom(), "the detail {detail:?} covers its card {card:?}");
    fixture.finish();
}
