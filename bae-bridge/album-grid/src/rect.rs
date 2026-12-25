//! The rectangle the model places things with.

/// A rectangle in logical points, from the view's leading edge and either its top
/// or, in the laid rows, the top of the first row.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridRect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}
