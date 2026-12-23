use gpui::Pixels;

#[derive(Default)]
pub struct HeaderCollapse(f32);

impl HeaderCollapse {
    /// How far a view scrolls before the heading over it has collapsed, in points.
    pub const TRACK: f32 = 64.0;

    pub fn progress(&self) -> f32 {
        self.0
    }

    /// Returns the progress to apply in this scroll frame if it changed.
    pub fn update(&mut self, offset: Pixels) -> Option<f32> {
        let progress = (f32::from(offset) / Self::TRACK).clamp(0.0, 1.0);
        if progress == self.0 {
            return None;
        }
        self.0 = progress;
        Some(progress)
    }
}
