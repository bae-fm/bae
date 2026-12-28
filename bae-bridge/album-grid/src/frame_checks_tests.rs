use bae_bridge_motion::{BridgeFrame, BridgeFrameItem, BridgeRect};

use crate::{
    frame_checks::{
        arrivals_move_up, cards_in_own_rows, detail_grows, detail_shrinks, detail_stays,
        heading_follows_card, regroup_shows_one_grid, rows_follow_detail,
    },
    BridgeAlbumGridFrame,
};

fn rect(left: f64, top: f64, width: f64, height: f64) -> BridgeRect {
    BridgeRect { left, top, width, height }
}

/// A frame of an 800 by 600 view that draws the `cards`, each a 200 point
/// square at its left and top.
fn frame(cards: &[(&str, f64, f64)]) -> BridgeAlbumGridFrame {
    let items = cards
        .iter()
        .map(|(name, left, top)| {
            let card = BridgeFrameItem { rect: rect(*left, *top, 200., 200.), opacity: 1. };
            (name.to_string(), card)
        })
        .collect();
    BridgeAlbumGridFrame {
        view: BridgeFrame {
            offset: 0.,
            content_height: 900.,
            view_width: 800.,
            view_height: 600.,
            items,
        },
        detail: None,
        closing: None,
        heading: None,
    }
}

/// A frame with one card at the top and, under it, a detail of `height` with
/// the next row `gap` points under its foot.
fn open(height: f64, gap: f64) -> BridgeAlbumGridFrame {
    let mut frame = frame(&[("a", 16., 0.), ("b", 16., 216. + height + gap)]);
    frame.detail = Some(rect(16., 216., 768., height));
    frame
}

#[test]
fn cards_stay_in_their_own_rows() {
    let apart = frame(&[("a", 0., 0.), ("b", 232., 0.)]);
    assert_eq!(cards_in_own_rows(&[apart]), [""; 0]);
    let over = frame(&[("a", 0., 0.), ("b", 100., 0.)]);
    assert_eq!(cards_in_own_rows(&[over]), ["frame 0: b over a"]);
}

/// A frame whose open detail is `height` tall.
fn opening(height: f64) -> BridgeAlbumGridFrame {
    open(height, 32.)
}

#[test]
fn the_opening_detail_follows_the_spring() {
    let shares = [0., 0.25, 0.75, 1.006, 1.];
    let frames = [frame(&[]), opening(50.), opening(150.), opening(201.2), opening(200.)];
    assert_eq!(detail_grows(&frames, 200., &shares), [""; 0]);
    // A display that drew one frame on the way, and one that drew none.
    let in_two_steps = [frame(&[]), opening(297.), opening(506.)];
    assert_eq!(detail_grows(&in_two_steps, 506., &[0., 0.587, 1.]), [""; 0]);
    assert_eq!(detail_grows(&[frame(&[]), opening(506.)], 506., &[0., 1.]), [""; 0]);
}

#[test]
fn an_opening_detail_off_the_spring_is_found() {
    let jumps = [frame(&[]), opening(200.), opening(200.)];
    assert_eq!(
        detail_grows(&jumps, 200., &[0., 0.5, 1.]),
        ["frame 1: the detail is 200 tall at 0.5 of the way, not 100"]
    );
    let behind = [opening(50.), opening(100.), opening(200.)];
    assert_eq!(detail_grows(&behind, 200., &[0.25, 0.75, 1.]).len(), 1);
    let stays_shut = [frame(&[]), frame(&[])];
    assert_eq!(detail_grows(&stays_shut, 200., &[0., 1.]).len(), 1);
}

#[test]
fn the_detail_needs_a_share_for_each_frame() {
    assert_eq!(detail_grows(&[opening(200.)], 200., &[0., 1.]), ["2 shares for 1 frames"]);
    assert_eq!(detail_shrinks(&[], 200., &[]), ["no frame shows the detail's change"]);
}

#[test]
fn rows_follow_the_detail() {
    assert_eq!(rows_follow_detail(&[open(0., 16.), open(100., 24.), open(200., 32.)]), [""; 0]);
    assert_eq!(rows_follow_detail(&[open(100., -10.)]).len(), 1);
    assert_eq!(rows_follow_detail(&[open(100., 90.)]).len(), 1);
}

/// A frame with a closing detail of `height`.
fn closing(height: f64) -> BridgeAlbumGridFrame {
    let mut frame = open(height, 32.);
    frame.closing = frame.detail.take();
    frame
}

