use bae_gpui_work_budgets::{library_albums_written, WorkBudget};
use gpui::{px, size, Pixels, TestAppContext};

use crate::{
    grid_fixture::{
        album, bounds, opening_budget, press_budget, scroll_budget, spring_opening_budget, Albums,
        First, GridFixture,
    },
    grid_window::WIDTH,
    test_detail::DETAIL_HEIGHT,
};

/// The space between a card and the detail under it.
const DETAIL_GAP: f32 = 16.;

/// Check that the detail stands under the card `card`.
fn assert_detail_under(fixture: &mut GridFixture, card: &'static str) {
    let card = fixture.bounds(card).expect("the card is in view");
    let detail = fixture.bounds("album-detail").expect("a detail shows");
    // GPUI puts each edge on a whole point, so they can round apart by one.
    let apart = detail.origin.y - card.bottom() - px(DETAIL_GAP);
    assert!(apart.abs() <= px(1.), "the detail is {apart} off its place under the card");
    assert_eq!(detail.size.height, px(DETAIL_HEIGHT));
}

#[gpui::test]
async fn an_album_of_the_next_row_moves_the_detail(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(8)).await;
    // High enough to show the first two rows of cards once the grid has scrolled.
    fixture.resize_height(900.);
    let row_apart = |fixture: &mut GridFixture| {
        fixture.top_of("album-card-album-4-") - fixture.top_of("album-card-album-1-")
    };
    let one_row = row_apart(&mut fixture);
    fixture.click("album-card-album-1-");
    assert_detail_under(&mut fixture, "album-card-album-1-");
    // Far enough that the detail above can go and the card still stay put.
    fixture.scroll(10_000.);
    let before = fixture.bounds("album-card-album-4-").expect("album 4 is in view");
    let switch = opening_budget("Press a card of the next row");
    fixture.within(switch, |fixture| fixture.click("album-card-album-4-"));
    assert_eq!(fixture.open_album(), Some("album-4".into()));
    assert_eq!(fixture.bounds("album-card-album-4-"), Some(before));
    assert_detail_under(&mut fixture, "album-card-album-4-");
    assert_eq!(fixture.bounds("test-detail-album-1"), None);
    assert_eq!(row_apart(&mut fixture), one_row);
    fixture.finish();
}

#[gpui::test]
async fn a_detail_takes_its_row_once_it_has_read_its_album(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.hold_details();
    let next_row = fixture.bounds("album-card-album-4-").expect("album 4 is in view").origin.y;
    fixture.click("album-card-album-1-");
    assert_eq!(fixture.bounds("album-detail"), None);
    assert_eq!(fixture.bounds("album-card-album-4-").map(|card| card.origin.y), Some(next_row));
    let read = WorkBudget::discrete("A detail reads its album");
    fixture.within(read, |fixture| fixture.read_detail("album-1"));
    assert_detail_under(&mut fixture, "album-card-album-1-");
    fixture.finish();
}

#[gpui::test]
async fn the_detail_open_before_stays_until_the_next_has_read(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.click("album-card-album-1-");
    fixture.hold_details();
    fixture.within(opening_budget("Press the card beside"), |fixture| {
        fixture.click("album-card-album-2-");
    });
    assert!(fixture.bounds("test-detail-album-1").is_some());
    assert_detail_under(&mut fixture, "album-card-album-1-");
    let read = WorkBudget::discrete("A detail replaces the one in its row");
    fixture.within(read, |fixture| fixture.read_detail("album-2"));
    assert_eq!(fixture.bounds("test-detail-album-1"), None);
    assert!(fixture.bounds("test-detail-album-2").is_some());
    fixture.finish();
}

#[gpui::test]
async fn a_moving_card_takes_a_click_where_it_is_drawn(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(8)).await;
    // High enough to show the detail under the second row.
    fixture.resize_height(900.);
    fixture.allow_motion();
    let rows = fixture.rows();
    let (above, below) = (rows[0][0], rows[1][0]);
    let start = bounds(&mut fixture, below);
    fixture.click_to_first_draw(above);
    for _ in 0..2 {
        fixture.frame();
    }
    let drawn = bounds(&mut fixture, below);
    let place = gpui::point(drawn.center().x, drawn.origin.y + px(10.));
    assert!(drawn.origin.y > start.origin.y, "the card has not left its place");
    assert!(place.y < start.origin.y + px(DETAIL_HEIGHT), "the card is at its final place already");
    fixture.within(spring_opening_budget("Press a moving card"), |fixture| {
        fixture.click_at_to_first_draw(place);
        fixture.motion();
    });
    assert_detail_under(&mut fixture, below);
    fixture.finish();
}

