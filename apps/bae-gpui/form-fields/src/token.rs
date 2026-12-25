//! A value of a name pattern as a chip: its name in the accent on a tint of the accent. A field
//! with chips draws each of its values as one, among its typed text.

use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiThemeTextStyle, ThemeOpacity, ThemeRadius, ThemeSpace},
};
use bae_gpui_bae_kit_views::shot_elements::{paint_element, Role, Semantics};
use gpui::{
    canvas, fill, point, px, size, App, Bounds, Font, IntoElement, Pixels, Rgba, SharedString,
    Styled, TextAlign, TextStyle, Window,
};

use crate::{
    field_line::{FieldLine, Places},
    letter_order::{line_direction, LetterOrder},
};

pub struct GpuiToken {
    name: SharedString,
    font: Font,
    accent: Rgba,
    line: FieldLine,
}

impl GpuiToken {
    /// The space outside the chip at each side, between it and what is beside it.
    pub(crate) const MARGIN: Pixels = ThemeSpace::LINE;

    /// The token of the value named `name`, in `font` at the size of body text.
    pub fn new(name: SharedString, font: Font, accent: Rgba, window: &Window) -> Self {
        let size = GpuiThemeTextStyle::BODY.size;
        let direction = line_direction(&name);
        let line = FieldLine::shape(&name, direction, font.clone(), size, accent.into(), window);
        Self { name, font, accent, line }
    }

    /// The width of the chip, without the space outside it.
    pub(crate) fn width(&self) -> Pixels {
        self.line.line.width() + ThemeSpace::RELATED * 2.
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    /// The places of the name's letters across the chip, whose ends are at the chip's edges.
    pub(crate) fn name_places(&self) -> Places {
        let order = LetterOrder::line(&self.name, 0, line_direction(&self.name));
        let mut edges = self
            .line
            .edges(order.letters(), 0)
            .into_iter()
            .map(|x| ThemeSpace::RELATED + x)
            .collect::<Vec<_>>();
        *edges.first_mut().expect("a line has an edge") = px(0.);
        *edges.last_mut().expect("a line has an edge") = self.width();
        Places { order, edges }
    }

    /// Paints the chip in `bounds`, which are as wide as [`Self::width`].
    pub(crate) fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let tint = self.accent.opacity(ThemeOpacity::TINT);
        window.paint_quad(fill(bounds, tint).corner_radii(ThemeRadius::CHIP));
        let at = bounds.origin + point(ThemeSpace::RELATED, px(0.));
        let name = Bounds::new(at, size(self.line.line.width(), bounds.size.height));
        paint_element(self.semantics(), name, window, cx, |window, cx| {
            self.line
                .line
                .paint(at, bounds.size.height, TextAlign::Left, None, window, cx)
                .expect("the token's shaped name can paint");
        });
    }

    /// The token on its own, outside a field, where a screen reader reads its name.
    pub fn element(self) -> impl IntoElement {
        let width = self.width();
        let height = GpuiThemeTextStyle::BODY.line_height.expect("body text has a line height");
        let name = self.name.clone();
        canvas(
            move |bounds, window, _| {
                window.a11y_text(bounds, || TextDirection::without_isolates(&name));
            },
            move |bounds, (), window, cx| self.paint(bounds, window, cx),
        )
        .flex_none()
        .mx(Self::MARGIN)
        .w(width)
        .h(height)
    }

    /// What a shot records of the chip's name.
    fn semantics(&self) -> Semantics {
        let mut semantics = Semantics::new(Role::Text, "Text");
        semantics.label = Some(self.name.to_string());
        semantics.text = Some(TextStyle {
            font_family: self.font.family.clone(),
            font_features: self.font.features.clone(),
            font_fallbacks: self.font.fallbacks.clone(),
            font_weight: self.font.weight,
            font_style: self.font.style,
            font_size: GpuiThemeTextStyle::BODY.size.into(),
            color: self.accent.into(),
            ..TextStyle::default()
        });
        semantics
    }
}
