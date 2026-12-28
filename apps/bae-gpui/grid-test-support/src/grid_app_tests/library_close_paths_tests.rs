//! A detail closes on the spring however it closes, and takes no input while it
//! does.

use bae_gpui_album_grid::{AlbumCardCommand, AlbumOrder, AlbumTargets};
use bae_gpui_bae_kit::{frame_checks, BridgeSpring};
use bae_gpui_bae_kit_services::AlbumGrouping;
use bae_gpui_test_support::shares;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use crate::{
    grid_fixture::{press_budget, spring_closing_budget, Albums, GridFixture},
    grid_motion_frame::holds,
    test_detail::DETAIL_HEIGHT,
};

#[gpui::test]
async fn the_close_button_closes_on_the_spring(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.click("album-card-album-1-");
    fixture.allow_motion();
    fixture.within(spring_closing_budget("Press the detail's close button"), |fixture| {
        fixture.click_to_first_draw("test-detail-close-album-1");
        assert_eq!(fixture.open_album(), None);
        let frames = fixture.motion();
        let shares = shares(BridgeSpring::Rows, frames.len());
        holds(frame_checks::detail_shrinks(&frames, f64::from(DETAIL_HEIGHT), &shares));
        holds(frame_checks::rows_follow_detail(&frames));
        assert_eq!(frames.last().expect("the spring has frames").closing, None);
    });
    // The button had the focus, which went back to the card: Space opens it.
    fixture.press_space();
    assert_eq!(fixture.open_album(), Some("album-1".into()));
    fixture.finish();
}

mod a_closing_details_buttons_are_turned_off {
    use super::*;

    #[gpui::test]
    async fn for_a_screen_reader(_cx: &mut TestAppContext) {
        let mut fixture = GridFixture::open(Albums::flat(6)).await;
        fixture.click("album-card-album-1-");
        assert!(!fixture.screen_reader_skips("test-detail-close"));
        fixture.allow_motion();
        fixture.click_to_first_draw("album-card-album-1-");
        assert!(fixture.screen_reader_skips("test-detail-close"));
        fixture.finish();
    }

    /// A press on the close button of a detail that closes while another opens
    /// reaches nothing, so the other stays open.
    #[gpui::test]
    async fn for_a_press(_cx: &mut TestAppContext) {
        let mut fixture = GridFixture::open(Albums::flat(9)).await;
        // Both rows and either detail are in view.
        fixture.resize_height(1000.);
        fixture.click("album-card-album-4-");
        fixture.allow_motion();
        fixture.click_to_first_draw("album-card-album-1-");
        fixture.within(press_budget("Press a closing detail's button"), |fixture| {
            fixture.click_to_first_draw("test-detail-close-album-4");
        });
        assert_eq!(fixture.open_album(), Some("album-1".into()));
        fixture.finish();
    }

    #[gpui::test]
    async fn for_the_tab_key(_cx: &mut TestAppContext) {
        let mut fixture = GridFixture::open(Albums::flat(6)).await;
        fixture.click("album-card-album-1-");
        fixture.allow_motion();
        fixture.click_to_first_draw("album-card-album-1-");
        // Back from the first card: past the closing detail, to the Options button
        // of the last card.
        fixture.within(WorkBudget::discrete("Tab past a closing detail"), GridFixture::tab_back);
        assert!(fixture.bounds("album-detail-closing").is_some());
        fixture.press_space();
        fixture.click("menu-line-0");
        let played = AlbumTargets {
            album_ids: vec!["album-6".into()],
            order: AlbumOrder { sort: fixture.sort(), grouping: AlbumGrouping::default() },
        };
        assert_eq!(fixture.commands(), [AlbumCardCommand::Play(played)]);
        fixture.finish();
    }
}

/// A detail that opens at the row edge where another still closes takes the
/// press over it.
#[gpui::test]
async fn the_open_detail_takes_a_press_over_a_closing_one(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(9)).await;
    fixture.resize_height(1000.);
    fixture.click("album-card-album-1-");
    fixture.allow_motion();
    fixture.click_to_first_draw("album-card-album-4-");
    fixture.click_to_first_draw("album-card-album-2-");
    // Far enough open to show its close button, with the first still closing.
    (0..5).for_each(|_| fixture.frame());
    assert!(fixture.bounds("album-detail-closing").is_some());
    fixture.within(press_budget("Press the open detail's close button"), |fixture| {
        fixture.click_to_first_draw("test-detail-close-album-2");
    });
    assert_eq!(fixture.open_album(), None);
    fixture.finish();
}

#[gpui::test]
async fn a_detail_opened_again_has_its_buttons_turned_on(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    // The last card of its row, so Tab goes from its Options button into the detail.
    let card = "album-card-album-3-";
    fixture.click(card);
    fixture.allow_motion();
    fixture.click_to_first_draw(card);
    assert!(fixture.bounds("album-detail-closing").is_some());
    fixture.within(press_budget("Press the closing detail's card"), |fixture| {
        fixture.click_to_first_draw(card);
    });
    assert_eq!(fixture.open_album(), Some("album-3".into()));
    assert_eq!(fixture.bounds("album-detail-closing"), None);
    // Past the card's Options button.
    fixture.tab();
    fixture.tab();
    assert!(fixture.detail_has_focus("album-3"));
    fixture.within(press_budget("Press the detail's close button"), |fixture| {
        fixture.click_to_first_draw("test-detail-close-album-3");
    });
    assert_eq!(fixture.open_album(), None);
    fixture.finish();
}

/// A menu that the detail opened can outlive its album, and closing the menu
/// during the close leaves the detail alone.
#[gpui::test]
async fn a_menu_closed_during_a_close_gives_the_detail_no_focus(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.click("album-card-album-1-");
    fixture.allow_motion();
    fixture.right_click("test-detail-close-album-1");
    let mut left = Albums::flat(6);
    left.flat.remove(0);
    fixture.change_to_first_draw(left);
    fixture.within(WorkBudget::discrete("Close a menu over a closing detail"), GridFixture::escape);
    assert!(fixture.bounds("album-detail-closing").is_some());
    assert_eq!(fixture.bounds("menu-line-0"), None);
    assert!(!fixture.detail_has_focus("album-1"));
    fixture.finish();
}

#[gpui::test]
async fn closing_with_reduced_motion_gives_the_focus_back_to_the_card(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.click("album-card-album-1-");
    fixture.within(press_budget("Press the detail's close button"), |fixture| {
        fixture.click("test-detail-close-album-1");
    });
    assert_eq!(fixture.bounds("album-detail-closing"), None);
    fixture.press_space();
    assert_eq!(fixture.open_album(), Some("album-1".into()));
    fixture.finish();
}
