use bae_gpui_album_grid::AlbumCardCommand;
use bae_gpui_bae_kit_services::{AlbumCard, AlbumGrouping};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, AccessibleAction, Modifiers, TestAppContext};

use crate::{
    grid_fixture::{
        album, grouping_budget, opening_budget, press_budget, scroll_budget, shaped_cards, Albums,
        GridFixture,
    },
    grid_motion_frame::{album_stays, regroup},
};

const ALBUM_1: &str = "album-card-album-1-";
const ALBUM_2: &str = "album-card-album-2-";

/// Ctrl-click `card`, and give how many cards' words the click shaped.
fn pick(fixture: &mut GridFixture, card: &'static str) -> usize {
    shaped_cards(&fixture.within(press_budget("Ctrl-click a card"), |fixture| {
        fixture.click_holding(card, Modifiers::control());
    }))
}

#[gpui::test]
async fn command_click_picks_a_card(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    assert_eq!(pick(&mut fixture, ALBUM_2), 0);
    assert_eq!(fixture.open_album(), None);
    assert_eq!(fixture.cards_shown_picked(), ["Album 2"]);
    fixture.finish();
}

#[gpui::test]
async fn command_click_unpicks_a_card(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    pick(&mut fixture, ALBUM_1);
    pick(&mut fixture, ALBUM_2);
    assert_eq!(pick(&mut fixture, ALBUM_1), 0);
    assert_eq!(fixture.cards_shown_picked(), ["Album 2"]);
    fixture.finish();
}

#[gpui::test]
async fn shift_click_picks_the_cards_between(_cx: &mut TestAppContext) {
    let between = vec!["album-1".into(), "album-2".into(), "album-3".into()];
    let mut fixture = GridFixture::open_ranging(Albums::flat(6), between).await;
    pick(&mut fixture, ALBUM_1);
    let shift =
        press_budget("Shift-click a card").allow_draws(5, "a press's four draws and core's range");
    let work = fixture.within(shift, |fixture| {
        fixture.click_holding("album-card-album-3-", Modifiers::shift());
    });
    assert_eq!(shaped_cards(&work), 0);
    let card = |id: &str| AlbumCard { album_id: id.into(), section_id: None };
    let range = format!(
        "{:?}, {:?}, {:?}, {:?}",
        fixture.sort(),
        AlbumGrouping { by_artist: false },
        card("album-1"),
        card("album-3"),
    );
    assert_eq!(fixture.line.arguments("album_ids_between"), [range]);
    assert_eq!(fixture.cards_shown_picked(), ["Album 1", "Album 2", "Album 3"]);
    fixture.finish();
}

#[gpui::test]
async fn a_press_opens_the_album_and_ends_the_picks(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    pick(&mut fixture, ALBUM_1);
    fixture.within(opening_budget("Press a card"), |fixture| fixture.click(ALBUM_2));
    assert_eq!(fixture.open_album(), Some("album-2".into()));
    assert_eq!(fixture.cards_shown_picked(), Vec::<String>::new());
    fixture.finish();
}

/// A card's press picks while Ctrl or Shift is down, and a screen reader's users hold both as
/// they work it.
#[gpui::test]
async fn a_screen_reader_opens_and_closes_a_card_with_ctrl_down(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.window.activate_accessibility();
    fixture.settle();
    fixture.window.visual.simulate_modifiers_change(Modifiers::control());
    fixture.within(opening_budget("Expand a card"), |fixture| {
        fixture.screen_reader_asks(ALBUM_1, AccessibleAction::Expand);
    });
    assert_eq!(fixture.open_album(), Some("album-1".into()));
    assert_eq!(fixture.cards_shown_picked(), Vec::<String>::new());
    fixture.within(opening_budget("Collapse the open card"), |fixture| {
        fixture.screen_reader_asks(ALBUM_1, AccessibleAction::Collapse);
    });
    assert_eq!(fixture.open_album(), None);
    assert_eq!(fixture.cards_shown_picked(), Vec::<String>::new());
    fixture.finish();
}

#[gpui::test]
async fn an_album_opened_elsewhere_ends_the_picks(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.click(ALBUM_1);
    fixture.click(ALBUM_1);
    assert_eq!(fixture.open_album(), None);
    fixture.click_holding(ALBUM_2, Modifiers::control());
    let opened = WorkBudget::discrete("Open an album from elsewhere")
        .allow_draws(2, "the card that the open album unpicks and the list's rows for its card");
    fixture.within(opened, |fixture| fixture.open_elsewhere("album-1"));
    assert_eq!(fixture.cards_shown_picked(), Vec::<String>::new());
    fixture.finish();
}

