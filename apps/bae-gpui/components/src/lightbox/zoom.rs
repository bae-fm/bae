//! Where a zoomed picture stands in the area it zooms in. A zoom keeps one point of the picture
//! at one point of the window, so that a zoom about the pointer keeps what is under it there.

use bae_gpui_bae_kit::{theme::ThemeSpace, BridgePictureTiles};
use gpui::{point, size, Bounds, ObjectFit, Pixels, Point, RenderImage, Size};

use super::stage::top_row;

/// How far a zoom goes before the picture's levels say how far its own pixels reach.
const BEFORE_LEVELS: f32 = 8.;
/// The least a double-click zooms to, and the least the zoom's limit is.
const TWICE: f32 = 2.;

/// The area a picture zooms in, and the picture's size fitted in it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Frame {
    /// In the window.
    pub(super) area: Bounds<Pixels>,
    pub(super) fitted: Size<Pixels>,
    /// The screen's pixels for each point.
    pub(super) density: f32,
}

impl Frame {
    /// The frame of `picture` in the stage at `stage`: the area under Close's row, with room at
    /// its edges, and the picture's size fitted in it.
    pub(super) fn in_stage(stage: Bounds<Pixels>, picture: &RenderImage, density: f32) -> Self {
        let area = Bounds::new(
            stage.origin + point(ThemeSpace::PAGE, top_row() + ThemeSpace::EDGE),
            size(
                stage.size.width - ThemeSpace::PAGE * 2.,
                stage.size.height - top_row() - ThemeSpace::EDGE * 2.,
            ),
        );
        let room = Bounds::new(Point::default(), area.size);
        let fitted = ObjectFit::Contain.get_bounds(room, picture.size(0)).size;
        Self { area, fitted: fitted.map(|side| side.round()), density }
    }

    /// Where the picture stands at rest.
    pub(super) fn rest(&self) -> Bounds<Pixels> {
        Bounds::new(
            point(
                self.area.origin.x + (self.area.size.width - self.fitted.width) / 2.,
                self.area.origin.y + (self.area.size.height - self.fitted.height) / 2.,
            ),
            self.fitted,
        )
    }

    /// How many times the fitted size gives one of the picture's pixels to each of the screen's.
    fn own_pixels(&self, levels: &BridgePictureTiles) -> f32 {
        levels.levels[0].width as f32 / (f32::from(self.fitted.width) * self.density)
    }

    /// The most the picture zooms.
    fn limit(&self, levels: Option<&BridgePictureTiles>) -> f32 {
        levels.map_or(BEFORE_LEVELS, |levels| TWICE.max(self.own_pixels(levels) * TWICE))
    }
}

/// A picture zoomed past its fitted size.
#[derive(Debug, Clone, Copy)]
pub(super) struct Zoom {
    /// How many times the fitted size. A double-click's zoom has none: it goes as far as the
    /// picture's own pixels, and twice the fitted size at least.
    times: Option<f32>,
    /// A point of the picture, as fractions of its sides.
    anchor: Point<f32>,
    /// Where in the window that point stands.
    at: Point<Pixels>,
}

impl Zoom {
    /// The zoom of a double-click at `pointer` on the picture at rest.
    pub(super) fn double_click(frame: Frame, pointer: Point<Pixels>) -> Self {
        Self { times: None, anchor: fraction(frame.rest(), pointer), at: pointer }
    }

    /// How many times the fitted size the picture is, and where it stands: centred along a side
    /// it is smaller than the area on, and otherwise covering the area.
    pub(super) fn placed(
        &self,
        frame: Frame,
        levels: Option<&BridgePictureTiles>,
    ) -> (f32, Bounds<Pixels>) {
        let times = self
            .times
            .unwrap_or_else(|| levels.map_or(TWICE, |levels| TWICE.max(frame.own_pixels(levels))));
        let drawn = frame.fitted.map(|side| side * times);
        let along = |start: Pixels, room: Pixels, length: Pixels, wanted: Pixels| {
            if length <= room {
                start + (room - length) / 2.
            } else {
                wanted.clamp(start + room - length, start)
            }
        };
        let area = frame.area;
        let origin = point(
            along(
                area.origin.x,
                area.size.width,
                drawn.width,
                self.at.x - drawn.width * self.anchor.x,
            ),
            along(
                area.origin.y,
                area.size.height,
                drawn.height,
                self.at.y - drawn.height * self.anchor.y,
            ),
        );
        (times, Bounds::new(origin, drawn))
    }

    /// How many times the fitted size the picture is, and where it stands, at `zoom` or at rest.
    pub(super) fn place(
        zoom: Option<Self>,
        frame: Frame,
        levels: Option<&BridgePictureTiles>,
    ) -> (f32, Bounds<Pixels>) {
        zoom.map_or_else(|| (1., frame.rest()), |zoom| zoom.placed(frame, levels))
    }

    /// `zoom` scaled by `factor` about `pointer`, or none once that fits the picture again.
    pub(super) fn scaled(
        zoom: Option<Self>,
        frame: Frame,
        levels: Option<&BridgePictureTiles>,
        factor: f32,
        pointer: Point<Pixels>,
    ) -> Option<Self> {
        let (times, picture) = Self::place(zoom, frame, levels);
        // The levels can lower the limit under a zoom made before them, which stays as it is.
        let times = (times * factor).min(frame.limit(levels).max(times));
        (times > 1.).then(|| Self {
            times: Some(times),
            anchor: fraction(picture, pointer),
            at: pointer,
        })
    }

    /// The zoom moved by `by`, as far as the area allows.
    pub(super) fn panned(
        &self,
        frame: Frame,
        levels: Option<&BridgePictureTiles>,
        by: Point<Pixels>,
    ) -> Self {
        let (_, picture) = self.placed(frame, levels);
        let moved = Self { anchor: Point::default(), at: picture.origin + by, ..*self };
        let (_, picture) = moved.placed(frame, levels);
        // What is in the area's middle stays there when the levels grow a double-click's zoom.
        let middle = frame.area.center();
        Self { anchor: fraction(picture, middle), at: middle, ..moved }
    }
}

/// `pointer` as fractions of `picture`'s sides.
fn fraction(picture: Bounds<Pixels>, pointer: Point<Pixels>) -> Point<f32> {
    point(
        (pointer.x - picture.origin.x) / picture.size.width,
        (pointer.y - picture.origin.y) / picture.size.height,
    )
}
