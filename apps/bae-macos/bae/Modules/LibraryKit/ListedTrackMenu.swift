import AlbumTracks
import BaeKit
import BaeKitServices
import MacServices
import SwiftUI

extension View {
    /// Opens the track menu on a right click of this row, and Credits in a
    /// popover from it. `play` is what the menu's Play does where the list
    /// plays from its own place (a playlist from the entry, the queue from
    /// the entry); `nil` plays the track's release from the track.
    /// `removal` is what takes the track out of the list, where the person
    /// can. `picksIn` is the list the person picks several tracks in: the
    /// menu of a row among them acts on all of them, and core orders them as
    /// the list shows them.
    public func listedTrackMenu(
        _ track: BridgeListedTrack,
        play: (() -> Void)? = nil,
        removal: TrackRemoval? = nil,
        picksIn list: BridgeTrackList
    ) -> some View {
        modifier(
            ListedTrackMenu(
                track: track,
                kind: .listed(play: play, removal: removal, list: list)
            )
        )
    }

    /// Opens the track menu of the playing track on a right click of this
    /// view, which has no Play or removal; nothing opens while `track` is
    /// `nil`.
    @ViewBuilder
    public func playingTrackMenu(_ track: BridgeListedTrack?) -> some View {
        if let track {
            modifier(ListedTrackMenu(track: track, kind: .playing))
        }
        else {
            self
        }
    }

    /// Opens the track's album at the track on a double-click of this row, in
    /// a list where no double-click plays.
    public func opensAlbumOnDoubleClick(_ track: BridgeListedTrack) -> some View
    {
        modifier(OpensAlbumOnDoubleClick(track: track))
    }
}

/// The track menu of a row in a track list other than the album page, or of
/// the playing track.
private struct ListedTrackMenu: ViewModifier {
    /// Which track's menu this is.
    enum Kind {
        /// The playing track's menu, which has no Play or removal and acts
        /// on the track alone.
        case playing
        /// A row of a list. `play` is nil where the track's release plays
        /// from the track; `list` is the list the person picks several
        /// tracks in.
        case listed(
            play: (() -> Void)?,
            removal: TrackRemoval?,
            list: BridgeTrackList
        )
    }

    let track: BridgeListedTrack
    let kind: Kind

    @Environment(\.listedTrackActions)
    private var actions

    @State
    private var isShowingCredits = false
    /// The heart the person chose for the track, until its write returns.
    @State
    private var pendingHeart = PendingHeart()
    @Environment(Library.self)
    private var library: Library?

    func body(content: Content) -> some View {
        content
            .macContextMenu {
                TrackMenu(
                    trackId: track.trackId,
                    targets: list == nil
                        ? [track.trackId]
                        : actions.picks.targets(for: track.trackId),
                    picking: list.map { list in
                        PickedTrackActions(
                            onPlay: { actions.playPicked(list, $0) },
                            onAddNext: { actions.addNext(list, $0) },
                            onAddToQueue: { actions.addToQueue(list, $0) }
                        )
                    },
                    onPlay: onPlay,
                    onAddNext: { actions.addNext(.release, [$0]) },
                    onAddToQueue: { actions.addToQueue(.release, [$0]) },
                    onExportTrack: actions.saveAs,
                    onShowCredits: { isShowingCredits = true },
                    rating: shownRating,
                    onRate: { actions.rate(track.trackId, $0) },
                    onSetHearted: { hearted in
                        let actions = actions
                        let trackId = track.trackId
                        pendingHeart.choose(
                            hearted,
                            counting: library?.unanswered
                        ) {
                            await actions.setHearted(trackId, $0)
                        }
                    },
                    playlists: actions.playlists(list ?? .release),
                    onGoToAlbum: { actions.goToAlbum(track) },
                    removal: removal
                )
            }
            .macPopover(isPresented: $isShowingCredits, arrowEdge: .bottom) {
                credits.equatable()
            }
    }

    /// The list the person picks several tracks in; nil for the playing
    /// track, which acts on itself alone.
    private var list: BridgeTrackList? {
        if case .listed(_, _, let list) = kind { return list }
        return nil
    }

    private var removal: TrackRemoval? {
        if case .listed(_, let removal, _) = kind { return removal }
        return nil
    }

    /// What the menu's Play does: nothing for the playing track, which has no
    /// Play, and otherwise the list's own play or the track's release from
    /// the track.
    private var onPlay: (() -> Void)? {
        switch kind {
        case .playing:
            nil
        case .listed(let play, _, _):
            play ?? { actions.playRelease(track) }
        }
    }

    /// The track's rating, with the heart the person just chose in place of
    /// the one the read holds until the write returns.
    private var shownRating: BridgeTrackRating {
        guard let choice = pendingHeart.choice, case .heart = track.rating
        else {
            return track.rating
        }
        return .heart(hearted: choice)
    }

    /// The track's Credits. The popover is hosted in a window of its own, so
    /// the view gets what it reads and opens as values.
    private var credits: MacTrackCredits {
        let actions = actions
        return MacTrackCredits(
            reads: actions.credits,
            trackId: track.trackId,
            onOpen: { link in
                isShowingCredits = false
                actions.openLink(link)
            },
            onOpenWork: { workId in
                isShowingCredits = false
                actions.openWork(workId)
            },
            onClose: { isShowingCredits = false }
        )
    }
}

private struct OpensAlbumOnDoubleClick: ViewModifier {
    let track: BridgeListedTrack

    @Environment(\.listedTrackActions)
    private var actions

    func body(content: Content) -> some View {
        content
            .contentShape(Rectangle())
            .onTapGesture(count: 2) { actions.goToAlbum(track) }
    }
}
