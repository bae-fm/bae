import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI

struct PreviewProgressView: View {
    @CountsBody(PreviewProgressView.self)
    private var countsBody

    @Environment(PlaybackStore.self)
    private var playbackStore
    let onSeek: (Double) -> Void

    var body: some View {
        MacSeekBar(
            line: playbackStore.previewLine,
            showRemainingTime: false,
            onSeek: onSeek,
            onToggleRemainingTime: nil
        )
        .countsLayout(countsBody)
    }
}
