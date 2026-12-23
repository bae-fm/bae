use bae_gpui_album_grid::AlbumCardCommand;
use gpui::{Modifiers, TestAppContext};

use crate::grid_fixture::{press_budget, Albums, GridFixture};

fn control() -> Modifiers {
    Modifiers { control: true, ..Modifiers::none() }
}

const ALBUM_1: &str = "album-card-album-1-";
const ALBUM_2: &str = "album-card-album-2-";

fn pick(fixture: &mut GridFixture, card: &'static str) {
    fixture.within(press_budget("Ctrl-click a card"), |fixture| {
        fixture.click_holding(card, control());
    });
}

fn open_album(fixture: &GridFixture) -> Option<String> {
    fixture.read(|cx| fixture.ui.read(cx).album_request().map(|request| request.album_id))
}

#[gpui::test]
async fn command_click_picks_a_card(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    pick(&mut fixture, ALBUM_2);
    assert_eq!(open_album(&fixture), None);
    assert_eq!(fixture.cards_shown_picked(), ["Album 2"]);
    fixture.finish();
}

#[gpui::test]
async fn command_click_unpicks_a_card(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    pick(&mut fixture, ALBUM_1);
    pick(&mut fixture, ALBUM_2);
    pick(&mut fixture, ALBUM_1);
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
    fixture.within(shift, |fixture| {
        fixture.click_holding("album-card-album-3-", Modifiers::shift());
    });
    let ranges: Vec<_> =
        fixture.line.calls().into_iter().filter(|call| call.name == "album_ids_between").collect();
    assert_eq!(ranges.len(), 1);
    assert_eq!(fixture.cards_shown_picked(), ["Album 1", "Album 2", "Album 3"]);
    fixture.finish();
}

#[gpui::test]
async fn a_press_opens_the_album_and_ends_the_picks(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    pick(&mut fixture, ALBUM_1);
    fixture.within(press_budget("Press a card"), |fixture| fixture.click(ALBUM_2));
    assert_eq!(open_album(&fixture), Some("album-2".into()));
    assert_eq!(fixture.cards_shown_picked(), Vec::<String>::new());
    fixture.finish();
}

#[gpui::test]
async fn an_album_opened_elsewhere_ends_the_picks(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.click(ALBUM_1);
    fixture.click(ALBUM_1);
    assert_eq!(open_album(&fixture), None);
    fixture.click_holding(ALBUM_2, control());
    fixture.open_elsewhere("album-1");
    assert_eq!(fixture.cards_shown_picked(), Vec::<String>::new());
    fixture.finish();
}

#[gpui::test]
async fn the_open_card_closes_after_grouping(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[2, 2])).await;
    fixture.click(ALBUM_1);
    fixture.group_by_artist(true);
    fixture.click("album-card-album-1-artist-1");
    assert_eq!(open_album(&fixture), None);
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
