import AlbumTracks
import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// A track in a page's list, where no click plays: a work's recording or a
/// composer's track credit. A double-click opens the track's album at the
/// track, and the person picks tracks together, drags them out and opens the
/// track menu on it as in every track list.
public struct PageTrackRow: View {
    @CountsBody(PageTrackRow.self)
    private var countsBody

    let track: BridgeListedTrack
    /// What playback does with the track while it is the current track.
    let current: BridgeCurrentTrackState?
    /// The list the row is in, which core reads the order of the page's
    /// tracks from.
    let list: BridgeTrackList

    @Environment(\.listedTrackActions)
    private var actions

    @State
    private var hovering = false

    public init(
        track: BridgeListedTrack,
        current: BridgeCurrentTrackState?,
        list: BridgeTrackList
    ) {
        self.track = track
        self.current = current
        self.list = list
    }

    public var body: some View {
        MacTrackRow(
            listed: track,
            current: current,
            hover: hovering,
            picked: actions.picks.contains(track.trackId),
            bleed: true
        )
        .onHover { hovering = $0 }
        .opensAlbumOnDoubleClick(track)
        .picksTrack(track.trackId, in: list)
        .listedTrackMenu(track, picksIn: list)
        .countsLayout(countsBody)
    }
}
