//! The audio format of the boards' FLAC files.

use bae_gpui_bae_kit::BridgeAudioFormat;

/// 16-bit, 44.1 kHz stereo FLAC.
pub fn cd_flac() -> BridgeAudioFormat {
    BridgeAudioFormat {
        codec: "FLAC".into(),
        sample_rate_hz: 44_100,
        bits_per_sample: Some(16),
        bitrate_kbps: None,
        channels: 2,
    }
}