#[gpui::test]
async fn the_options_button_opens_its_menu_while_a_detail_closes(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    let open = "album-card-album-1-";
    fixture.click(open);
    fixture.allow_motion();
    fixture.click_to_first_draw(open);
    fixture.point_at("album-card-album-2-");
    fixture.within(press_budget("Press a card's options button"), |fixture| {
        fixture.click("album-card-options-album-2-");
    });
    assert!(fixture.bounds("menu-line-0").is_some());
    assert_eq!(fixture.open_album(), None);
    fixture.finish();
}

#[gpui::test]
async fn pressing_the_open_card_closes_its_detail(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    let next_row = fixture.bounds("album-card-album-4-").expect("album 4 is in view").origin.y;
    fixture.click("album-card-album-1-");
    fixture.within(press_budget("Press the open card"), |fixture| {
        fixture.click("album-card-album-1-");
    });
    assert_eq!(fixture.open_album(), None);
    assert_eq!(fixture.bounds("album-detail"), None);
    assert_eq!(fixture.bounds("album-card-album-4-").map(|card| card.origin.y), Some(next_row));
    fixture.finish();
}

/// A detail on top stays on top when the albums are listed in another order,
/// and the grid follows it to its card's new place.
#[gpui::test]
async fn a_detail_on_top_follows_its_album(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.click("album-card-album-1-");
    let top = fixture.bounds("album-detail").expect("a detail shows").origin.y;
    fixture.scroll(f32::from(top) + 20.);
    let before = fixture.bounds("album-detail").expect("the detail is on top").origin.y;
    // Into the middle of the list, so that the grid can scroll the detail to
    // where it stood.
    let mut moved = Albums::flat(30);
    let first = moved.flat.remove(0);
    moved.flat.insert(15, first);
    fixture.change(moved);
    assert_eq!(fixture.bounds("album-detail").map(|detail| detail.origin.y), Some(before));
    assert!(fixture.bounds("test-detail-album-1").is_some());
    fixture.finish();
}

/// A write draws the grid again with the detail on top, and a scroll on past the detail loads
/// the cards there.
#[gpui::test]
async fn the_cards_past_a_detail_on_top_load(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(100)).await;
    fixture.click("album-card-album-1-");
    let top = fixture.top_of("album-detail");
    fixture.scroll(f32::from(top) + 20.);
    let mut added = Albums::flat(100);
    added.flat.insert(1, album(101, "Mara Quill"));
    fixture.change(added);
    // To the last row, far past the rows the list read around the detail's card.
    fixture.within(scroll_budget(), |fixture| fixture.scroll(1_000_000.));
    assert!(fixture.bounds("album-card-album-100-").is_some());
    fixture.finish();
}

/// The detail on top, scrolled `past` points above the view, stays where it stands as the
/// columns under it change and change back.
async fn detail_on_top_stays_there(past: f32) {
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.click("album-card-album-1-");
    let top = fixture.top_of("album-detail");
    fixture.scroll(f32::from(top) + past);
    let before = fixture.top_of("album-detail");
    fixture.change_columns(560.);
    assert_eq!(fixture.top_of("album-detail"), before);
    fixture.change_columns(WIDTH);
    assert_eq!(fixture.top_of("album-detail"), before);
    fixture.finish();
}

mod a_detail_on_top_stays_there_as_the_columns_change {
    use super::*;

    #[gpui::test]
    async fn just_past_its_top(_cx: &mut TestAppContext) {
        detail_on_top_stays_there(20.).await;
    }

    #[gpui::test]
    async fn far_past_its_top(_cx: &mut TestAppContext) {
        detail_on_top_stays_there(60.).await;
    }
}

/// The grid over `albums` in a view tall enough to show a detail under the
/// third row, and shorter than the albums.
async fn open_tall(albums: Albums, height: f32) -> GridFixture {
    let mut fixture = GridFixture::open(albums).await;
    fixture.window.resize(size(px(WIDTH), px(height)));
    fixture.settle();
    fixture
}

/// Scroll so that the first album is the one the grid keeps on top, which then
/// stays there.
fn keep_the_first_album_on_top(fixture: &mut GridFixture) {
    fixture.scroll(10.);
    assert_eq!(fixture.offset(), px(10.));
}

