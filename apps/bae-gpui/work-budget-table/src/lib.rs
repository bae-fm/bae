//! Work limits shared by GPUI interaction tests.

/// One discrete input may draw when GPUI handles the press and when it handles the release.
pub const DISCRETE_INPUT_DRAWS: usize = 2;

/// The resize in `screen_reads::flipped_resize` delivers one viewport.
pub const FLIPPED_RESIZE_DRAWS: usize = 2;
/// `screen_reads::glide_at_60_hz` includes its initial draw and one cleanup draw.
pub const GLIDE_AT_60_HZ_DRAWS: usize = 17;
/// `screen_reads::glide_at_120_hz` includes its initial draw and one cleanup draw.
pub const GLIDE_AT_120_HZ_DRAWS: usize = 32;

/// `storage_transfers::transfer_leaf_tests::reused_file_slot_glides_at_60_hz`.
pub const REUSED_FILE_SLOT_GLIDE_AT_60_HZ_DRAWS: usize = 17;
/// `storage_transfers::transfer_leaf_tests::reused_file_slot_glides_at_120_hz`.
pub const REUSED_FILE_SLOT_GLIDE_AT_120_HZ_DRAWS: usize = 32;
