//! The rectangle the apps' motions place things with.

/// A rectangle in logical points, from the leading edge and the top of what it
/// is placed in, such as a view or a list's rows.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeRect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}
