//! The side pane's motion, on one clock for the pane and each view that moves with it.

use std::{cell::Cell, f32::consts::TAU, time::Instant};

use bae_gpui_bae_kit::BridgeSpring;
use gpui::{px, Pixels, SpringConfig, SpringState};

/// How wide the side pane is.
pub const SIDE_PANE_WIDTH: Pixels = px(420.);

/// GPUI's spring of the response and damping ratio of `spring`.
pub fn spring_config(spring: BridgeSpring) -> SpringConfig {
    let (response, damping_ratio) = spring.response_and_damping_ratio();
    // SwiftUI's spring of that response and damping ratio, for a mass of 1.
    let frequency = TAU / response;
    SpringConfig::new(frequency * frequency, 2. * damping_ratio * frequency, 1.)
}

/// How near its end a place or a distance is at rest, in points, and how slow,
/// each second.
pub const POINTS_REST: (f32, f32) = (0.5, 10.);
/// The same for an opacity, in parts of one.
pub const OPACITY_REST: (f32, f32) = (0.01, 0.2);

/// Whether a spring with `left` to go is within `distance` of its end and slower than `speed`.
pub fn spring_rests(left: SpringState, (distance, speed): (f32, f32)) -> bool {
    left.position.abs() < distance && left.velocity.abs() < speed
}

/// Where the last toggle turned the pane to and what it had to go then.
#[derive(Clone, Copy)]
struct Turn {
    open: bool,
    /// The width the pane had yet to take, negative while it takes more, and its speed.
    from: SpringState,
    /// When the springs of the turn began: none until the first draw after the toggle has
    /// built the views they move.
    began: Option<Instant>,
}

/// The side pane as it opens and closes. A view that moves with the pane on the same spring
/// reads where the pane stands here, and begins its springs when the pane does.
pub struct SidePaneMotion {
    turn: Cell<Turn>,
}

impl SidePaneMotion {
    pub fn new(open: bool) -> Self {
        Self { turn: Cell::new(Turn { open, from: SpringState::default(), began: None }) }
    }

    /// Whether the pane is open, or opening.
    pub fn is_open(&self) -> bool {
        self.turn.get().open
    }

    /// Turns the pane toward `open` at `now`, from where it stands and with the speed it has.
    /// `still`, as with reduced motion, shows the end at once. A pane already on its way there
    /// goes on, and the answer is then false.
    pub fn turn(&self, open: bool, now: Instant, still: bool) -> bool {
        if open == self.is_open() {
            return false;
        }
        let left = self.left(now);
        let end = |open| if open { f32::from(SIDE_PANE_WIDTH) } else { 0. };
        let from = if still {
            SpringState::default()
        } else {
            SpringState {
                position: end(!open) + left.position - end(open),
                velocity: left.velocity,
            }
        };
        self.turn.set(Turn { open, from, began: None });
        true
    }

    /// When the springs of the last turn began, none until a draw begins them.
    pub fn began(&self) -> Option<Instant> {
        self.turn.get().began
    }

    /// When the springs of the last turn began, which the first call after it sets to `now`.
    pub fn begin(&self, now: Instant) -> Instant {
        let mut turn = self.turn.get();
        let began = *turn.began.get_or_insert(now);
        self.turn.set(turn);
        began
    }

    /// What the pane has yet to take at `now`.
    fn left(&self, now: Instant) -> SpringState {
        let turn = self.turn.get();
        let elapsed = turn.began.map_or(0., |began| (now - began).as_secs_f32());
        let left = spring_config(BridgeSpring::Pane).step(turn.from, 0., elapsed);
        if spring_rests(left, POINTS_REST) {
            SpringState::default()
        } else {
            left
        }
    }

    /// The width the pane takes of the window once it stops.
    pub fn width_at_rest(&self) -> Pixels {
        if self.is_open() {
            SIDE_PANE_WIDTH
        } else {
            px(0.)
        }
    }

    /// The width the pane takes of the window at `now`. The spring passes its end a little.
    pub fn taken(&self, now: Instant) -> Pixels {
        self.width_at_rest() + px(self.left(now).position)
    }

    /// The width a view that already stands beside the open pane reaches under what the pane
    /// has yet to cover at `now`.
    pub fn uncovered(&self, now: Instant) -> Pixels {
        px(if self.is_open() { (-self.left(now).position).max(0.) } else { 0. })
    }

    pub fn is_moving(&self, now: Instant) -> bool {
        self.left(now) != SpringState::default()
    }
}
