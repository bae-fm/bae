use gpui::{Modifiers, TestAppContext};

use crate::grid_fixture::{Albums, GridFixture};

fn control() -> Modifiers {
    Modifiers { control: true, ..Modifiers::none() }
}

const ALBUM_1: &str = "album-card-album-1-";
const ALBUM_2: &str = "album-card-album-2-";

#[gpui::test]
async fn command_click_picks_a_card(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.click_holding(ALBUM_2, control());
    assert_eq!(fixture.picked(), ["album-2"]);
    assert_eq!(fixture.read(|cx| fixture.ui.read(cx).album_request()), None);
    fixture.finish();
}

#[gpui::test]
async fn command_click_unpicks_a_card(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.click_holding(ALBUM_1, control());
    fixture.click_holding(ALBUM_2, control());
    fixture.click_holding(ALBUM_1, control());
    assert_eq!(fixture.picked(), ["album-2"]);
    fixture.finish();
}

#[gpui::test]
async fn shift_click_picks_the_cards_between(_cx: &mut TestAppContext) {
    let between = vec!["album-1".into(), "album-2".into(), "album-3".into()];
    let mut fixture = GridFixture::open_ranging(Albums::flat(6), between).await;
    fixture.click_holding(ALBUM_1, control());
    fixture.click_holding("album-card-album-3-", Modifiers::shift());
    assert_eq!(fixture.picked(), ["album-1", "album-2", "album-3"]);
    let ranges: Vec<_> =
        fixture.line.calls().into_iter().filter(|call| call.name == "album_ids_between").collect();
    assert_eq!(ranges.len(), 1);
    fixture.click(ALBUM_2);
    assert_eq!(fixture.picked(), Vec::<String>::new());
    assert_eq!(
        fixture.read(|cx| fixture.ui.read(cx).album_request().map(|request| request.album_id)),
        Some("album-2".into())
    );
    fixture.finish();
}
