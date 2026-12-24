//! A measure that a view keeps from one draw to the next.

use gpui::Window;

/// What a view measured, kept until the view clears it. GPUI rounds a text's box to the window's
/// device pixels, so a measure fits only the scale it was made at.
pub struct KeptMeasure<T>(Option<ScaledMeasure<T>>);

struct ScaledMeasure<T> {
    measure: T,
    scale: f32,
}

impl<T> Default for KeptMeasure<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T: Clone> KeptMeasure<T> {
    /// The measure made at `window`'s scale, `None` where the view has to measure.
    pub fn get(&self, window: &Window) -> Option<T> {
        let kept = self.0.as_ref().filter(|kept| kept.scale == window.scale_factor());
        kept.map(|kept| kept.measure.clone())
    }

    /// Keep `measure`, made at `window`'s scale.
    pub fn keep(&mut self, measure: T, window: &Window) {
        self.0 = Some(ScaledMeasure { measure, scale: window.scale_factor() });
    }

    /// Forget the measure, as what it measured changed.
    pub fn clear(&mut self) {
        self.0 = None;
    }
}