const ALBUM_1_BY_ARTIST_1: &str = "album-card-album-1-artist-1";
const ALBUM_1_BY_ARTIST_2: &str = "album-card-album-1-artist-2";

/// A grid grouped by artist, tall enough for two artists' rows.
async fn grouped_by_artist(albums: Albums) -> GridFixture {
    let mut fixture = GridFixture::open(albums).await;
    fixture.window.resize(size(px(800.), px(900.)));
    fixture.group_by_artist();
    fixture
}

#[gpui::test]
async fn the_open_card_closes_after_grouping(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[2, 2])).await;
    fixture.within(opening_budget("Press a card"), |fixture| fixture.click(ALBUM_1));
    fixture.assert_shows_open(&[ALBUM_1]);
    let regroup = grouping_budget()
        .allow_draws(7, "grouping's six draws and the list's rows for the open album's card");
    fixture.within(regroup, |fixture| fixture.group_by_artist());
    fixture.assert_shows_open(&[ALBUM_1_BY_ARTIST_1]);
    fixture.within(opening_budget("Press the open card"), |fixture| {
        fixture.click(ALBUM_1_BY_ARTIST_1);
    });
    assert_eq!(fixture.open_album(), None);
    fixture.assert_shows_open(&[]);
    fixture.finish();
}

/// Albums 7 to 12 come first when grouped by artist, and last when flat.
fn grouped_the_other_way_round() -> Albums {
    let of = |numbers: std::ops::RangeInclusive<usize>, artist: &str| {
        numbers.map(|number| album(number, artist)).collect::<Vec<_>>()
    };
    let (first, second) = (of(7..=12, "artist-1"), of(1..=6, "artist-2"));
    Albums {
        flat: second.iter().chain(&first).cloned().collect(),
        groups: vec![("artist-1".into(), first), ("artist-2".into(), second)],
    }
}

/// The open album's card is off screen and core places it after the card on
/// top, so the grid keeps the flat rows, unmoved, until it has both places.
#[gpui::test]
async fn regrouping_with_an_album_open_scrolls_once(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(grouped_the_other_way_round()).await;
    fixture.click(ALBUM_1);
    fixture.scroll(400.);
    fixture.scroll(10_000.);
    let top = fixture.bounds("album-card-album-7-").expect("album 7 is in view").origin.y;
    let scrolled = fixture.offset();
    let regroup = grouping_budget().allow_draws(
        9,
        "grouping's six draws, core's place of the open album's card, the list's rows at the \
         positions the card on top moves to, and the list's rows for the open album's card",
    );
    fixture.within(regroup, |fixture| fixture.group_by_artist());
    assert_ne!(fixture.offset(), scrolled);
    let after = fixture.bounds("album-card-album-7-artist-1").expect("album 7 is in view");
    assert_eq!(after.origin.y, top);
    fixture.finish();
}

/// A drag of the scroll bar's thumb moves further than the view in one step,
/// to rows the grid has not drawn yet.
#[gpui::test]
async fn group_by_artist_after_a_jump_keeps_the_top_album(_cx: &mut TestAppContext) {
    const FLAT: &str = "album-card-album-7-";
    const GROUPED: &str = "album-card-album-7-artist-1";
    let mut fixture = GridFixture::open(grouped_the_other_way_round()).await;
    fixture.scroll(10_000.);
    let top = fixture.top_of(FLAT);
    let budget = grouping_budget().allow_draws(
        7,
        "grouping's six draws and the list's rows at the positions the card on top moves to",
    );
    let (before, frames) = regroup(&mut fixture, true, budget);
    album_stays(&frames, &before, FLAT);
    assert_eq!(fixture.top_of(GROUPED), top);
    fixture.finish();
}

/// Album 1 is credited to both artists, so each artist's group has its card.
fn shared_by_two_artists() -> Albums {
    Albums {
        flat: vec![album(1, "artist-1"), album(2, "artist-2")],
        groups: vec![
            ("artist-1".into(), vec![album(1, "artist-1")]),
            ("artist-2".into(), vec![album(1, "artist-1"), album(2, "artist-2")]),
        ],
    }
}

#[gpui::test]
async fn an_album_of_two_artists_shows_open_on_one_card(_cx: &mut TestAppContext) {
    let mut fixture = grouped_by_artist(shared_by_two_artists()).await;
    fixture.open_elsewhere("album-1");
    fixture.assert_shows_open(&[ALBUM_1_BY_ARTIST_1]);
    fixture.within(opening_budget("Press the album's other card"), |fixture| {
        fixture.click(ALBUM_1_BY_ARTIST_2);
    });
    assert_eq!(fixture.open_album(), Some("album-1".into()));
    fixture.assert_shows_open(&[ALBUM_1_BY_ARTIST_2]);
    fixture.within(opening_budget("Press the open card"), |fixture| {
        fixture.click(ALBUM_1_BY_ARTIST_2);
    });
    assert_eq!(fixture.open_album(), None);
    fixture.finish();
}

