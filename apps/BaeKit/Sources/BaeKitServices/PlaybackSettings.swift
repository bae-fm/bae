import BaeKit

/// How playback is set: its volume, whether it is muted, and its repeat mode.
/// The volume and mute come from core's playback values, and the repeat mode
/// from its queue status.
public struct PlaybackSettings: Equatable, Sendable {
    public let volume: Float
    public let isMuted: Bool
    public let repeatMode: BridgeRepeatMode

    public init(volume: Float, isMuted: Bool, repeatMode: BridgeRepeatMode) {
        self.volume = volume
        self.isMuted = isMuted
        self.repeatMode = repeatMode
    }
}
