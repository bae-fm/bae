use bae_gpui_bae_kit::{frame_checks, motion_frame_checks, BridgeAlbumAppearance, BridgeSpring};
use bae_gpui_test_support::shares;
use bae_gpui_work_budgets::{library_albums_written, WorkBudget};
use gpui::{px, TestAppContext};

use crate::{
    grid_fixture::{album, press_budget, Albums, First, GridFixture},
    grid_motion_frame::{holds, in_both_windows, views},
    grid_window::{HEIGHT, WIDTH},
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

/// Open the first of `count` albums in a window of `size`, take it off the list and check that
/// its detail shrinks on the spring.
async fn closes_on_the_spring_as_its_album_leaves((width, height): (f32, f32), count: usize) {
    let mut fixture = GridFixture::open(Albums::flat(count)).await;
    fixture.resize(width, height);
    fixture.click("album-card-album-1-");
    fixture.allow_motion();
    let mut left = Albums::flat(count);
    left.flat.remove(0);
    fixture.change_to_first_draw(left);
    assert_eq!(fixture.open_album(), None);
    let frames = fixture.motion();
    let shares = shares(BridgeSpring::Rows, frames.len());
    holds(frame_checks::detail_shrinks(&frames, f64::from(DETAIL_HEIGHT), &shares));
    holds(motion_frame_checks::scroll_inside_content(&views(&frames)));
    assert_eq!(frames.last().expect("the spring has frames").closing, None);
    fixture.finish();
}

in_both_windows! {
    the_open_albums_detail_closes_on_the_spring: closes_on_the_spring_as_its_album_leaves(6);
}

#[gpui::test]
async fn the_last_albums_detail_closes_on_the_spring(_cx: &mut TestAppContext) {
    closes_on_the_spring_as_its_album_leaves((WIDTH, HEIGHT), 1).await;
}

/// The list's count and its artists' groups answer a write apart, so the
/// grid's rows can end before the count does.
#[gpui::test]
async fn a_grouped_grids_last_album_leaves_before_the_count_answers(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[2, 2])).await;
    fixture.group_by_artist();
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
    fixture.group_by_artist();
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
    fixture.group_by_artist();
    fixture.scroll(680.);
    fixture
}