#[test]
fn the_closing_detail_follows_the_spring() {
    // Open before the change, then closing, then gone as the spring passes its end.
    let frames =
        [open(200., 32.), closing(150.), closing(50.), frame(&[]), closing(1.), frame(&[])];
    assert_eq!(detail_shrinks(&frames, 200., &[0., 0.25, 0.75, 1.006, 0.999, 1.]), [""; 0]);
    let in_one_step = [open(200., 32.), closing(80.), frame(&[])];
    assert_eq!(detail_shrinks(&in_one_step, 200., &[0., 0.6, 1.]), [""; 0]);
}

#[test]
fn a_closing_detail_off_the_spring_is_found() {
    let jumps = [open(200., 32.), frame(&[]), frame(&[])];
    assert_eq!(
        detail_shrinks(&jumps, 200., &[0., 0.5, 1.]),
        ["frame 1: the detail is 0 tall at 0.5 of the way, not 100"]
    );
    let grows = [closing(120.), closing(160.), closing(40.), frame(&[])];
    assert_eq!(detail_shrinks(&grows, 200., &[0.4, 0.5, 0.8, 1.]).len(), 1);
}

/// The grid's spring passes the end of a height it moves by 0.6%.
#[test]
fn a_tall_detail_stays_as_the_spring_passes_its_end() {
    let (shut, tall) = (open(0., 16.), open(672., 32.));
    assert_eq!(detail_stays(&[open(676., 32.)], &shut, &tall), [""; 0]);
    assert_eq!(detail_stays(&[open(680., 32.)], &shut, &tall).len(), 1);
}

#[test]
fn the_detail_stays() {
    let before = open(200., 32.);
    let taller = open(300., 32.);
    assert_eq!(detail_stays(&[open(250., 32.)], &before, &taller), [""; 0]);
    assert_eq!(detail_stays(&[closing(100.)], &before, &frame(&[])), [""; 0]);
    let mut two = open(200., 32.);
    two.closing = two.detail;
    let wrong = [frame(&[]), two, closing(200.), open(100., 32.)];
    assert_eq!(detail_stays(&wrong, &before, &before).len(), 4);
}

/// A detail closes, and the rows under it move up 400 points, the card `b` from
/// below the view.
#[test]
fn arriving_cards_move_up() {
    let mut before = frame(&[("a", 0., 0.)]);
    before.view.content_height = 1300.;
    let after = frame(&[("a", 0., 0.), ("b", 232., 400.)]);
    let at = |top| frame(&[("a", 0., 0.), ("b", 232., top)]);
    let on_the_way = [before.clone(), before.clone(), at(500.), after.clone()];
    let shares = [0., 0.25, 0.75, 1.];
    assert_eq!(arrivals_move_up(&on_the_way, &before, &after, &shares), [""; 0]);
    // A display that drew no frame on the way.
    let there = [after.clone()];
    assert_eq!(arrivals_move_up(&there, &before, &after, &[1.]), [""; 0]);
    assert_eq!(arrivals_move_up(&there, &before, &after, &[0.75]).len(), 1);
    let pops_in = [before.clone(), before.clone(), after.clone()];
    let problems = arrivals_move_up(&pops_in, &before, &after, &[0., 0.75, 1.]);
    assert_eq!(problems.len(), 1);
    assert!(problems[0].starts_with("frame 1: b is not drawn at 0.75 of the way"));
    assert_eq!(
        arrivals_move_up(std::slice::from_ref(&before), &before, &after, &[0.]),
        ["no frame draws b, which arrives"]
    );
}

#[test]
fn a_regroup_shows_the_old_grid_or_the_new() {
    let before = frame(&[("a", 0., 0.), ("b", 232., 0.)]);
    let after = frame(&[("a", 232., 0.), ("b", 0., 0.)]);
    assert_eq!(regroup_shows_one_grid(&[before.clone(), after.clone()], &before, &after), [""; 0]);
    let mixed = frame(&[("a", 0., 0.), ("b", 0., 0.)]);
    assert_eq!(
        regroup_shows_one_grid(&[mixed], &before, &after),
        ["frame 0 does not show the old grid nor the new"]
    );
    assert_eq!(
        regroup_shows_one_grid(&[after.clone(), before.clone()], &before, &after),
        ["frame 1 does not show the new grid"]
    );
}

#[test]
fn the_heading_follows_the_card() {
    let at = |card, heading| {
        let mut frame = frame(&[("a", card, 100.)]);
        frame.heading = Some(rect(heading, 0., 300., 40.));
        frame
    };
    let after = at(100., 104.);
    assert_eq!(heading_follows_card(&[at(0., 4.), at(50., 54.)], "a", &after), [""; 0]);
    assert_eq!(heading_follows_card(&[at(50., 104.)], "a", &after).len(), 1);
    assert_eq!(heading_follows_card(&[frame(&[("a", 0., 100.)])], "a", &after).len(), 1);
}
