use bae_bridge_playback::BridgeRepeatMode;

/// How playback is set: its volume, whether it is muted, and its repeat mode. The volume and mute
/// come from core's playback values, and the repeat mode from its queue status.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaybackSettings {
    pub volume: f32,
    pub is_muted: bool,
    pub repeat_mode: BridgeRepeatMode,
}
