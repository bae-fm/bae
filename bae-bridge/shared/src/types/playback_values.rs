/// One local file range to audition, by sample bounds only: an import
/// candidate has no byte seek positions yet.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePreviewTarget {
    /// The file's path as coven's bytes (`coven::path_bytes`), which the app
    /// sends back to play it.
    pub path: Vec<u8>,
    /// The file's name, as the preview shows what it plays. Playing a target
    /// reads only its path and samples.
    pub name: String,
    pub start_sample: u64,
    pub end_sample: Option<u64>,
}

impl BridgePreviewTarget {
    pub fn from_core(target: bae_track_audio::PreviewTarget) -> Self {
        let name = target.name();
        let (path, start_sample, end_sample) = target.into_sample_range();
        Self { path: coven::path_bytes(&path), name, start_sample, end_sample }
    }

    pub fn into_core(self) -> Result<bae_track_audio::PreviewTarget, crate::BridgeError> {
        Ok(bae_track_audio::PreviewTarget::sample_range(
            crate::from_app::path(self.path)?,
            self.start_sample,
            self.end_sample,
        ))
    }
}

/// The prompt's title for the side or disc `ended`, which takes its heading
/// ("Side A", "Disc 2") as `heading`.
#[uniffi::export]
pub fn bridge_side_pause_title_key(ended: crate::BridgeSideHeading) -> String {
    match ended {
        crate::BridgeSideHeading::Sided { .. } => "core.playback.pause.side_ended.title",
        crate::BridgeSideHeading::Disc { .. } => "core.playback.pause.disc_ended.title",
    }
    .to_string()
}

/// The prompt's checkbox that keeps pausing at boundaries like the one that
/// ended.
#[uniffi::export]
pub fn bridge_side_pause_keep_pausing_key(ended: crate::BridgeSideHeading) -> String {
    match ended {
        crate::BridgeSideHeading::Sided { .. } => "core.playback.pause.side_ended.keep_pausing",
        crate::BridgeSideHeading::Disc { .. } => "core.playback.pause.disc_ended.keep_pausing",
    }
    .to_string()
}
