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
    /// The ids of the tracks in the row's lane, in the order the lane shows
    /// them, which picking several tracks follows.
    var order: () -> [String] = { [] }

    static let artworkSize = MacTrackRow.coverSize

    @Environment(\.listedTrackActions)
    private var actions
    @Environment(PlaybackStore.self)
    private var playbackStore

    var body: some View {
        MacTrackRow(
            listed: item.track,
            isCurrent: playbackStore.nowPlaying.trackId == item.track.trackId,
            hover: isHovered(),
            picked: actions.picks.contains(item.track.trackId),
            onRemove: { onRemove(item.id) }
        )
        .onHover(perform: onHoverChanged)
        .onTapGesture(count: 2) {
            onSkipTo(item.id)
        }
        .picksTrack(item.track.trackId, among: order, drags: false)
        .listedTrackMenu(
            item.track,
            play: { onSkipTo(item.id) },
            removal: .fromQueue { onRemove(item.id) },
            picksTracks: true
        )
    }
}
