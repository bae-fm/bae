use gpui::{point, px, BoxShadow, Hsla, Pixels};

/// A board's `box-shadow`, with the board's own numbers: `color`, `y` below the
/// face, blurred by `blur` and grown by `spread`.
///
/// `blur` is a CSS blur radius, which is twice the Gaussian's standard
/// deviation. GPUI's `BoxShadow::blur_radius` is the deviation itself, so GPUI
/// gets half of `blur`.
pub fn css_shadow(color: impl Into<Hsla>, y: Pixels, blur: Pixels, spread: Pixels) -> BoxShadow {
    BoxShadow {
        color: color.into(),
        offset: point(px(0.), y),
        blur_radius: blur / 2.,
        spread_radius: spread,
        inset: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpui_gets_half_the_css_blur_radius() {
        let blur_of = |css| css_shadow(gpui::black(), px(8.), px(css), px(0.)).blur_radius;

        assert_eq!(blur_of(24.), px(12.));
        assert_eq!(blur_of(0.), px(0.));
    }
}
