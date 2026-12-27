use gpui::{bounds, px, size, Bounds, DisplayId, Pixels, Point, Size};
use serde::{Deserialize, Serialize};

use super::{CompanionWindow, WindowPlacementError};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) struct Anchor {
    pub(super) display: String,
    pub(super) offset: Point<Pixels>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(super) enum SavedFrame {
    Settings { anchor: Anchor },
    Storage { anchor: Option<Anchor>, size: Size<Pixels> },
}

impl SavedFrame {
    fn anchor(&self) -> Option<&Anchor> {
        match self {
            Self::Settings { anchor } => Some(anchor),
            Self::Storage { anchor, .. } => anchor.as_ref(),
        }
    }

    pub(super) fn valid_for(&self, role: CompanionWindow, compositor_places: bool) -> bool {
        let valid_anchor = |anchor: &Anchor| {
            !anchor.display.is_empty()
                && anchor.offset.x.as_f32().is_finite()
                && anchor.offset.y.as_f32().is_finite()
        };
        match (self, role) {
            (Self::Settings { anchor }, CompanionWindow::Settings { .. }) => {
                !compositor_places && valid_anchor(anchor)
            }
            (Self::Storage { anchor, size }, CompanionWindow::StorageManager) => {
                (if compositor_places {
                    anchor.is_none()
                } else {
                    anchor.as_ref().is_some_and(valid_anchor)
                }) && valid_size(*size)
            }
            _ => false,
        }
    }
}

#[derive(Clone)]
pub(crate) struct Display {
    pub(super) key: Option<String>,
    /// The whole display.
    pub(super) area: Bounds<Pixels>,
    /// The part of the display that has room for a window.
    pub(crate) usable: Bounds<Pixels>,
    /// GPUI's id of the display, where GPUI has one for it.
    pub(crate) gpui_id: Option<DisplayId>,
    pub(super) primary: bool,
}

impl Display {
    /// `preferred`, or else the primary display, or else the first.
    pub(super) fn preferred_or_primary<'a>(
        displays: &'a [Self],
        preferred: Option<&'a Self>,
    ) -> Option<&'a Self> {
        preferred
            .or_else(|| displays.iter().find(|display| display.primary))
            .or_else(|| displays.first())
    }

    pub(super) fn most_overlapped(displays: &[Self], window: Bounds<Pixels>) -> Option<&Self> {
        displays
            .iter()
            .filter_map(|display| {
                let overlap = display.area.intersect(&window).size;
                valid_size(overlap).then_some((overlap.width * overlap.height.as_f32(), display))
            })
            .max_by(|(first, first_display), (second, second_display)| {
                first
                    .as_f32()
                    .total_cmp(&second.as_f32())
                    .then(first_display.primary.cmp(&second_display.primary))
            })
            .map(|(_, display)| display)
    }
}

impl CompanionWindow {
    pub(super) fn restore(
        self,
        saved: Option<&SavedFrame>,
        displays: &[Display],
        preferred: Option<&Display>,
        compositor_places: bool,
    ) -> (Bounds<Pixels>, Option<DisplayId>) {
        let desired = match (self, saved) {
            (Self::Settings { content_size }, _) => content_size,
            (Self::StorageManager, Some(SavedFrame::Storage { size, .. })) => *size,
            (Self::StorageManager, _) => size(px(1100.), px(660.)),
        };
        if compositor_places {
            return (bounds(Point::default(), desired), None);
        }
        let anchor = saved.and_then(SavedFrame::anchor);
        let matching = anchor.and_then(|anchor| {
            displays
                .iter()
                .find(|display| display.key.as_ref() == Some(&anchor.display))
                .map(|display| (display, anchor))
        });
        let chosen = matching.map(|(display, _)| display).or(preferred);
        let Some(display) = Display::preferred_or_primary(displays, chosen) else {
            return (bounds(Point::default(), desired), None);
        };
        let room = display.usable;
        let fitted = size(desired.width.min(room.size.width), desired.height.min(room.size.height));
        let origin = match matching {
            Some((_, anchor)) => {
                let mut origin = display.area.origin + anchor.offset;
                // Not `clamp`, which panics here: for a window as wide as the room, the far
                // edge less the width can round to just under the near edge.
                origin.x = origin.x.min(room.right() - fitted.width).max(room.left());
                origin.y = origin.y.min(room.bottom() - fitted.height).max(room.top());
                origin
            }
            None => room.center() - Point { x: fitted.width / 2., y: fitted.height / 2. },
        };
        (bounds(origin, fitted), display.gpui_id)
    }

    pub(super) fn sample(
        self,
        frame: Bounds<Pixels>,
        display: Option<&Display>,
        compositor_places: bool,
    ) -> Result<Option<SavedFrame>, WindowPlacementError> {
        if !valid_size(frame.size) || (!compositor_places && !valid_origin(frame)) {
            return Err(WindowPlacementError::InvalidBounds);
        }
        if compositor_places {
            return Ok(match self {
                Self::Settings { .. } => None,
                Self::StorageManager => {
                    Some(SavedFrame::Storage { anchor: None, size: frame.size })
                }
            });
        }
        let display = display.ok_or(WindowPlacementError::UnidentifiedDisplay)?;
        let key = display.key.clone().ok_or(WindowPlacementError::UnidentifiedDisplay)?;
        let anchor = Anchor { display: key, offset: frame.origin - display.area.origin };
        Ok(Some(match self {
            Self::Settings { .. } => SavedFrame::Settings { anchor },
            Self::StorageManager => SavedFrame::Storage { anchor: Some(anchor), size: frame.size },
        }))
    }
}

pub(super) fn valid_size(size: Size<Pixels>) -> bool {
    [size.width, size.height].iter().all(|p| p.as_f32().is_finite() && *p > px(0.))
}

fn valid_origin(frame: Bounds<Pixels>) -> bool {
    [frame.left(), frame.top(), frame.right(), frame.bottom()]
        .iter()
        .all(|p| p.as_f32().is_finite())
}
