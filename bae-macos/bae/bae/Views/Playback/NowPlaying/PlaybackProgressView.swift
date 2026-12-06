import BaeKit
import SwiftUI

struct PlaybackProgressView: View {
    /// The line the playing track follows; `nil` while no track plays.
    let line: PlaybackLine?
    /// The parts of the same track whose bytes are here; `nil` while no
    /// track plays.
    let buffered: LatestSource<BridgeTrackBuffered>?
    let showRemainingTime: Bool
    let onSeek: (Double) -> Void
    let onToggleRemainingTime: () -> Void

    var body: some View {
        MacSeekBar(
            line: line,
            buffered: buffered,
            showRemainingTime: showRemainingTime,
            showsIdleClock: true,
            onSeek: onSeek,
            onToggleRemainingTime: onToggleRemainingTime
        )
    }
}
