use bae_gpui_bae_kit::frame_checks;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use crate::{
    grid_fixture::{album, Albums, GridFixture},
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

/// Two artists who share album 7, the first with the albums `first`.
fn sharing_album_seven(first: &[usize]) -> Albums {
    let of = |numbers: &[usize], artist: &str| {
        numbers.iter().map(|number| album(*number, artist)).collect::<Vec<_>>()
    };
    let second: Vec<_> = (7..=20).collect();
    let mut flat = of(first, "artist-1");
    flat.extend(of(&second[1..], "artist-2"));
    let groups = vec![
        ("artist-1".into(), of(first, "artist-1")),
        ("artist-2".into(), of(&second, "artist-2")),
    ];
    Albums { flat, groups }
}

/// A grid grouped by artist with the first artist's album 7 on top, in the
/// middle of a view whose pointer is over the cards.
async fn album_seven_on_top() -> GridFixture {
    let mut fixture = GridFixture::open(sharing_album_seven(&[1, 2, 3, 4, 5, 6, 7])).await;
    fixture.group_by_artist(true);
    fixture.scroll(680.);
    fixture
}

/// The list's window answers a write before the artists' groups do. The grid
/// draws at most twice and rests, with the card on top where it was.
#[gpui::test]
async fn a_grouped_grid_rests_until_its_groups_answer(_cx: &mut TestAppContext) {
    let mut fixture = album_seven_on_top().await;
    let on_top = "album-card-album-7-artist-1";
    let before = fixture.top_of(on_top);
    let added = sharing_album_seven(&[100, 1, 2, 3, 4, 5, 6, 7]);
    fixture.within(WorkBudget::discrete("The list's window answers first"), |fixture| {
        fixture.change_before_the_groups(added);
    });
    assert_eq!(fixture.top_of(on_top), before);
    fixture.settle();
    assert_eq!(fixture.top_of(on_top), before);
    fixture.finish();
}

/// While the count's read has failed, the grid draws the window's new rows
/// under the groups it has. Each of the shared album's two cards is still a
/// card of its own, so the pointer over one of them draws the grid no further.
#[gpui::test]
async fn a_grouped_grid_with_a_failed_read_rests_until_its_groups_answer(_cx: &mut TestAppContext) {
    let mut fixture = album_seven_on_top().await;
    fixture.fail_list_reads();
    let added = sharing_album_seven(&[100, 1, 2, 3, 4, 5, 6, 7]);
    fixture.within(WorkBudget::discrete("The list's window answers first"), |fixture| {
        fixture.change_before_the_groups(added);
    });
    let both = ["album-card-album-7-artist-1", "album-card-album-7-artist-2"];
    assert!(both.into_iter().all(|card| fixture.bounds(card).is_some()));
    fixture.finish();
}
