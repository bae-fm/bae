use gpui::{Pixels, TestAppContext};

use crate::grid_fixture::{Albums, GridFixture};

const FIRST: &str = "artist-group-pinned-artist-1";
const SECOND: &str = "artist-group-pinned-artist-2";
const NEXT_HEADING: &str = "artist-group-heading-artist-2";

#[gpui::test]
async fn stays_and_is_pushed(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::grouped(&[9, 9])).await;
    fixture.group_by_artist(true);
    fixture.scroll(700.);
    assert_eq!(fixture.bounds(FIRST).expect("the strip stays").origin.y, Pixels::ZERO);
    let next = fixture.bounds(NEXT_HEADING).expect("the next heading is in view");
    fixture.scroll(f32::from(next.origin.y) - 10.);
    let pushed = fixture.bounds(FIRST).expect("the strip shows while it is pushed");
    let next = fixture.bounds(NEXT_HEADING).expect("the next heading is in view");
    assert!(pushed.origin.y < Pixels::ZERO);
    assert_eq!(pushed.bottom(), next.origin.y);
    fixture.scroll(20.);
    assert!(fixture.bounds(FIRST).is_none());
    assert_eq!(fixture.bounds(SECOND).expect("the next strip pins").origin.y, Pixels::ZERO);
    fixture.finish();
}