/// The grid with `card`'s album open and the first album on top.
async fn open_under_the_first_album(albums: Albums, card: &'static str) -> GridFixture {
    let mut fixture = open_tall(albums, 1050.).await;
    fixture.click(card);
    keep_the_first_album_on_top(&mut fixture);
    fixture
}

/// `count` albums with one added after the first.
fn with_an_album_added(count: usize) -> Albums {
    let mut added = Albums::flat(count);
    added.flat.insert(1, album(count + 1, "Mara Quill"));
    added
}

mod an_album_added_before_the_last_card_of_a_row {
    use super::*;

    /// An album added before the open one moves its card. The grid keeps the
    /// detail under that card as the list and core's place of the card answer the
    /// write, in either order.
    #[gpui::test]
    async fn as_the_rows_answer_first(_cx: &mut TestAppContext) {
        const CARD: &str = "album-card-album-3-";
        let mut fixture = open_under_the_first_album(Albums::flat(8), CARD).await;
        fixture
            .change_by_steps(with_an_album_added(8), |fixture| assert_detail_under(fixture, CARD));
        fixture.finish();
    }

    #[gpui::test]
    async fn as_the_place_answers_first(_cx: &mut TestAppContext) {
        const CARD: &str = "album-card-album-3-";
        let mut fixture = open_under_the_first_album(Albums::flat(8), CARD).await;
        fixture.change_place_first(with_an_album_added(8), |fixture| {
            assert_detail_under(fixture, CARD);
        });
        fixture.finish();
    }
}

/// Check that the detail never moves through a write that keeps `card` in its
/// row, and stands under it once the list has answered. The card's slot is
/// empty while the list has yet to read the row at the card's new position.
fn assert_detail_stays(
    fixture: &mut GridFixture,
    card: &'static str,
    write: impl FnOnce(&mut GridFixture, Box<dyn FnMut(&mut GridFixture)>),
) {
    let before = fixture.bounds("album-detail").expect("a detail shows");
    let check = move |fixture: &mut GridFixture| {
        assert_eq!(fixture.bounds("album-detail"), Some(before));
    };
    write(fixture, Box::new(check));
    assert_detail_under(fixture, card);
}

mod the_last_albums_detail_stays {
    use super::*;

    /// The added album puts the last card at a position the drawn rows don't have.
    #[gpui::test]
    async fn as_its_place_answers_first(_cx: &mut TestAppContext) {
        const CARD: &str = "album-card-album-7-";
        let mut fixture = open_under_the_first_album(Albums::flat(7), CARD).await;
        assert_detail_stays(&mut fixture, CARD, |fixture, check| {
            fixture.change_place_first(with_an_album_added(7), check);
        });
        fixture.finish();
    }

    #[gpui::test]
    async fn as_the_rows_answer_first(_cx: &mut TestAppContext) {
        const CARD: &str = "album-card-album-7-";
        let mut fixture = open_under_the_first_album(Albums::flat(7), CARD).await;
        assert_detail_stays(&mut fixture, CARD, |fixture, check| {
            fixture.change_by_steps(with_an_album_added(7), check);
        });
        fixture.finish();
    }
}

/// The last card of the second of two artists' one full row each.
const LAST_GROUPED: &str = "album-card-album-6-artist-2";

/// Open [`LAST_GROUPED`], then add an album before its artist's albums, which puts the card in a
/// new row, and check that the detail stays under it as `first` answers the write first.
async fn detail_follows_the_last_grouped_card(first: First) {
    // Tall enough for the detail under the third row of cards.
    let mut fixture = open_tall(Albums::grouped(&[3, 3]), 1400.).await;
    fixture.group_by_artist();
    fixture.click(LAST_GROUPED);
    let mut added = Albums::grouped(&[3, 3]);
    added.groups[1].1.insert(0, album(7, "artist-2"));
    added.flat.insert(3, album(7, "artist-2"));
    let row = fixture.top_of(LAST_GROUPED);
    fixture.within(library_albums_written(), |fixture| {
        fixture.change_answering_first(added, first, |fixture| {
            assert_detail_under(fixture, LAST_GROUPED);
        });
    });
    assert!(fixture.top_of(LAST_GROUPED) > row);
    fixture.finish();
}

mod an_album_added_before_the_last_groups_last_card {
    use super::*;

    #[gpui::test]
    async fn as_the_rows_answer_first(_cx: &mut TestAppContext) {
        detail_follows_the_last_grouped_card(First::Rows).await;
    }

