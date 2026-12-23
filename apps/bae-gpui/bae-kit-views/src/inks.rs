use gpui::Rgba;

/// The colors a component's words take.
#[derive(Clone, Copy)]
pub(crate) struct Inks {
    pub primary: Rgba,
    pub secondary: Rgba,
}
