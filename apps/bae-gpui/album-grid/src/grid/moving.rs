//! The motion a change of the grid's takes: when one begins, where each slot
//! and the heading over the grid stand on its way, and the details that close
//! on it.

use std::mem;

use bae_gpui_bae_kit::{BridgeAlbumGridChange, BridgeAlbumGridRows, BridgeAlbumGridSpring};
use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_services::header_collapse::HeaderCollapse;
use gpui::{px, App, Context, Pixels, SpringState, Window};

use super::{detail::ShownDetail, frame::Listed, AlbumGridScrolled, GpuiAlbumGrid};
use crate::motion::{Axes, GridMotion, MotionKey, Posed, SlotPlace};

/// What the draw before this one drew, which this draw's changes move from.
pub(super) struct DrawnBefore {
    pub(super) rows: BridgeAlbumGridRows,
    pub(super) offset: f64,
    pub(super) side_pane_open: bool,
    pub(super) listed: Listed,
    pub(super) detail: Option<ShownDetail>,
}

/// A change of layout the grid is moving through.
pub(super) struct Moving {
    pub(super) springs: GridMotion,
    /// The details that close on it, which the rows no longer have.
    pub(super) closing: Vec<ShownDetail>,
    /// Whether it moves with the side pane, on the pane's clock.
    with_pane: bool,
}

impl Moving {
    /// The person scrolls the grid `by` points.
    pub(super) fn scroll(&mut self, by: f64) {
        self.springs.scroll(by);
    }
}

impl<H: ImageCore> GpuiAlbumGrid<H> {
    /// Begin the motion that a change since `before` takes, and take the time
    /// of this draw.
    pub(super) fn follow_motion(&mut self, before: Option<DrawnBefore>, cx: &Context<Self>) {
        let now = cx.background_executor().now();
        if let Some(before) = before {
            self.begin_motion(before, cx);
        }
        if let Some(moving) = &mut self.motion {
            // The pane may have turned before this grid drew it, as while another section
            // shows, and the springs are then that far along.
            if let Some(began) = self.stores.side_pane.began().filter(|_| moving.with_pane) {
                moving.springs.begin(began);
            }
            moving.springs.sample_at(now);
        }
        self.posed.clear();
    }

    /// Move the grid on the spring the change since `before` takes, when it
    /// takes one.
    fn begin_motion(&mut self, before: DrawnBefore, cx: &Context<Self>) {
        let frame = self.frame.as_ref().expect("a grid that drew before has a frame");
        let (rows, metrics) = (&frame.rows, frame.rows.metrics());
        let change = frame.listed.change_from(Some(&before.listed));
        let same_rows = change == BridgeAlbumGridChange::Same;
        let relaid = before.rows.metrics() != metrics;
        let switched = before.detail.as_ref().map(ShownDetail::album_id)
            != self.drawn_detail().map(ShownDetail::album_id);
        let spring = BridgeAlbumGridSpring::for_change(
            &before.rows,
            rows,
            change,
            frame.side_pane_open != before.side_pane_open,
            switched,
        );
        let Some(spring) = spring else {
            if change == BridgeAlbumGridChange::Order {
                self.motion = None;
            }
            return;
        };
        let velocity = self.motion.as_ref().map_or(0., |moving| moving.springs.heading().velocity);
        let mut closing = self.motion.take().map(|moving| moving.closing).unwrap_or_default();
        let mut from = mem::take(&mut self.posed);
        if cx.reduce_motion() {
            return;
        }
        let is = self.drawn_detail();
        // Albums that come or go move to their places at once, so only the
        // details move from where they stood.
        if !same_rows && !relaid {
            from.retain(|key, _| matches!(key, MotionKey::Detail(_)));
        }
        if let Some(was) = before.detail.filter(|_| switched) {
            match is {
                // The slot stays in its row and shows the new album.
                Some(is)
                    if rows.row_for_position(was.position())
                        == rows.row_for_position(is.position()) =>
                {
                    if let Some(posed) = from.remove(&MotionKey::Detail(was.album_id().to_owned()))
                    {
                        from.insert(MotionKey::Detail(is.album_id().to_owned()), posed);
                    }
                }
                _ => closing.push(was),
            }
        }
        if let Some(is) = is {
            closing.retain(|closing| closing.album_id() != is.album_id());
        }
        let track = f64::from(HeaderCollapse::TRACK);
        let position = (self.heading.min(track) - self.offset.min(track)) as f32;
        let heading = SpringState { position, velocity };
        let springs = GridMotion::new(spring, before.rows, before.offset, from, heading);
        let with_pane = spring == BridgeAlbumGridSpring::Pane;
        self.motion = Some(Moving { springs, closing, with_pane });
    }

    /// How far past its right edge the grid's cards may still be on their way, where the
    /// side pane has yet to cover.
    pub(super) fn uncovered(&self, cx: &App) -> Pixels {
        self.stores.side_pane.uncovered(cx.background_executor().now())
    }

    /// Tell the heading over the grid where this draw has it: at the grid's
    /// offset, or on the way to the collapse of a motion's offset.
    pub(super) fn pose_heading(&mut self, cx: &mut Context<Self>) {
        let left = self.motion.as_mut().map(|moving| moving.springs.pose_heading().position);
        let heading = match left {
            None | Some(0.) => self.offset,
            Some(left) => {
                let track = f64::from(HeaderCollapse::TRACK);
                (self.offset.min(track) + f64::from(left)).max(0.)
            }
        };
        if heading != self.heading {
            self.heading = heading;
            let grid = cx.weak_entity();
            // The heading above the grid draws again after this draw.
            cx.defer(move |cx| {
                drop(grid.update(cx, |_, cx| cx.emit(AlbumGridScrolled(px(heading as f32)))));
            });
        }
    }

    /// The draw's views are built and placed, so a motion that waits for them
    /// begins.
    pub(super) fn built(&mut self, cx: &mut Context<Self>) {
        if let Some(moving) = &mut self.motion {
            let now = cx.background_executor().now();
            let began = if moving.with_pane { self.stores.side_pane.begin(now) } else { now };
            moving.springs.begin(began);
        }
        self.reveal_row(cx);
    }

    /// Where the slot `key` is drawn in this draw, its edges on whole device
    /// pixels, when its destination is `to`.
    pub(super) fn pose(
        &mut self,
        key: MotionKey,
        place: SlotPlace,
        to: Axes,
        window: &Window,
    ) -> Axes {
        let posed = match &mut self.motion {
            Some(moving) => moving.springs.pose(&key, place, to),
            None => Posed { place, at: to, velocity: [0.; 5] },
        };
        self.posed.insert(key, posed);
        let [left, top, width, height, opacity] = posed.at;
        let edge = |value| f32::from(window.pixel_snap(px(value)));
        // The spring passes its destination a little, past nothing and whole.
        [edge(left), edge(top), edge(width), edge(height).max(0.), opacity.clamp(0., 1.)]
    }
}