/// Core has yet to place the album's other card as the person presses it. The list's window
/// marks the card's row before that, which moves the detail and the card shown open together.
#[gpui::test]
async fn the_detail_stays_under_its_card_until_the_other_is_placed(_cx: &mut TestAppContext) {
    let mut fixture = grouped_by_artist(shared_by_two_artists()).await;
    fixture.within(opening_budget("Press a card"), |fixture| {
        fixture.click(ALBUM_1_BY_ARTIST_1);
    });
    let under_first = fixture.bounds("album-detail").expect("a detail shows");
    // Turning the screen reader on draws the window, before the press's budget counts.
    fixture.assert_shows_open(&[ALBUM_1_BY_ARTIST_1]);
    fixture.within(opening_budget("Press the album's other card"), |fixture| {
        fixture.window.click(ALBUM_1_BY_ARTIST_2);
        assert_eq!(fixture.bounds("album-detail"), Some(under_first));
        fixture.assert_drew_open(&[ALBUM_1_BY_ARTIST_1]);
        while fixture.line.hand_on("subscribe_list_view") {
            fixture.window.visual.run_until_parked();
        }
        fixture.assert_drew_open(&[ALBUM_1_BY_ARTIST_2]);
        fixture.settle();
    });
    let card = fixture.bounds(ALBUM_1_BY_ARTIST_2).expect("the other card is in view");
    let under_second = fixture.bounds("album-detail").expect("a detail shows");
    assert!(under_second.top() > under_first.top());
    assert!(under_second.top() >= card.bottom());
    fixture.finish();
}

/// Album 1 is credited to both artists, with thirty albums of the first between its two cards.
fn shared_by_artists_far_apart() -> Albums {
    let first: Vec<_> = (1..=31).map(|number| album(number, "artist-1")).collect();
    Albums {
        flat: first.clone(),
        groups: vec![("artist-1".into(), first), ("artist-2".into(), vec![album(1, "artist-1")])],
    }
}

/// With the open card far below the view, the last group the list's window names is the first
/// artist's, which doesn't make that artist's card of the album the open one.
#[gpui::test]
async fn the_other_card_stays_closed_while_the_open_one_is_out_of_view(_cx: &mut TestAppContext) {
    let mut fixture = grouped_by_artist(shared_by_artists_far_apart()).await;
    fixture.scroll(10_000.);
    fixture.within(opening_budget("Press a card"), |fixture| {
        fixture.click(ALBUM_1_BY_ARTIST_2);
    });
    fixture.assert_shows_open(&[ALBUM_1_BY_ARTIST_2]);
    fixture.within(scroll_budget(), |fixture| fixture.scroll(-10_000.));
    assert!(fixture.bounds(ALBUM_1_BY_ARTIST_1).is_some());
    fixture.assert_shows_open(&[]);
    fixture.finish();
}

#[gpui::test]
async fn the_open_card_follows_its_album_to_another_artist(_cx: &mut TestAppContext) {
    let mut fixture = grouped_by_artist(Albums::grouped(&[2, 1])).await;
    fixture.click(ALBUM_1_BY_ARTIST_1);
    fixture.assert_shows_open(&[ALBUM_1_BY_ARTIST_1]);
    fixture.change(Albums {
        flat: vec![album(2, "artist-1"), album(1, "artist-2"), album(3, "artist-2")],
        groups: vec![
            ("artist-1".into(), vec![album(2, "artist-1")]),
            ("artist-2".into(), vec![album(1, "artist-2"), album(3, "artist-2")]),
        ],
    });
    fixture.assert_shows_open(&[ALBUM_1_BY_ARTIST_2]);
    fixture.within(opening_budget("Press the moved card"), |fixture| {
        fixture.click(ALBUM_1_BY_ARTIST_2);
    });
    assert_eq!(fixture.open_album(), None);
    fixture.finish();
}

#[gpui::test]
async fn delete_album_on_a_cards_menu_asks_first(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.within(press_budget("Right-click a card"), |fixture| {
        fixture.right_click(ALBUM_1);
    });
    fixture.within(press_budget("Pick Delete"), |fixture| fixture.click("menu-line-4"));
    assert_eq!(fixture.commands(), [AlbumCardCommand::Delete("album-1".into())]);
    fixture.finish();
}
