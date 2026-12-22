use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor};
use gpui::{canvas, fill, px, Axis, IntoElement, Styled, Window};

/// A one-device-pixel rule across a pane or down its edge.
pub struct GpuiDivider {
    axis: Axis,
}

impl GpuiDivider {
    pub fn horizontal() -> Self {
        Self { axis: Axis::Horizontal }
    }

    pub fn vertical() -> Self {
        Self { axis: Axis::Vertical }
    }

    pub fn element(self, theme: GpuiTheme, window: &Window) -> impl IntoElement {
        let thickness = px(1. / window.scale_factor());
        let color = theme.color(GpuiThemeColor::HAIRLINE);
        let axis = self.axis;
        let line = canvas(
            |_, _, _| (),
            move |mut bounds, (), window, _| {
                // GPUI snaps the quad's edges separately. Snap the near edge
                // before adding one device pixel so the far edge stays one pixel away.
                match axis {
                    Axis::Horizontal => bounds.origin.y = window.pixel_snap(bounds.origin.y),
                    Axis::Vertical => bounds.origin.x = window.pixel_snap(bounds.origin.x),
                }
                window.paint_quad(fill(bounds, color));
            },
        )
        .flex_shrink_0();
        match axis {
            Axis::Horizontal => line.w_full().h(thickness),
            Axis::Vertical => line.w(thickness).h_full(),
        }
    }
}
