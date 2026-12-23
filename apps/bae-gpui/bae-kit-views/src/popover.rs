//! The face that shows details beside the control that opened it.

use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
};
use gpui::{
    anchored, canvas, div, point, prelude::FluentBuilder, px, size, Anchor, AnyElement, App,
    Bounds, BoxShadow, InteractiveElement, IntoElement, ParentElement, PathBuilder, Pixels,
    RenderOnce, Styled, Window,
};

use crate::{shot_elements::shot_overlay, PopoverRequest};

/// How far the arrow's middle stands from a popover's trailing edge.
const ARROW_INSET: Pixels = px(40.);
const ARROW_HALF_WIDTH: Pixels = px(7.);
const ARROW_HEIGHT: Pixels = px(8.);
const WINDOW_MARGIN: Pixels = px(4.);

/// Where an open popover stands against its control.
#[derive(Clone, Copy)]
pub enum PopoverPlacement {
    /// Its arrow near its trailing edge.
    Trailing,
    /// Under the middle of the control.
    Centred,
    /// Over the middle of the control.
    Above,
}

/// Which of a popover's edges has the arrow, and where along it.
#[derive(Clone, Copy)]
pub enum PopoverArrow {
    /// Toward a control: on the edge facing it, under or over its middle.
    Toward(Bounds<Pixels>),
    /// On the upper edge, or the lower one of a popover above its control,
    /// this far from the right.
    FromRight { above_control: bool, distance: Pixels },
    /// In the middle of the upper edge.
    Middle,
}

#[derive(IntoElement)]
pub struct GpuiPopover {
    pub theme: GpuiTheme,
    /// The width of the content, which the face's padding adds to.
    pub width: Pixels,
    /// The content pads itself.
    pub flush: bool,
    pub arrow: PopoverArrow,
    pub content: AnyElement,
}

impl GpuiPopover {
    /// The most of its content a popover shows. Content that may be taller
    /// scrolls inside this height.
    pub const BODY_HEIGHT: Pixels = px(462.);
}

impl RenderOnce for GpuiPopover {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let arrow = self.arrow;
        let side = ThemeSpace::GROUP + ThemeSpace::LINE;
        let width = if self.flush { self.width } else { self.width + side * 2. };
        let face = GpuiThemeTextStyle::BODY
            .styled_div(true)
            .id("popover")
            .debug_selector(|| "popover".into())
            .relative()
            .occlude()
            .w(width)
            .text_left()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .bg(theme.surfaces().elevated)
            .rounded(ThemeRadius::CARD)
            .shadow(vec![
                BoxShadow {
                    color: theme.color(GpuiThemeColor::HAIRLINE).into(),
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: px(1.),
                    inset: false,
                },
                BoxShadow {
                    color: theme.color(GpuiThemeColor::SHADOW).into(),
                    offset: point(px(0.), px(10.)),
                    blur_radius: px(30.),
                    spread_radius: px(0.),
                    inset: false,
                },
            ])
            .when(!self.flush, |face| face.pt(ThemeSpace::INLINE).px(side).pb(side))
            .child(div().max_h(Self::BODY_HEIGHT).overflow_hidden().child(self.content))
            .child(
                canvas(
                    |_, _, _| (),
                    move |face, (), window, _| paint_arrow(face, arrow, theme, window),
                )
                .absolute()
                .inset_0(),
            );
        shot_overlay(face, cx)
    }
}

fn paint_arrow(face: Bounds<Pixels>, arrow: PopoverArrow, theme: GpuiTheme, window: &mut Window) {
    let (below_face, middle) = match arrow {
        PopoverArrow::Toward(control) => {
            let inset = ARROW_HALF_WIDTH * 2.;
            let middle = control.center().x.min(face.right() - inset).max(face.left() + inset);
            (face.center().y < control.center().y, middle)
        }
        PopoverArrow::FromRight { above_control, distance } => {
            (above_control, face.right() - distance)
        }
        PopoverArrow::Middle => (false, face.center().x),
    };
    // The arrow's base overlaps the face by a point, over the face's edge.
    let (base, tip) = if below_face {
        let base = face.bottom() - px(1.);
        (base, base + ARROW_HEIGHT)
    } else {
        let base = face.top() + px(1.);
        (base, base - ARROW_HEIGHT)
    };
    let corners = [
        point(middle - ARROW_HALF_WIDTH, base),
        point(middle, tip),
        point(middle + ARROW_HALF_WIDTH, base),
    ];
    for (mut path, color) in [
        (PathBuilder::fill(), theme.surfaces().elevated),
        (PathBuilder::stroke(px(1.)), theme.color(GpuiThemeColor::HAIRLINE)),
    ] {
        path.move_to(corners[0]);
        path.line_to(corners[1]);
        path.line_to(corners[2]);
        let path = path.build().expect("three distinct points form an arrow");
        window.paint_path(path, color);
    }
}

pub(crate) fn anchored_popover(
    request: &PopoverRequest,
    direction: TextDirection,
    theme: GpuiTheme,
) -> impl IntoElement {
    let control = request.anchor;
    let (target, corner, edge) = match request.placement {
        PopoverPlacement::Trailing => (
            Bounds::new(
                point(control.center().x - ARROW_INSET, control.origin.y),
                size(ARROW_INSET * 2., control.size.height),
            ),
            if direction.is_rtl() { Anchor::BottomLeft } else { Anchor::BottomRight },
            if direction.is_rtl() { Anchor::TopLeft } else { Anchor::TopRight },
        ),
        PopoverPlacement::Centred => (control, Anchor::BottomCenter, Anchor::TopCenter),
        PopoverPlacement::Above => (control, Anchor::TopCenter, Anchor::BottomCenter),
    };
    let gap = match request.placement {
        PopoverPlacement::Trailing | PopoverPlacement::Centred => ThemeSpace::RELATED,
        PopoverPlacement::Above => -ThemeSpace::RELATED,
    };
    let popover = GpuiPopover {
        theme,
        width: request.width,
        flush: request.flush,
        arrow: PopoverArrow::Toward(control),
        content: request.content.clone().into_any_element(),
    };
    anchored()
        .snap_to_window_with_margin(WINDOW_MARGIN)
        .attach(target, corner)
        .anchor(edge)
        .offset(point(px(0.), gap))
        .child(popover)
}
