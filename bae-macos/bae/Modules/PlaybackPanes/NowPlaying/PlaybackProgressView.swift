import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI

struct PlaybackProgressView: View {
    @CountsBody(PlaybackProgressView.self)
    private var countsBody

    /// The store whose track line the bar follows, read here so that a new
    /// line re-evaluates this view alone.
    let playbackStore: PlaybackStore
    /// The parts of the same track whose bytes are here; `nil` while no
    /// track plays.
    let buffered: LatestSource<BridgeTrackBuffered>?
    let showRemainingTime: Bool
    let onSeek: (Double) -> Void
    let onToggleRemainingTime: () -> Void

    var body: some View {
        MacSeekBar(
            line: playbackStore.trackLine,
            buffered: buffered,
            showRemainingTime: showRemainingTime,
            showsIdleClock: true,
            onSeek: onSeek,
            onToggleRemainingTime: onToggleRemainingTime
        )
        .countsLayout(countsBody)
    }
}
