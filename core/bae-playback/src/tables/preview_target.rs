//! A preview target as playback's rows store it: the file's path in
//! `preview_path` and the stretch of it in `preview_start_sample` and
//! `preview_end_sample`.

use bae_track_audio::PreviewTarget;

/// `target`'s values for `preview_path`, `preview_start_sample` and
/// `preview_end_sample`, in that order.
pub(super) fn preview_target_values(target: &PreviewTarget) -> (Vec<u8>, u64, Option<u64>) {
    let (path, start_sample, end_sample) = target.clone().into_sample_range();
    (coven::path_bytes(&path), start_sample, end_sample)
}

/// Read a preview target from its stored path and sample bounds.
pub fn read_preview_target(
    path: Vec<u8>,
    start: u64,
    end: Option<u64>,
) -> Result<PreviewTarget, bae_store::DbError> {
    Ok(PreviewTarget::sample_range(bae_store::path_column::decode(path)?, start, end))
}
