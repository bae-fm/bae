import AlbumTracks
import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// The list row for a queued track, with its playback and removal actions and
/// the track menu.
struct MacQueueRow: View {
    @CountsBody(MacQueueRow.self)
    private var countsBody

    let item: BridgeQueueEntry
    let isHovered: () -> Bool
    let onHoverChanged: (Bool) -> Void
    let onSkipTo: (String) -> Void
    let onRemove: (String) -> Void
    /// The lane the row is in, which core reads the order of its tracks
    /// from.
    let list: BridgeTrackList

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
        .picksTrack(item.track.trackId, in: list, drags: false)
        .listedTrackMenu(
            item.track,
            play: { onSkipTo(item.id) },
            removal: .fromQueue { onRemove(item.id) },
            picksIn: list
        )
        .countsLayout(countsBody)
    }
}
