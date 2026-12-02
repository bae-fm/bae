import BaeKit
import SwiftUI

/// The list row for a queued track, with its playback and removal actions and
/// the track menu.
struct MacQueueRow: View {
    let item: BridgeQueueEntry
    let isHovered: () -> Bool
    let onHoverChanged: (Bool) -> Void
    let onSkipTo: (String) -> Void
    let onRemove: (String) -> Void

    static let artworkSize = MacListRow.trackCoverSize
    static let horizontalInset = MacListRow.horizontalInset
    static let verticalInset = MacListRow.verticalInset

    var body: some View {
        MacListRow(
            coverSize: Self.artworkSize,
            cover: item.track.display.coverImage,
            title: item.track.display.title,
            subtitle: item.track.display.artistLine.text,
            duration: item.track.durationLabel,
            hover: isHovered(),
            removeFromQueue: { onRemove(item.id) }
        )
        .onHover(perform: onHoverChanged)
        .onTapGesture(count: 2) {
            onSkipTo(item.id)
        }
        .listedTrackMenu(
            item.track,
            play: { onSkipTo(item.id) },
            removal: .fromQueue { onRemove(item.id) }
        )
    }
}
