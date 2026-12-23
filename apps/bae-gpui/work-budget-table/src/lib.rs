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

/// A held part's quarter-second growth in `playback_panes_tests::fast_value_glide_tests`, its
/// first draw and its last included.
pub const HELD_STRETCH_GLIDE_AT_60_HZ_DRAWS: usize = 16;
pub const HELD_STRETCH_GLIDE_AT_120_HZ_DRAWS: usize = 31;

/// `playback_queue::ticking_label_tests::new_text_lays_nothing_out` changes just the label.
pub const TICKING_LABEL_TEXT_DRAWS: usize = 1;
/// `playback_queue::ticking_label_tests::new_widest_text_resizes` changes the label's width once.
pub const TICKING_LABEL_WIDTH_DRAWS: usize = 1;
/// `playback_queue::ticking_label_tests::test_a_label_that_lost_its_font_keeps_its_size` retains its last size.
pub const TICKING_LABEL_FONT_LOSS_DRAWS: usize = 0;
/// The 40-pixel fill in `playback_queue::playback_motion_tests` includes its first draw.
pub const PLAYBACK_FILL_DRAWS: usize = 41;
/// `playback_queue::playback_motion_tests::reduced_motion_requests_no_playback_frames` draws the reported position once.
pub const REDUCED_PLAYBACK_FILL_DRAWS: usize = 1;
