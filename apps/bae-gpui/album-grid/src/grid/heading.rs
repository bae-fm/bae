//! The library's heading at the top of the grid's area, which each draw of the
//! grid places where that draw has it.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::BridgeAlbumGridArea;
use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_services::header_collapse::HeaderCollapse;
use gpui::{px, AnyElement, App, Context, Pixels};

use super::GpuiAlbumGrid;

/// The heading the grid places over its rows.
pub struct AlbumGridHeading {
    element: Box<dyn Fn(&App) -> AnyElement>,
    /// How far the heading has collapsed, which it reads as it lays out.
    collapse: Rc<RefCell<HeaderCollapse>>,
    open_height: Pixels,
    collapsed_height: Pixels,
}

impl AlbumGridHeading {
    /// `element` builds the heading, which reads `collapse` as it lays out and
    /// is `open_height` tall at its full size and `collapsed_height` once
    /// collapsed.
    pub fn new(
        element: impl Fn(&App) -> AnyElement + 'static,
        collapse: Rc<RefCell<HeaderCollapse>>,
        open_height: Pixels,
        collapsed_height: Pixels,
    ) -> Self {
        Self { element: Box::new(element), collapse, open_height, collapsed_height }
    }
}

/// The heading as one draw places it.
pub(super) struct DrawnHeading {
    /// How far it has collapsed, from 0, at its full size, to 1.
    pub collapse: f64,
    /// None for a grid with no heading.
    pub element: Option<AnyElement>,
}

impl<H: ImageCore> GpuiAlbumGrid<H> {
    /// Place `heading` over the rows from the next draw on.
    pub fn set_heading(&mut self, heading: AlbumGridHeading, cx: &mut Context<Self>) {
        self.heading = Some(heading);
        cx.notify();
    }

    /// The grid's area, `height` points high on a screen of `scale` pixels per
    /// point. A grid with no heading gives it no height.
    pub(super) fn area(&self, height: f64, scale: f64) -> BridgeAlbumGridArea {
        let points = |height: Pixels| f64::from(f32::from(height));
        let (open_heading, collapsed_heading) = self.heading.as_ref().map_or((0., 0.), |heading| {
            (points(heading.open_height), points(heading.collapsed_height))
        });
        BridgeAlbumGridArea {
            height,
            open_heading,
            collapsed_heading,
            collapse_track: f64::from(HeaderCollapse::TRACK),
            scale: Some(scale),
        }
    }

    /// The heading at this draw, collapsed as far as the grid's offset has it,
    /// or on the way there on the heading's spring.
    pub(super) fn draw_heading(&mut self, cx: &App) -> DrawnHeading {
        let left = self.motion.as_mut().map_or(0., |moving| moving.springs.pose_heading().position);
        let track = f64::from(HeaderCollapse::TRACK);
        let collapse = ((self.offset.min(track) + f64::from(left)) / track).clamp(0., 1.);
        if let Some(frame) = &mut self.frame {
            frame.collapse = collapse;
        }
        let element = self.heading.as_ref().map(|heading| {
            heading.collapse.borrow_mut().update(px((collapse * track) as f32));
            (heading.element)(cx)
        });
        DrawnHeading { collapse, element }
    }
}
