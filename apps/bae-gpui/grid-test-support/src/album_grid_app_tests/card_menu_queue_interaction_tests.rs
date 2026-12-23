use bae_gpui_album_grid::{AlbumCardCommand, AlbumOrder, AlbumTargets};
use bae_gpui_bae_kit_services::AlbumGrouping;
use gpui::{Modifiers, TestAppContext};

use crate::grid_fixture::{press_budget, Albums, GridFixture};

const ALBUM_1: &str = "album-card-album-1-";
const ALBUM_2: &str = "album-card-album-2-";

/// The albums in the grid's order when the test's menus open.
fn targets(fixture: &GridFixture, albums: &[&str]) -> AlbumTargets {
    AlbumTargets {
        album_ids: albums.iter().map(|&album| album.into()).collect(),
        order: AlbumOrder { sort: fixture.sort(), grouping: AlbumGrouping::default() },
    }
}

/// Right-click `card` and pick the menu's line `line`.
fn pick_line(fixture: &mut GridFixture, card: &'static str, line: &'static str) {
    fixture.right_click(card);
    fixture.within(press_budget("Pick a line of a card's menu"), |fixture| {
        fixture.click(line);
    });
}

#[gpui::test]
async fn play_on_a_cards_menu(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    pick_line(&mut fixture, ALBUM_1, "menu-line-0");
    let expected = AlbumCardCommand::Play(targets(&fixture, &["album-1"]));
    assert_eq!(fixture.commands(), [expected]);
    fixture.finish();
}

#[gpui::test]
async fn add_to_queue_on_a_cards_menu(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    let control = Modifiers { control: true, ..Modifiers::none() };
    fixture.click_holding(ALBUM_1, control);
    fixture.click_holding(ALBUM_2, control);
    pick_line(&mut fixture, ALBUM_2, "menu-line-1");
    let expected = AlbumCardCommand::AddToQueue(targets(&fixture, &["album-1", "album-2"]));
    assert_eq!(fixture.commands(), [expected]);
    fixture.finish();
}

#[gpui::test]
async fn add_next_on_a_cards_menu(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    pick_line(&mut fixture, ALBUM_1, "menu-line-2");
    let expected = AlbumCardCommand::AddNext(targets(&fixture, &["album-1"]));
    assert_eq!(fixture.commands(), [expected]);
    fixture.finish();
}

#[gpui::test]
async fn the_options_button_opens_the_cards_menu(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.point_at(ALBUM_1);
    fixture.within(press_budget("Press a card's options button"), |fixture| {
        fixture.click("album-card-options-album-1-");
    });
    fixture.click("menu-line-0");
    let expected = AlbumCardCommand::Play(targets(&fixture, &["album-1"]));
    assert_eq!(fixture.commands(), [expected]);
    fixture.finish();
}
