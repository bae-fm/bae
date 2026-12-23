//! The springs that move the grid's slots from where they stood to where a new
//! layout puts them.

use std::{collections::HashMap, f32::consts::TAU, time::Instant};

use bae_gpui_bae_kit_services::AlbumCard;
use gpui::{SpringConfig, SpringState};

use crate::{AlbumGridMetrics, AlbumGridRow, AlbumGridRows, PlacedAlbumGridRow};

/// The springs the grid moves on.
#[derive(Clone, Copy, Debug)]
pub enum AlbumGridSpring {
    /// A change of the grid's own, such as other columns.
    Grid,
    /// The side pane opening or closing, which the pane moves on too.
    Pane,
}

impl AlbumGridSpring {
    pub fn config(self) -> SpringConfig {
        let (response, damping_ratio) = match self {
            Self::Grid => (0.30, 0.85),
            Self::Pane => (0.24, 0.88),
        };
        // SwiftUI's spring of that response and damping ratio, for a mass of 1.
        let frequency = TAU / response;
        SpringConfig::new(frequency * frequency, 2. * damping_ratio * frequency, 1.)
    }
}

/// A slot's left, top, width and height, in the grid's view.
pub(crate) type Axes = [f32; 4];

/// A slot the grid moves.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) enum MotionKey {
    Card(AlbumCard),
    Placeholder(usize),
    Heading(String),
    Detail(String),
}

/// Where the rows have a slot.
#[derive(Clone, Copy)]
pub(crate) enum SlotPlace {
    /// The card at a list position.
    Card(usize),
    /// The heading of an artist's group.
    Heading(usize),
    Detail,
}

impl SlotPlace {
    /// The row of `rows` that has the slot.
    pub(crate) fn row(self, rows: &AlbumGridRows) -> Option<PlacedAlbumGridRow> {
        match self {
            Self::Card(position) => rows.row(rows.row_for_position(position)?),
            Self::Heading(section) => rows.heading(section),
            Self::Detail => rows.detail(),
        }
    }

    /// Where `rows` at the scroll `offset` put the slot.
    fn destination(self, rows: &AlbumGridRows, offset: f64) -> Option<Axes> {
        Some(self.in_row(&self.row(rows)?, rows.metrics(), offset))
    }

    /// Where the slot stands in `row`, the row that has it, at the scroll
    /// `offset`.
    pub(crate) fn in_row(
        self,
        row: &PlacedAlbumGridRow,
        metrics: AlbumGridMetrics,
        offset: f64,
    ) -> Axes {
        let (left, width) = match (self, &row.kind) {
            (Self::Card(position), AlbumGridRow::Cards { positions, .. }) => {
                (metrics.card_left(position - positions.start), metrics.card_width)
            }
            _ => (metrics.row_left, metrics.row_width),
        };
        [left as f32, (row.top - offset) as f32, width as f32, row.height as f32]
    }
}

/// Where a draw put a slot and how fast the slot moved then.
#[derive(Clone, Copy)]
pub(crate) struct Posed {
    pub place: SlotPlace,
    pub at: Axes,
    pub velocity: Axes,
}

/// How near its destination a slot is at rest, in points, and how slow, in
/// points each second.
const REST_DISTANCE: f32 = 0.5;
const REST_SPEED: f32 = 10.;

/// One change of layout the slots are still moving through. Each slot keeps
/// the distance it has to travel on top of its destination, which may move
/// meanwhile.
pub(crate) struct GridMotion {
    spring: SpringConfig,
    /// When the springs began: once the first draw after the change had built
    /// the views they move.
    began: Option<Instant>,
    /// The rows and the offset drawn before the change.
    rows: AlbumGridRows,
    offset: f64,
    /// The offset of the first draw after the change.
    changed_at: f64,
    /// Where the draw before the change put each slot.
    from: HashMap<MotionKey, Posed>,
    /// What each slot had to travel as the change began.
    starts: HashMap<MotionKey, [SpringState; 4]>,
    /// The time since the springs began, at this draw.
    elapsed: f32,
    /// How far the grid has scrolled since the change, at this draw.
    scrolled: f64,
    /// Whether a slot of this draw has yet to arrive.
    moving: bool,
}

impl GridMotion {
    /// A motion from `rows` at `offset`, where the draw before the change put
    /// the slots `from`, to the rows drawn at `changed_at`.
    pub(crate) fn new(
        spring: AlbumGridSpring,
        rows: AlbumGridRows,
        offset: f64,
        changed_at: f64,
        from: HashMap<MotionKey, Posed>,
    ) -> Self {
        Self {
            spring: spring.config(),
            began: None,
            rows,
            offset,
            changed_at,
            from,
            starts: HashMap::new(),
            elapsed: 0.,
            scrolled: 0.,
            moving: false,
        }
    }

    /// Start a draw at `now`, with the grid scrolled to `offset`.
    pub(crate) fn sample_at(&mut self, now: Instant, offset: f64) {
        self.elapsed = self.began.map_or(0., |began| (now - began).as_secs_f32());
        self.scrolled = offset - self.changed_at;
        self.moving = false;
    }

    /// The draw has built the views it moves: the springs begin at `now`,
    /// unless an earlier draw began them.
    pub(crate) fn built(&mut self, now: Instant) {
        self.began.get_or_insert(now);
    }

    pub(crate) fn is_moving(&self) -> bool {
        self.moving
    }

    /// The slots drawn before the change, which may be on their way out of
    /// view.
    pub(crate) fn places_before(&self) -> impl Iterator<Item = SlotPlace> + '_ {
        self.from.values().map(|posed| posed.place)
    }

    /// Where the slot `key`, whose destination is `to`, is at this draw.
    pub(crate) fn pose(&mut self, key: &MotionKey, place: SlotPlace, to: Axes) -> Posed {
        let start = *self.starts.entry(key.clone()).or_insert_with(|| {
            // A slot the draw before didn't have starts where the old rows
            // put it.
            let before = self
                .from
                .get(key)
                .map(|posed| (posed.at, posed.velocity))
                .or_else(|| place.destination(&self.rows, self.offset).map(|at| (at, [0.; 4])));
            before.map_or_else(Default::default, |(at, velocity)| {
                // Where the slot's destination stood as the change began,
                // before any scroll since.
                let changed = [to[0], to[1] + self.scrolled as f32, to[2], to[3]];
                std::array::from_fn(|axis| SpringState {
                    position: at[axis] - changed[axis],
                    velocity: velocity[axis],
                })
            })
        });
        let left = start.map(|start| self.spring.step(start, 0., self.elapsed));
        let rests = left
            .iter()
            .all(|left| left.position.abs() < REST_DISTANCE && left.velocity.abs() < REST_SPEED);
        if rests {
            return Posed { place, at: to, velocity: [0.; 4] };
        }
        self.moving = true;
        Posed {
            place,
            at: std::array::from_fn(|axis| to[axis] + left[axis].position),
            velocity: left.map(|left| left.velocity),
        }
    }
}
