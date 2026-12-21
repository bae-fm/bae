import AlbumTracks
import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// A skeleton row shown while its queue entry loads.
struct MacQueuePlaceholderRow: View {
    @CountsBody(MacQueuePlaceholderRow.self)
    private var countsBody

    /// The height of a detail line's bar.
    private static let detailBarHeight: CGFloat = 10

    var body: some View {
        HStack(spacing: MacTrackRow.gap) {
            MacPlaceholderLine(
                width: MacQueueRow.artworkSize,
                height: MacQueueRow.artworkSize,
                radius: ThemeRadius.artwork
            )
            VStack(
                alignment: .leading,
                spacing: ThemeSpace.inline + ThemeSpace.hairline
            ) {
                MacPlaceholderLine(width: 140, height: 12)
                MacPlaceholderLine(width: 90, height: Self.detailBarHeight)
            }
            Spacer()
        }
        .padding(.horizontal, MacTrackRow.inset)
        .frame(height: MacTrackRow.listedHeight)
        .countsLayout(countsBody)
    }
}