/// While the count's read has failed, the grid draws the window's new rows
/// under the groups it has. Each of the shared album's two cards is still a
/// card of its own, so the pointer over one of them draws the grid no further.
#[gpui::test]
async fn a_shared_album_keeps_both_cards_after_a_failed_read(_cx: &mut TestAppContext) {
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

/// An album that two artists share keeps its detail with the card it was opened from while a
/// read of the list has failed.
#[gpui::test]
async fn a_shared_albums_detail_keeps_its_card_after_a_failed_read(_cx: &mut TestAppContext) {
    let mut fixture = album_seven_on_top().await;
    let (first, second) = ("album-card-album-7-artist-1", "album-card-album-7-artist-2");
    fixture.click(first);
    fixture.fail_list_reads();
    fixture.change_before_the_groups(sharing_album_seven(&[100, 1, 2, 3, 4, 5, 6, 7]));
    assert!(fixture.bounds(second).is_some());
    fixture.assert_shows_open(&[first]);
    let press = press_budget("Close the open album by its card");
    fixture.within(press, |fixture| fixture.click(first));
    assert_eq!(fixture.open_album(), None);
    fixture.finish();
}

/// A grid grouped by artist over `albums`, scrolled until the card `on_top` is on top.
async fn grouped_with_on_top(albums: Albums, on_top: &'static str) -> GridFixture {
    let mut fixture = GridFixture::open(albums).await;
    fixture.group_by_artist();
    while fixture.bounds(on_top).is_none() {
        fixture.scroll(300.);
    }
    let top = fixture.top_of(on_top);
    fixture.scroll(f32::from(top) + 10.);
    assert_eq!(fixture.top_of(on_top), px(-10.));
    fixture
}

/// The grid's scroll offset and content height before and after a write.
struct Written {
    offset: (f64, f64),
    content: (f64, f64),
}

/// List `albums` from now on, handing the grid `first`'s answer before the others, and hold the
/// work to the write's budget. `check` sees what the grid draws after that answer and after all.
fn write_answering(
    fixture: &mut GridFixture,
    albums: Albums,
    first: First,
    mut check: impl FnMut(&mut GridFixture),
) -> Written {
    let (offset, content) = fixture.scroll_place();
    fixture.within(library_albums_written(), |fixture| {
        fixture.change_answering_first(albums, first, &mut check);
    });
    let after = fixture.scroll_place();
    Written { offset: (offset, after.0), content: (content, after.1) }
}

/// Write `albums` as [`write_answering`] does, and check that the card `on_top` keeps its
/// height on screen, and that each answer draws it where it was or where the write puts it.
fn write_keeping(
    fixture: &mut GridFixture,
    albums: Albums,
    first: First,
    on_top: &'static str,
) -> Written {
    let before = fixture.bounds(on_top).expect("the card on top shows");
    let mut drawn = Vec::new();
    let written = write_answering(fixture, albums, first, |fixture| {
        drawn.push(fixture.bounds(on_top));
    });
    let after = fixture.bounds(on_top).expect("the card on top still shows");
    assert_eq!(after.origin.y, before.origin.y);
    assert!(drawn.iter().all(|card| *card == Some(before) || *card == Some(after)), "{drawn:?}");
    written
}

/// The albums numbered `numbers`, by `artist`.
fn albums_by(artist: &str, numbers: std::ops::Range<usize>) -> Vec<BridgeAlbumAppearance> {
    numbers.map(|number| album(number, artist)).collect()
}

/// Artists A and B with one album each and C with `others`, A with `arrived` more, grouped by
/// artist. C's first album is `album-3`.
fn arriving_at_the_first_artist(others: usize, arrived: std::ops::Range<usize>) -> Albums {
    let mut albums = Albums::grouped(&[1, 1, others]);
    albums.groups[0].1.extend(albums_by("artist-1", arrived));
    albums
}

/// The first card of the last of those three artists, which stands on top of the grid.
const ON_TOP: &str = "album-card-album-3-artist-3";

/// Take the album on top and the first artist's only album, with `first` answering first.
async fn the_album_on_top_leaves(first: First) {
    let mut fixture = grouped_with_on_top(Albums::grouped(&[1, 1, 40]), ON_TOP).await;
    let mut left = Albums::grouped(&[1, 1, 40]);
    left.groups[2].1.remove(0);
    left.groups.remove(0);
    let written = write_answering(&mut fixture, left, first, |_| {});
    assert_eq!(fixture.bounds(ON_TOP), None);
    assert!(written.content.1 < written.content.0);
    assert!((written.offset.1 - written.offset.0).abs() < 0.5);
    fixture.finish();
}

mod the_album_on_top_leaves_and_the_offset_stays {
    use super::*;

    #[gpui::test]
    async fn as_the_rows_answer_first(_cx: &mut TestAppContext) {
        the_album_on_top_leaves(First::Rows).await;
    }

    #[gpui::test]
    async fn as_the_groups_answer_first(_cx: &mut TestAppContext) {
        the_album_on_top_leaves(First::Groups).await;
    }
}

/// Give the first artist eight more albums, with `first` answering first.
async fn eight_albums_arrive_above(first: First) {
    let mut fixture = grouped_with_on_top(Albums::grouped(&[1, 1, 40]), ON_TOP).await;
    let arrived = arriving_at_the_first_artist(40, 100..108);
    let written = write_keeping(&mut fixture, arrived, first, ON_TOP);
    assert!(written.content.1 > written.content.0);
    fixture.finish();
}

mod albums_arrive_above_the_album_on_top {
    use super::*;

    #[gpui::test]
    async fn as_the_rows_answer_first(_cx: &mut TestAppContext) {
        eight_albums_arrive_above(First::Rows).await;
    }

    #[gpui::test]
    async fn as_the_groups_answer_first(_cx: &mut TestAppContext) {
        eight_albums_arrive_above(First::Groups).await;
    }

    /// The list's window answers a write before the artists' groups do. The grid
    /// draws at most twice and rests, with the card on top where it was.
    #[gpui::test]
    async fn resting_until_the_groups_answer(_cx: &mut TestAppContext) {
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
}

#[gpui::test]
async fn albums_arrive_far_above_the_album_on_top(_cx: &mut TestAppContext) {
    let mut fixture = grouped_with_on_top(Albums::grouped(&[1, 1, 40]), ON_TOP).await;
    // The write puts the album on top past the rows the grid reads around the screen.
    let arrived = arriving_at_the_first_artist(40, 100..400);
    let written = write_keeping(&mut fixture, arrived, First::Rows, ON_TOP);
    assert!(written.content.1 > written.content.0);
    fixture.finish();
}

#[gpui::test]
async fn albums_arrive_far_before_the_artist_on_top(_cx: &mut TestAppContext) {
    // Past 50 of the last artist's albums, so the rows around the screen say nothing of the
    // artists before it. No grid of two to six columns fills whole rows with seven more
    // albums, so the old rows under the new groups would put the card in another column.
    let on_top = "album-card-album-54-artist-3";
    let mut fixture = grouped_with_on_top(Albums::grouped(&[1, 1, 100]), on_top).await;
    let arrived = arriving_at_the_first_artist(100, 300..307);
    let written = write_keeping(&mut fixture, arrived, First::Groups, on_top);
    assert!(written.content.1 > written.content.0);
    fixture.finish();
}

#[gpui::test]
async fn albums_arrive_under_a_partly_open_heading(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(42)).await;
    fixture.stand_in_main_window();
    // Less than the scroll that collapses the heading.
    fixture.scroll(40.);
    let collapse = fixture.heading_collapse();
    assert!(collapse > 0. && collapse < 1., "the heading is {collapse} collapsed");
    let first = "album-card-album-1-";
    let before = fixture.top_of(first);
    let mut arrived = Albums::flat(42);
    arrived.flat.splice(0..0, albums_by("Mara Quill", 100..108));
    fixture.within(library_albums_written(), |fixture| fixture.change(arrived));
    assert!((f32::from(fixture.top_of(first) - before)).abs() < 0.5);
    fixture.finish();
}

/// Move the album on top 16 places down its artist's albums, with `first` answering first.
async fn the_album_on_top_moves(first: First) {
    let mut fixture = grouped_with_on_top(Albums::grouped(&[1, 1, 40]), ON_TOP).await;
    // The write leaves every count, so the grid's rows stay where they are.
    let mut moved = Albums::grouped(&[1, 1, 40]);
    let top = moved.groups[2].1.remove(0);
    moved.groups[2].1.insert(16, top);
    let written = write_keeping(&mut fixture, moved, first, ON_TOP);
    assert!(written.offset.1 > written.offset.0);
    fixture.finish();
}

mod the_album_on_top_moves_down {
    use super::*;

    #[gpui::test]
    async fn as_the_rows_answer_first(_cx: &mut TestAppContext) {
        the_album_on_top_moves(First::Rows).await;
    }

    #[gpui::test]
    async fn as_the_groups_answer_first(_cx: &mut TestAppContext) {
        the_album_on_top_moves(First::Groups).await;
    }
}
