use bae_gpui_services::ui_store::LibraryPage;
use gpui::TestAppContext;

use crate::grid_fixture::{Albums, GridFixture};

const HEADING: &str = "artist-group-heading-artist-1";
const PINNED: &str = "artist-group-pinned-artist-1";

#[gpui::test]
async fn group_by_artist_gives_each_artist_a_heading(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[2, 2])).await;
    assert!(fixture.bounds(HEADING).is_none());
    fixture.group_by_artist(true);
    let first = fixture.bounds(HEADING).expect("the first artist has a heading");
    let second =
        fixture.bounds("artist-group-heading-artist-2").expect("the second artist has a heading");
    let card = fixture.bounds("album-card-album-1-artist-1").expect("the first album has a card");
    assert!(first.origin.y < card.origin.y && card.origin.y < second.origin.y);
    fixture.finish();
}

#[gpui::test]
async fn group_by_artist_again_shows_the_flat_grid(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[2, 2])).await;
    fixture.group_by_artist(true);
    fixture.group_by_artist(false);
    assert!(fixture.bounds(HEADING).is_none());
    assert!(fixture.bounds("album-card-album-1-").is_some());
    fixture.finish();
}

#[gpui::test]
async fn scroll_pins_the_artists_heading(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[9, 9])).await;
    fixture.group_by_artist(true);
    assert!(fixture.bounds(PINNED).is_none());
    fixture.scroll(100.);
    let pinned = fixture.bounds(PINNED).expect("the scrolled-past heading is pinned");
    assert_eq!(pinned.origin.y, gpui::Pixels::ZERO);
    assert_eq!(fixture.offsets.borrow().last(), Some(&gpui::px(100.)));
    fixture.finish();
}

#[gpui::test]
async fn heading_opens_the_artist(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[2, 2])).await;
    fixture.group_by_artist(true);
    fixture.click(HEADING);
    assert_eq!(
        fixture.read(|cx| fixture.ui.read(cx).library_pages().to_vec()),
        [LibraryPage::Person("artist-1".into())]
    );
    fixture.finish();
}

#[gpui::test]
async fn pinned_strip_opens_the_artist(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[9, 9])).await;
    fixture.group_by_artist(true);
    fixture.scroll(100.);
    fixture.click(PINNED);
    assert_eq!(
        fixture.read(|cx| fixture.ui.read(cx).library_pages().to_vec()),
        [LibraryPage::Person("artist-1".into())]
    );
    fixture.finish();
}
