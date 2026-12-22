//! Work limits shared by GPUI interaction tests.

/// One discrete input may draw when GPUI handles the press and when it handles the release.
pub const DISCRETE_INPUT_DRAWS: usize = 2;

/// The resize in `screen_reads::flipped_resize_and_glide` delivers one viewport.
pub const FLIPPED_RESIZE_DRAWS: usize = 2;
/// A quarter-second glide at 60 Hz includes its initial draw and one cleanup draw.
pub const FLIPPED_RESIZE_AND_GLIDE_DRAWS: usize = 17;
/// `screen_reads::glide_at_120_hz` includes its initial draw and one cleanup draw.
pub const GLIDE_AT_120_HZ_DRAWS: usize = 32;
