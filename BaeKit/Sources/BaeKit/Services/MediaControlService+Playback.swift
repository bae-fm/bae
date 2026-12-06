extension MediaControlService {
    // MARK: - Playback values

    /// Take the library playback state core's playback values say, and show
    /// what Now Playing shows (`showCurrent`).
    public func applyValues(
        _ values: BridgePlaybackValues,
        images: ImageStore
    ) {
        latestState = values.state
        showCurrent(images: images)
    }

    /// Take what the preview player holds, and show what Now Playing shows
    /// (`showCurrent`).
    public func applyPreview(
        _ preview: BridgePreviewState,
        images: ImageStore
    ) {
        latestPreview = preview
        showCurrent(images: images)
    }

    /// Translate the latest values onto the platform's single Now Playing
    /// surface: the preview clip while the preview player holds one, else the
    /// library playback in `latestState`. A track or clip no elapsed time has
    /// been written for yet takes the latest timeline's line, which can arrive
    /// before the values that show it. One already moving keeps its line,
    /// rebased at a new rate, until core's timeline tells the next.
    private func showCurrent(images: ImageStore) {
        switch latestPreview {
        case .playing(let target, let durationMs):
            showPreview(target: target, durationMs: durationMs, isPlaying: true)
        case .paused(let target, let durationMs):
            showPreview(
                target: target,
                durationMs: durationMs,
                isPlaying: false
            )
        case .idle:
            guard let latestState else {
                return
            }
            updateNowPlaying(state: latestState, images: images)
        }
        if anchor == nil {
            showLatestTimeline()
        }
    }

    private func showPreview(
        target: BridgePreviewTarget,
        durationMs: UInt64,
        isPlaying: Bool
    ) {
        #if os(macOS)
            updatePreviewNowPlaying(
                target: target,
                durationMs: durationMs,
                isPlaying: isPlaying
            )
        #endif
    }
}
