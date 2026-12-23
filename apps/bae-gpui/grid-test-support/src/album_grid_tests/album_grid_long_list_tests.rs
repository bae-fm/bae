//! The grid's work over a list of 100,000 albums: it builds the cards of the
//! rows near its view and no others.

use gpui::TestAppContext;

use crate::grid_fixture::{shaped_cards, Albums, GridFixture, NEAR};

const COUNT: usize = 100_000;

#[gpui::test]
async fn flat_pass(_cx: &mut TestAppContext) {
    pass(Albums::flat(COUNT), false, "album-card-album-1-").await;
}

#[gpui::test]
async fn grouped_pass(_cx: &mut TestAppContext) {
    pass(Albums::grouped(&[5; COUNT / 5]), true, "album-card-album-1-artist-1").await;
}

/// Scroll far down the list and count the cards the grid builds there.
async fn pass(albums: Albums, by_artist: bool, first_card: &'static str) {
    let mut fixture = GridFixture::open(albums).await;
    if by_artist {
        fixture.group_by_artist(true);
    }
    assert!(fixture.bounds(first_card).is_some());
    fixture.work();
    fixture.scroll(3_000_000.);
    let built = shaped_cards(&fixture.work());
    assert!((1..=NEAR).contains(&built), "the grid built {built} cards");
    assert!(fixture.bounds(first_card).is_none());
    fixture.finish();
}
