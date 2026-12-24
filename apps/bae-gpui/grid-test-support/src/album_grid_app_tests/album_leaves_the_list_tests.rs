use bae_gpui_bae_kit::frame_checks;
use gpui::TestAppContext;

use crate::{
    grid_fixture::{Albums, GridFixture},
    grid_motion_frame::holds,
    test_detail::DETAIL_HEIGHT,
};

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
    let frames = fixture.motion();
    holds(frame_checks::detail_shrinks(&frames, f64::from(DETAIL_HEIGHT)));
    assert_eq!(frames.last().expect("the spring has frames").closing, None);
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

/// The list's count and its artists' groups answer a write apart, so the
/// grid's rows can end before the count does.
#[gpui::test]
async fn a_grouped_grids_last_album_leaves_before_the_count_answers(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[2, 2])).await;
    fixture.group_by_artist(true);
    fixture.click("album-card-album-4-artist-2");
    fixture.allow_motion();
    fixture.change_before_the_count(Albums::grouped(&[2, 1]));
    let frames = fixture.motion_frames(&["album-detail", "album-detail-closing"]);
    assert_eq!(fixture.open_album(), None);
    assert_eq!(frames.last(), Some(&vec![None, None]));
    fixture.finish();
}

/// The artists' groups and the list's window answer a write apart. Until both
/// have answered, each card stays where it was, under its own artist.
#[gpui::test]
async fn a_grouped_grid_keeps_its_rows_until_they_answer_as_its_groups_do(
    _cx: &mut TestAppContext,
) {
    let mut fixture = GridFixture::open(Albums::grouped(&[2, 2])).await;
    fixture.group_by_artist(true);
    let stays = "album-card-album-2-artist-1";
    let before = fixture.bounds(stays);
    assert!(before.is_some());
    // The first artist's first album leaves.
    let mut left = Albums::grouped(&[2, 2]);
    left.groups[0].1.remove(0);
    left.flat.remove(0);
    fixture.change_before_the_rows(left);
    // The old rows under the new groups would put the second album under the
    // second artist.
    assert_eq!(fixture.bounds("album-card-album-2-artist-2"), None);
    assert_eq!(fixture.bounds(stays), before);
    fixture.settle();
    assert_eq!(fixture.bounds("album-card-album-1-artist-1"), None);
    assert_eq!(fixture.bounds("album-card-album-2-artist-2"), None);
    assert!(fixture.bounds(stays).is_some());
    fixture.finish();
}
