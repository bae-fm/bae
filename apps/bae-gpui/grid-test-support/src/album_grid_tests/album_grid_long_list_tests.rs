//! The grid's work over a list of 100,000 albums: it builds the cards of the
//! rows near its view and no others.

use bae_gpui_bae_kit_views::view_work_counter::ElementWork;
use gpui::TestAppContext;

use crate::grid_fixture::{Albums, GridFixture};

const COUNT: usize = 100_000;
/// The most cards the rows near an 800 by 600 view have: four rows of three.
const NEAR: usize = 12;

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
    let counter = fixture.count_work();
    fixture.scroll(3_000_000.);
    // Each card shapes its words once, when the grid first builds it.
    let built: usize = counter
        .take()
        .values()
        .filter_map(|work| work.element_work.get(&("album grid", ElementWork::Shaping)))
        .sum();
    assert!((1..=NEAR).contains(&built), "the grid built {built} cards");
    assert!(fixture.bounds(first_card).is_none());
    fixture.finish();
}
