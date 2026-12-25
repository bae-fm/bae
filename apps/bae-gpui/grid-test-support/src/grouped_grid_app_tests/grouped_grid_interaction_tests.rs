use bae_gpui_bae_kit::{BridgeSortCriterion, BridgeSortDirection, BridgeSortField};
use gpui::TestAppContext;

use crate::grid_fixture::{grouping_budget, scroll_budget, Albums, GridFixture};

const HEADING: &str = "artist-group-heading-artist-1";
const PINNED: &str = "artist-group-pinned-artist-1";

#[gpui::test]
async fn group_by_artist_gives_each_artist_a_heading(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[2, 2])).await;
    assert!(fixture.bounds(HEADING).is_none());
    fixture.within(grouping_budget(), |fixture| fixture.group_by_artist(true));
    // The grid stays at its top, where the first artist's heading comes above its albums.
    let first = fixture.bounds(HEADING).expect("the first artist has a heading");
    let second =
        fixture.bounds("artist-group-heading-artist-2").expect("the second artist has a heading");
    let card = fixture.bounds("album-card-album-1-artist-1").expect("the first album has a card");
    assert!(first.origin.y < card.origin.y && card.origin.y < second.origin.y);
    // The app opens the artists' groups once, in the grid's sort, newest first.
    let field = BridgeSortField::DateAdded;
    let direction = BridgeSortDirection::Descending;
    assert_eq!(
        fixture.line.arguments("subscribe_album_sections"),
        [format!("{:?}", [BridgeSortCriterion { field, direction }])]
    );
    fixture.finish();
}

#[gpui::test]
async fn scroll_pins_the_artists_heading(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[9, 9])).await;
    fixture.group_by_artist(true);
    assert!(fixture.bounds(PINNED).is_none());
    fixture.within(scroll_budget(), |fixture| fixture.scroll(100.));
    let pinned = fixture.bounds(PINNED).expect("the scrolled-past heading is pinned");
    assert_eq!(pinned.origin.y, gpui::Pixels::ZERO);
    assert_eq!(fixture.offsets.borrow().last(), Some(&gpui::px(100.)));
    fixture.finish();
}
