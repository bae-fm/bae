use crate::{
    frame_checks::{
        arrivals_move_up, cards_follow_path, cards_in_own_rows, cards_paint,
        detail_moves_its_height, detail_shrinks, detail_stays, heading_follows_card,
        held_card_stays, regroup_shows_one_grid, rest_moves_nothing, rows_follow_detail,
        scroll_inside_content,
    },
    BridgeAlbumGridFrame, BridgeAlbumGridFrameCard, BridgeAlbumGridRect,
};

fn rect(left: f64, top: f64, width: f64, height: f64) -> BridgeAlbumGridRect {
    BridgeAlbumGridRect { left, top, width, height }
}

/// A frame of an 800 by 600 view that draws the `cards`, each a 200 point
/// square at its left and top.
fn frame(cards: &[(&str, f64, f64)]) -> BridgeAlbumGridFrame {
    BridgeAlbumGridFrame {
        offset: 0.,
        content_height: 900.,
        view_width: 800.,
        view_height: 600.,
        cards: cards
            .iter()
            .map(|(name, left, top)| {
                let card =
                    BridgeAlbumGridFrameCard { rect: rect(*left, *top, 200., 200.), opacity: 1. };
                (name.to_string(), card)
            })
            .collect(),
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
fn the_scroll_stays_inside_the_content() {
    let at = |offset| BridgeAlbumGridFrame { offset, ..frame(&[]) };
    assert_eq!(scroll_inside_content(&[at(0.), at(300.)]), [""; 0]);
    assert_eq!(scroll_inside_content(&[at(-1.), at(301.)]).len(), 2);
}

#[test]
fn cards_stay_in_their_own_rows() {
    let apart = frame(&[("a", 0., 0.), ("b", 232., 0.)]);
    assert_eq!(cards_in_own_rows(&[apart]), [""; 0]);
    let over = frame(&[("a", 0., 0.), ("b", 100., 0.)]);
    assert_eq!(cards_in_own_rows(&[over]), ["frame 0: b over a"]);
}

#[test]
fn the_held_card_stays() {
    let at = |top| frame(&[("a", 0., top)]);
    let (before, after) = (at(100.), at(140.));
    assert_eq!(held_card_stays(&[at(120.)], "a", &before, &after), [""; 0]);
    assert_eq!(held_card_stays(&[at(90.)], "a", &before, &after).len(), 1);
    assert_eq!(held_card_stays(&[frame(&[])], "a", &before, &after), ["frame 0: a is out of view"]);
}

#[test]
fn cards_follow_the_path_as_far_as_the_motion_has_come() {
    let at = |left| frame(&[("a", left, 0.)]);
    let (before, after) = (at(0.), at(100.));
    let frames = [at(25.), at(75.)];
    assert_eq!(cards_follow_path(&frames, &before, &after, &[0.25, 0.75]), [""; 0]);
    let jumps = [at(100.), at(100.)];
    assert_eq!(cards_follow_path(&jumps, &before, &after, &[0.25, 0.75]).len(), 2);
    let lost = [frame(&[])];
    assert_eq!(cards_follow_path(&lost, &before, &after, &[0.5]), ["frame 0: a is not drawn"]);
}

#[test]
fn the_detail_moves_its_height() {
    let frames = [open(50., 20.), open(150., 28.), open(200., 32.)];
    assert_eq!(detail_moves_its_height(&frames, 200.), [""; 0]);
    let jumps = [open(200., 32.), open(200., 32.)];
    assert_eq!(detail_moves_its_height(&jumps, 200.).len(), 1);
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
fn the_closing_detail_shrinks_on_the_way() {
    let frames = [closing(160.), closing(120.), closing(80.), closing(40.), frame(&[])];
    assert_eq!(detail_shrinks(&frames, 200.), [""; 0]);
    // A screen that drew few frames shows fewer of the spring's heights.
    let in_two_steps = [closing(120.), closing(40.), closing(40.), frame(&[])];
    assert_eq!(detail_shrinks(&in_two_steps, 200.), [""; 0]);
    let in_one_step = [closing(120.), closing(120.), frame(&[])];
    assert_eq!(detail_shrinks(&in_one_step, 200.).len(), 1);
    let grows = [closing(120.), closing(160.), closing(40.), frame(&[])];
    assert_eq!(detail_shrinks(&grows, 200.).len(), 1);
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

#[test]
fn arriving_cards_move_up() {
    let before = frame(&[("a", 0., 0.)]);
    let after = frame(&[("a", 0., 0.), ("b", 232., 0.)]);
    let on_the_way = [frame(&[("a", 0., 0.), ("b", 232., 90.)]), after.clone()];
    assert_eq!(arrivals_move_up(&on_the_way, &before, &after), [""; 0]);
    let there = [after.clone()];
    assert_eq!(arrivals_move_up(&there, &before, &after), ["b first shows at 0"]);
}

#[test]
fn cards_paint_as_at_rest() {
    let rest = frame(&[("a", 0., 0.)]);
    assert_eq!(cards_paint(std::slice::from_ref(&rest), &rest), [""; 0]);
    let mut faded = rest.clone();
    faded.cards.get_mut("a").expect("the frame draws a").opacity = 0.5;
    assert_eq!(cards_paint(&[faded], &rest), ["frame 0: a paints 0.5"]);
}

#[test]
fn nothing_moves_as_a_motion_rests() {
    let at = |top| frame(&[("a", 0., top)]);
    assert_eq!(rest_moves_nothing(&[at(40.), at(1.), at(0.)]), [""; 0]);
    assert_eq!(rest_moves_nothing(&[at(40.), at(10.), at(0.)]), ["a moves 10 as it comes to rest"]);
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
