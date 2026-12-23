use gpui::{px, TestAppContext};

use crate::grid_fixture::{Albums, GridFixture, DETAIL_HEIGHT};

#[gpui::test]
async fn the_open_albums_detail_closes(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.click("album-card-album-1-");
    assert!(fixture.bounds("album-detail").is_some());
    let mut left = Albums::flat(6);
    left.flat.remove(0);
    fixture.change(left);
    assert_eq!(fixture.bounds("album-detail"), None);
    assert_eq!(fixture.open_album(), None);
    fixture.finish();
}

/// Open the first of `count` albums, take it off the list and check that its
/// detail shrinks on the spring.
async fn closes_on_the_spring_as_its_album_leaves(count: usize) {
    let mut fixture = GridFixture::open(Albums::flat(count)).await;
    fixture.click("album-card-album-1-");
    fixture.allow_motion();
    let mut left = Albums::flat(count);
    left.flat.remove(0);
    fixture.change_to_first_draw(left);
    assert_eq!(fixture.open_album(), None);
    let frames = fixture.motion_frames(&["album-detail-closing"]);
    let shrinking = frames
        .iter()
        .filter(|frame| frame[0].is_some_and(|panel| panel.size.height < px(DETAIL_HEIGHT)));
    assert!(shrinking.count() > 3, "the detail shrinks on the spring");
    assert_eq!(frames.last(), Some(&vec![None]));
    fixture.finish();
}

#[gpui::test]
async fn the_open_albums_detail_closes_on_the_spring(_cx: &mut TestAppContext) {
    closes_on_the_spring_as_its_album_leaves(6).await;
}

#[gpui::test]
async fn the_last_albums_detail_closes_on_the_spring(_cx: &mut TestAppContext) {
    closes_on_the_spring_as_its_album_leaves(1).await;
}
