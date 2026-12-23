use gpui::TestAppContext;

use crate::grid_fixture::{scroll_budget, Albums, GridFixture};

#[gpui::test]
async fn unread_places_show_placeholders(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(100)).await;
    assert!(fixture.bounds("album-card-placeholder-99").is_none());
    fixture.within(scroll_budget(), |fixture| {
        fixture.scroll_before_answers(1_000_000.);
        assert!(fixture.bounds("album-card-placeholder-99").is_some());
        fixture.settle();
    });
    assert!(fixture.bounds("album-card-placeholder-99").is_none());
    assert!(fixture.bounds("album-card-album-100-").is_some());
    fixture.finish();
}
