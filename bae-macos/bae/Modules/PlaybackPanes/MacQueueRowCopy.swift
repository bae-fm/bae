import AlbumTracks
import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// The copy of a queue row that follows the pointer while the person drags
/// the row: the row drawn as it is, with its remove button's place, which
/// plays, picks, removes and opens no menu.
struct MacQueueRowCopy: View {
    @CountsBody(MacQueueRowCopy.self)
    private var countsBody

    let item: BridgeQueueEntry

    @Environment(\.listedTrackActions)
    private var actions
    @Environment(PlaybackStore.self)
    private var playbackStore

    var body: some View {
        MacTrackRow(
            listed: item.track,
            isCurrent: playbackStore.nowPlaying.trackId == item.track.trackId,
            hover: false,
            picked: actions.picks.contains(item.track.trackId),
            onRemove: {}
        )
        .countsLayout(countsBody)
    }
}
