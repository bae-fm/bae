//! Each motion of the grid draws on each display frame until it rests, within
//! its draw limit, on displays of 60 and 120 Hz.

use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use crate::{
    grid_fixture::{Albums, GridFixture},
    grid_motion_frame::{in_both_windows, TALL, WIDE},
};

/// A display, and the most draws each motion of the grid takes on it, from the
/// input to the frame that rests it.
#[derive(Clone, Copy)]
struct Display {
    hz: u32,
    open_or_switch: usize,
    replace_in_row: usize,
    close: usize,
    window_crossing: usize,
    grid_crossing: usize,
    pane: usize,
    /// The most frames that draw through the rapid sequence.
    rapid_sequence: usize,
}

const SIXTY: Display = Display {
    hz: 60,
    open_or_switch: 38,
    replace_in_row: 5,
    close: 34,
    window_crossing: 35,
    grid_crossing: 34,
    pane: 28,
    rapid_sequence: 53,
};

const ONE_HUNDRED_TWENTY: Display = Display {
    hz: 120,
    open_or_switch: 69,
    replace_in_row: 5,
    close: 65,
    window_crossing: 66,
    grid_crossing: 65,
    pane: 53,
    rapid_sequence: 102,
};

/// How far the window narrows or widens to cross a column count.
const CROSSING: f32 = 300.;

in_both_windows! {
    every_motion_draws_on_every_display_frame: every_motion(SIXTY);
    every_motion_draws_on_every_display_frame_at_120_hz: every_motion(ONE_HUNDRED_TWENTY);
}

/// The grid of 40 albums in a window of `size`, with its motions running.
async fn grid(size: (f32, f32), display: Display) -> GridFixture {
    let mut fixture = GridFixture::open(Albums::flat(40)).await;
    fixture.resize(size.0, size.1);
    fixture.show_at(display.hz);
    fixture.allow_motion();
    fixture
}

/// The draws since they were last taken, each view rendering once a draw at
/// most.
fn draws(fixture: &GridFixture, interaction: &'static str) -> usize {
    let work = fixture.work();
    let draws = work.values().map(|window| window.draws).sum();
    let budget = WorkBudget::discrete(interaction).allow_draws(draws, "the caller limits them");
    budget.check(&work).unwrap();
    draws
}

/// Show a second of frames, and give how many drew before the first that drew
/// nothing. A frame that draws after that one is a frame the motion missed.
fn frames_drawn(fixture: &mut GridFixture, display: Display, interaction: &'static str) -> usize {
    let drawn: Vec<_> = (0..display.hz)
        .map(|_| {
            fixture.frame();
            draws(fixture, interaction)
        })
        .collect();
    let moving = drawn.iter().take_while(|draws| **draws == 1).count();
    let rests = drawn[moving..].iter().all(|draws| *draws == 0);
    assert!(rests, "{interaction}: the draws of each frame are {drawn:?}");
    moving
}

/// Take `input`'s motion, and hold its draws to `limit`. Gives how many frames
/// drew it.
fn motion(
    fixture: &mut GridFixture,
    display: Display,
    limit: usize,
    interaction: &'static str,
    input: impl FnOnce(&mut GridFixture),
) -> usize {
    fixture.work();
    input(fixture);
    let asked = draws(fixture, interaction);
    let moving = frames_drawn(fixture, display, interaction);
    let drawn = asked + moving;
    assert!(drawn <= limit, "{interaction}: {asked} draws and {moving} frames exceed {limit}");
    moving
}

/// Whether a motion of `frames` frames on `display` takes a sixth of a second,
/// which each spring of the grid does.
fn assert_on_a_spring(frames: usize, display: Display, interaction: &str) {
    let least = display.hz as usize / 6;
    assert!(frames > least, "{interaction} draws {frames} frames, which is no spring");
}

