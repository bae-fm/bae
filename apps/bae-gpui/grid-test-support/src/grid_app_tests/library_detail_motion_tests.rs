//! A detail opens and closes on the spring, and the rows below its card move
//! with it.

use gpui::{px, Pixels, TestAppContext};

use crate::grid_fixture::{Albums, GridFixture, DETAIL_HEIGHT};
use bae_gpui_work_budgets::WorkBudget;

fn open_budget() -> WorkBudget {
    WorkBudget::discrete("Open a detail on the spring")
        .allow_draws(38, "the press, core's place and a draw on each frame of the spring")
}

fn close_budget() -> WorkBudget {
    WorkBudget::discrete("Close a detail on the spring")
        .allow_draws(34, "the press and a draw on each frame of the spring")
}

/// The height of the detail `bounds`, none of which is shown once it has
/// closed.
fn height(bounds: Option<gpui::Bounds<Pixels>>) -> Pixels {
    bounds.map_or(Pixels::ZERO, |bounds| bounds.size.height)
}

/// Open the detail of `card` and close it again. The card stays where it is,
/// and the detail and the card of the next row pass through places between
/// where they start and end.
async fn opens_and_closes(scrolled: f32, card: &'static str, below: &'static str) {
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.scroll(scrolled);
    fixture.allow_motion();
    let controls = [card, below, "album-detail"];
    let start = fixture.covered(&controls);

    fixture.within(open_budget(), |fixture| {
        fixture.click_to_first_draw(card);
        let first = fixture.covered(&controls);
        assert_eq!(first[..2], start[..2], "the first draw shows the change's start");
        assert_eq!(height(first[2]), Pixels::ZERO);
        let frames = fixture.motion_frames(&controls);
        let end = frames.last().expect("the spring has frames");
        assert_eq!(height(end[2]), px(DETAIL_HEIGHT));
        let moving = frames.iter().filter(|frame| {
            height(frame[2]) > Pixels::ZERO && height(frame[2]) < px(DETAIL_HEIGHT)
        });
        assert!(moving.count() > 3, "the detail grows on the spring");
        assert!(frames.iter().all(|frame| frame[0] == start[0]), "the card stays");
        assert!(frames.iter().any(|frame| frame[1] != start[1] && frame[1] != end[1]));
    });
    let open = fixture.covered(&controls);

    fixture.within(close_budget(), |fixture| {
        fixture.click_to_first_draw(card);
        assert_eq!(height(fixture.bounds("album-detail-closing")), px(DETAIL_HEIGHT));
        let frames = fixture.motion_frames(&[card, below, "album-detail-closing"]);
        let end = frames.last().expect("the spring has frames");
        assert_eq!(end[2], None);
        assert!(frames.iter().all(|frame| frame[0] == open[0]), "the card stays");
        assert_eq!(end[1], start[1]);
        assert!(frames.iter().any(|frame| frame[1] != open[1] && frame[1] != end[1]));
    });
    fixture.finish();
}

#[gpui::test]
async fn from_the_top_of_the_list_in_the_first_row(_cx: &mut TestAppContext) {
    opens_and_closes(0., "album-card-album-1-", "album-card-album-4-").await;
}

#[gpui::test]
async fn from_the_middle_in_the_first_row(_cx: &mut TestAppContext) {
    // Three rows of three down, the fourth row is on top.
    opens_and_closes(981., "album-card-album-10-", "album-card-album-13-").await;
}
