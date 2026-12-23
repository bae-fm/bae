//! A box whose four corners each have their own radius.

use gpui::{Corners, Pixels, Styled};

/// Round `element`'s corners as `corners` says.
pub fn rounded<S: Styled>(element: S, corners: Corners<Pixels>) -> S {
    element
        .rounded_tl(corners.top_left)
        .rounded_tr(corners.top_right)
        .rounded_bl(corners.bottom_left)
        .rounded_br(corners.bottom_right)
}
