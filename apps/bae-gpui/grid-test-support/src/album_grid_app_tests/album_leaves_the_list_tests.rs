use gpui::TestAppContext;

use crate::grid_fixture::{Albums, GridFixture};

#[gpui::test]
async fn the_open_albums_detail_closes(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.click("album-card-album-1-");
    assert!(fixture.bounds("album-detail").is_some());
    let mut left = Albums::flat(6);
    left.flat.remove(0);
    fixture.change(left);
    assert_eq!(fixture.bounds("album-detail"), None);
    let open = fixture.read(|cx| fixture.ui.read(cx).album_request());
    assert_eq!(open.map(|request| request.album_id), None);
    fixture.finish();
}
