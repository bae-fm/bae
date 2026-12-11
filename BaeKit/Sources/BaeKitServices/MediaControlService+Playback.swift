import BaeKit

extension MediaControlService {
    // MARK: - Playback values

    /// Translate what core says the system's media controls show onto the
    /// platform's single Now Playing surface: the preview clip while the
    /// preview player holds one, else the library playback. A track or clip no
    /// elapsed time has been written for yet takes the latest timeline's
    /// line, which can arrive before the value that shows it. One already
    /// moving keeps its line, rebased at a new rate, until core's timeline
    /// tells the next.
    public func applyMedia(
        _ media: BridgeMediaControlPlayback,
        images: ImageStore
    ) {
        switch media {
        case .preview(let target, let durationMs, let isPlaying):
            #if os(macOS)
                updatePreviewNowPlaying(
                    target: target,
                    durationMs: durationMs,
                    isPlaying: isPlaying
                )
            #endif
        case .library(let state):
            updateNowPlaying(state: state, images: images)
        }
        if anchor == nil {
            showLatestTimeline()
        }
    }
}