    #[gpui::test]
    async fn as_the_place_answers_first(_cx: &mut TestAppContext) {
        detail_follows_the_last_grouped_card(First::Place).await;
    }

    #[gpui::test]
    async fn in_the_cards_row_as_the_place_answers_first(_cx: &mut TestAppContext) {
        const CARD: &str = "album-card-album-7-artist-2";
        let mut fixture = open_tall(Albums::grouped(&[3, 4]), 1150.).await;
        fixture.group_by_artist();
        fixture.click(CARD);
        keep_the_first_album_on_top(&mut fixture);
        let mut added = Albums::grouped(&[3, 4]);
        added.groups[1].1.insert(1, album(8, "artist-2"));
        added.flat.insert(4, album(8, "artist-2"));
        assert_detail_stays(&mut fixture, CARD, |fixture, check| {
            fixture.change_place_first(added, check);
        });
        fixture.finish();
    }
}

/// Artists A and B with a row of albums each and C with four rows, with B's first album, album
/// 4, moved to the second of C's rows, or else to the end of B's.
fn with_album_four_moved(to_the_third_artist: bool) -> Albums {
    let mut albums = Albums::grouped(&[3, 3, 12]);
    let moved = albums.groups[1].1.remove(0);
    if to_the_third_artist {
        albums.groups[2].1.insert(4, moved);
    } else {
        albums.groups[1].1.push(moved);
    }
    albums
}

/// Check that album 4 has one card, open, with its top at `top` and the detail under it.
fn assert_open_card_at(fixture: &mut GridFixture, top: Pixels) {
    let cards = ["album-card-album-4-artist-2", "album-card-album-4-artist-3"];
    let drawn: Vec<_> = cards.into_iter().filter(|card| fixture.bounds(card).is_some()).collect();
    let [card] = drawn[..] else { panic!("album 4 has one card, not {drawn:?}") };
    assert_eq!(fixture.top_of(card), top);
    assert_detail_under(fixture, card);
    assert_eq!(fixture.open_album().as_deref(), Some("album-4"));
}

/// Open B's first album, then write it to C's group and back, with `first` answering each write
/// first.
async fn the_open_album_moves_there_and_back(first: First) {
    let mut fixture = open_tall(Albums::grouped(&[3, 3, 12]), 1050.).await;
    fixture.group_by_artist();
    fixture.scroll(80.);
    let card = "album-card-album-4-artist-2";
    fixture.click(card);
    let top = fixture.top_of(card);
    for to_the_third_artist in [true, false] {
        let offset = fixture.scroll_place().0;
        fixture.within(library_albums_written(), |fixture| {
            let moved = with_album_four_moved(to_the_third_artist);
            fixture.change_answering_first(moved, first, |fixture| {
                assert_open_card_at(fixture, top);
            });
        });
        // The card moved down the list and back, and the grid scrolled with it.
        assert_eq!(fixture.scroll_place().0 > offset, to_the_third_artist);
    }
    fixture.finish();
}

mod the_open_album_moves_to_another_artists_group {
    use super::*;

    #[gpui::test]
    async fn as_the_rows_answer_first(_cx: &mut TestAppContext) {
        the_open_album_moves_there_and_back(First::Rows).await;
    }

    #[gpui::test]
    async fn as_the_groups_answer_first(_cx: &mut TestAppContext) {
        the_open_album_moves_there_and_back(First::Groups).await;
    }

    #[gpui::test]
    async fn as_the_place_answers_first(_cx: &mut TestAppContext) {
        the_open_album_moves_there_and_back(First::Place).await;
    }
}

/// While the card of an album that moves far down the list is in view, its
/// detail stays under it, and once the card has left, no detail shows.
#[gpui::test]
async fn the_open_album_leaves_the_loaded_rows(_cx: &mut TestAppContext) {
    const CARD: &str = "album-card-album-3-";
    let mut fixture = open_under_the_first_album(Albums::flat(60), CARD).await;
    let mut moved = Albums::flat(60);
    let third = moved.flat.remove(2);
    moved.flat.insert(45, third);
    fixture.change_place_first(moved, |fixture| {
        if fixture.bounds(CARD).is_some() {
            assert_detail_under(fixture, CARD);
        } else {
            assert_eq!(fixture.bounds("album-detail"), None);
        }
    });
    assert_eq!(fixture.bounds(CARD), None);
    assert_eq!(fixture.open_album(), Some("album-3".into()));
    fixture.finish();
}