async fn every_motion(size: (f32, f32), display: Display) {
    let mut fixture = grid(size, display).await;
    let rows = fixture.shown().rows();
    let (below, first, beside) = (rows[1][0], rows[0][0], rows[0][1]);

    let interaction = "Open a detail";
    let frames = motion(&mut fixture, display, display.open_or_switch, interaction, |fixture| {
        fixture.click_to_first_draw(below);
    });
    assert_on_a_spring(frames, display, interaction);

    let interaction = "Switch the detail to another row";
    let frames = motion(&mut fixture, display, display.open_or_switch, interaction, |fixture| {
        fixture.click_to_first_draw(first);
    });
    assert_on_a_spring(frames, display, interaction);

    let interaction = "Replace the detail in its row";
    motion(&mut fixture, display, display.replace_in_row, interaction, |fixture| {
        fixture.click_to_first_draw(beside);
    });

    let interaction = "Close the detail";
    let frames = motion(&mut fixture, display, display.close, interaction, |fixture| {
        fixture.click_to_first_draw(beside);
    });
    assert_on_a_spring(frames, display, interaction);

    let narrower = if size == WIDE { size.0 - CROSSING } else { size.0 + CROSSING };
    let interaction = "Resize the window across a column count";
    let frames = motion(&mut fixture, display, display.window_crossing, interaction, |fixture| {
        fixture.resize_to_first_draw(narrower);
        fixture.answer_before_any_frame();
    });
    assert_on_a_spring(frames, display, interaction);
    fixture.resize(size.0, size.1);

    // The pane takes its width from the grid's.
    for (open, width, interaction) in
        [(true, size.0 - CROSSING, "Open the side pane"), (false, size.0, "Close the side pane")]
    {
        let frames = motion(&mut fixture, display, display.pane, interaction, |fixture| {
            fixture.set_side_pane_open(open);
            fixture.resize_to_first_draw(width);
            fixture.answer_before_any_frame();
        });
        assert_on_a_spring(frames, display, interaction);
    }

    // A regroup lands in one pass with no motion.
    fixture.group_by_artist_to_first_draw();
    let landed = fixture.shown().cards;
    for frame in fixture.motion() {
        assert_eq!(frame.cards, landed, "the regroup moves a card");
    }
    fixture.finish();
}

/// Only the wide window has a width past the grid's widest column, which the
/// full-width setting gives the cards.
mod full_width {
    use super::*;

    async fn crosses(display: Display) {
        let mut fixture = grid(WIDE, display).await;
        let columns = fixture.shown().rows()[0].len();
        let interaction = "Turn on full width";
        let frames = motion(&mut fixture, display, display.grid_crossing, interaction, |fixture| {
            fixture.set_full_width(true);
            fixture.answer_before_any_frame();
        });
        assert_on_a_spring(frames, display, interaction);
        assert!(fixture.shown().rows()[0].len() > columns);
        fixture.finish();
    }

    #[gpui::test]
    async fn the_columns_cross_inside_the_window(_cx: &mut TestAppContext) {
        crosses(SIXTY).await;
    }

    #[gpui::test]
    async fn the_columns_cross_inside_the_window_at_120_hz(_cx: &mut TestAppContext) {
        crosses(ONE_HUNDRED_TWENTY).await;
    }
}

/// Open, switch, close, change the width, open the side pane and close it,
/// each before the spring before it rests.
mod rapid_sequence {
    use super::*;

    /// When each input comes, in milliseconds from the first.
    const TIMES: [u32; 6] = [0, 115, 228, 285, 330, 405];

    async fn stays_within_its_draws(display: Display) {
        let mut fixture = grid(TALL, display).await;
        let rows = fixture.shown().rows();
        let (first, below) = (rows[0][0], rows[1][0]);
        let inputs: [&dyn Fn(&mut GridFixture); 6] = [
            &|fixture| fixture.click_to_first_draw(first),
            &|fixture| fixture.click_to_first_draw(below),
            &|fixture| fixture.click_to_first_draw(below),
            &|fixture| {
                fixture.resize_to_first_draw(TALL.0 + CROSSING);
                fixture.answer_before_any_frame();
            },
            &|fixture| {
                fixture.set_side_pane_open(true);
                fixture.resize_to_first_draw(TALL.0);
                fixture.answer_before_any_frame();
            },
            &|fixture| {
                fixture.set_side_pane_open(false);
                fixture.resize_to_first_draw(TALL.0 + CROSSING);
                fixture.answer_before_any_frame();
            },
        ];
        fixture.work();
        let mut asked = Vec::new();
        let mut drawn = 0;
        let mut frames = 0;
        for (time, input) in TIMES.into_iter().zip(inputs) {
            while frames * 1000 < time * display.hz {
                fixture.frame();
                drawn += draws(&fixture, "A frame between the inputs");
                frames += 1;
            }
            input(&mut fixture);
            asked.push(draws(&fixture, "An input of the sequence"));
        }
        drawn += frames_drawn(&mut fixture, display, "The last spring");
        // An input draws its press and its reads' answers at once, and the
        // limit is on the frames that draw the springs.
        assert!(asked.iter().all(|draws| *draws <= 6), "the inputs take {asked:?} draws");
        let limit = display.rapid_sequence;
        assert!(drawn <= limit, "the sequence draws {drawn} frames, over {limit}");
        fixture.finish();
    }

    #[gpui::test]
    async fn a_rapid_sequence_stays_within_its_draws(_cx: &mut TestAppContext) {
        stays_within_its_draws(SIXTY).await;
    }

    #[gpui::test]
    async fn a_rapid_sequence_stays_within_its_draws_at_120_hz(_cx: &mut TestAppContext) {
        stays_within_its_draws(ONE_HUNDRED_TWENTY).await;
    }
}
