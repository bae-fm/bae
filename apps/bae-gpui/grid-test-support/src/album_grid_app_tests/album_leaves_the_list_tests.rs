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

#[gpui::test]
async fn the_open_albums_detail_closes_on_the_spring(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.click("album-card-album-1-");
    fixture.allow_motion();
    let mut left = Albums::flat(6);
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