mod a_detail_moves_with_its_rows {
    use super::*;

    /// A detail on top whose album moves far down the list keeps its old rows
    /// around it until the rows at the album's new place have loaded.
    #[gpui::test]
    async fn as_the_rows_answer_first(_cx: &mut TestAppContext) {
        detail_on_top_moves_with_its_rows(GridFixture::open(Albums::flat(60)).await, false);
    }

    #[gpui::test]
    async fn as_the_place_answers_first(_cx: &mut TestAppContext) {
        detail_on_top_moves_with_its_rows(GridFixture::open(Albums::flat(60)).await, true);
    }

    /// A failed read of the list that has answered leaves the grid waiting for its
    /// reads to agree, as before the failure.
    #[gpui::test]
    async fn after_a_failed_read_answers(_cx: &mut TestAppContext) {
        let mut fixture = GridFixture::open(Albums::flat(60)).await;
        fixture.fail_list_reads();
        fixture.change(Albums::flat(60));
        detail_on_top_moves_with_its_rows(fixture, false);
    }
}

/// `fixture` lists 60 albums.
fn detail_on_top_moves_with_its_rows(mut fixture: GridFixture, place_first: bool) {
    fixture.click("album-card-album-1-");
    let top = fixture.bounds("album-detail").expect("a detail shows").origin.y;
    fixture.scroll(f32::from(top) + 20.);
    let detail = fixture.bounds("album-detail").expect("the detail is on top");
    let below = fixture.bounds("album-card-album-4-").expect("album 4 is in view");
    let scrolled = fixture.offset();
    let mut moved = Albums::flat(60);
    let first = moved.flat.remove(0);
    moved.flat.insert(45, first);
    // Album 1 is then first in its row, above the one album 49 starts.
    let check = |fixture: &mut GridFixture| {
        assert_eq!(fixture.bounds("album-detail"), Some(detail));
        let kept =
            fixture.bounds("album-card-album-4-") == Some(below) && fixture.offset() == scrolled;
        let followed = fixture.bounds("album-card-album-49-") == Some(below);
        assert!(kept || followed, "the detail has neither its old rows nor its new ones");
    };
    if place_first {
        fixture.change_place_first(moved, check);
    } else {
        fixture.change_by_steps(moved, check);
    }
    assert_eq!(fixture.bounds("album-card-album-49-"), Some(below));
    fixture.finish();
}

/// The detail of the album open before stays while the next one reads. When
/// core can't place its card, it goes, and the grid keeps that card where it
/// is.
#[gpui::test]
async fn a_detail_that_cant_be_placed_leaves_the_grid_on_its_card(_cx: &mut TestAppContext) {
    const CARD: &str = "album-card-album-10-";
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.scroll(800.);
    fixture.click(CARD);
    let top = fixture.bounds("album-detail").expect("a detail shows").origin.y;
    fixture.scroll(f32::from(top) + 20.);
    let detail = fixture.bounds("album-detail").expect("the detail is on top");
    // The card is just above the view, where GPUI records no bounds.
    let height = fixture.bounds("album-card-album-13-").expect("album 13 is in view").size.height;
    let above = detail.origin.y - px(DETAIL_GAP) - height;
    fixture.hold_details();
    fixture.open_elsewhere("album-2");
    assert!(fixture.bounds("test-detail-album-10").is_some());
    fixture.fail_places("album-10");
    assert_eq!(fixture.bounds("album-detail"), None);
    // Wider cards, which bring the card into view from where it stands.
    fixture.change_columns(690.);
    let kept = fixture.bounds(CARD).expect("the card reaches into view").origin.y;
    assert!((kept - above).abs() <= px(1.), "the card is at {kept}, not at {above}");
    fixture.read_detail("album-2");
    assert_eq!(fixture.bounds(CARD).map(|card| card.origin.y), Some(kept));
    fixture.finish();
}

#[gpui::test]
async fn an_open_detail_is_read_and_tabbed_to_after_its_cards_row(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    // The last card of the first row.
    fixture.click("album-card-album-3-");
    let order =
        ["album-card-album-1-", "album-card-album-3-", "test-detail-close", "album-card-album-4-"];
    assert_eq!(fixture.read_order(&order), order);
    // Past the card's Options button.
    fixture.tab();
    fixture.within(WorkBudget::discrete("Tab into the open detail"), GridFixture::tab);
    assert!(fixture.detail_has_focus("album-3"));
    fixture.finish();
}
