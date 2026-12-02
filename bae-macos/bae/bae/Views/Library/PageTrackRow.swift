import BaeKit
import SwiftUI

/// A track in a page's list, where no click plays: a work's recording or a
/// composer's track credit. A double-click opens the track's album at the
/// track, and the person picks tracks together, drags them out and opens the
/// track menu on it as in every track list.
struct PageTrackRow: View {
    let track: BridgeListedTrack
    /// The ids of the page's tracks in the order it lists them, as far as the
    /// page holds them.
    let order: () -> [String]

    @Environment(\.listedTrackActions)
    private var actions
    @Environment(PlaybackStore.self)
    private var playbackStore

    @State
    private var hovering = false

    var body: some View {
        MacTrackRow(
            listed: track,
            isCurrent: playbackStore.nowPlaying.trackId == track.trackId,
            hover: hovering,
            picked: actions.picks.contains(track.trackId),
            bleed: true
        )
        .onHover { hovering = $0 }
        .opensAlbumOnDoubleClick(track)
        .picksTrack(track.trackId, among: order)
        .listedTrackMenu(track, picksTracks: true)
    }
}
