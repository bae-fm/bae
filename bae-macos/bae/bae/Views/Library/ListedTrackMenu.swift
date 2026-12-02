import BaeKit
import SwiftUI

extension View {
    /// Opens the track menu on a right click of this row, and Credits in a
    /// popover from it. `play` is what the menu's Play does where the list
    /// plays from its own place (a playlist from the entry, the queue from
    /// the entry); `nil` plays the track's release from the track.
    /// `removal` is what takes the track out of the list, where the person
    /// can. `order` gives the ids of the list's rows in the order it shows
    /// them, in a list where the person picks several tracks: the menu of a
    /// row among them acts on all of them in that order.
    func listedTrackMenu(
        _ track: BridgeListedTrack,
        play: (() -> Void)? = nil,
        removal: TrackRemoval? = nil,
        among order: (() -> [String])? = nil
    ) -> some View {
        modifier(
            ListedTrackMenu(
                track: MenuTrack(track),
                play: play,
                playing: false,
                removal: removal,
                order: order
            )
        )
    }

    /// Opens the track menu of the playing track on a right click of this
    /// view, which has no Play or removal; nothing opens while `track` is
    /// `nil`.
    @ViewBuilder
    func playingTrackMenu(_ track: MenuTrack?) -> some View {
        if let track {
            modifier(
                ListedTrackMenu(
                    track: track,
                    play: nil,
                    playing: true,
                    removal: nil,
                    order: nil
                )
            )
        }
        else {
            self
        }
    }

    /// Opens the track's album at the track on a double-click of this row, in
    /// a list where no double-click plays.
    func opensAlbumOnDoubleClick(_ track: BridgeListedTrack) -> some View {
        modifier(OpensAlbumOnDoubleClick(track: MenuTrack(track)))
    }
}

/// The track menu of a row in a track list other than the album page, or of
/// the playing track.
private struct ListedTrackMenu: ViewModifier {
    let track: MenuTrack
    let play: (() -> Void)?
    /// Whether this is the playing track's menu, which has no Play.
    let playing: Bool
    let removal: TrackRemoval?
    /// The ids of the list's rows in the order it shows them; nil in a list
    /// where the person cannot pick tracks.
    let order: (() -> [String])?

    @Environment(\.listedTrackActions)
    private var actions

    @State
    private var isShowingCredits = false
    /// The heart the person chose for the track, until its write returns.
    @State
    private var pendingHeart = PendingHeart()

    func body(content: Content) -> some View {
        content
            .macContextMenu {
                TrackMenu(
                    trackId: track.id,
                    targets: order.map {
                        actions.picks.targets(for: track.id, in: $0())
                    } ?? [track.id],
                    picking: order.map { order in
                        TrackPicking(
                            onExtend: { targetId in
                                actions.picks.extend(to: targetId, in: order())
                            },
                            onPlay: actions.playTracks,
                            onAddNext: actions.addNext,
                            onAddToQueue: actions.addToQueue
                        )
                    },
                    onPlay: playing
                        ? nil : play ?? { actions.playRelease(track) },
                    onAddNext: { actions.addNext([$0]) },
                    onAddToQueue: { actions.addToQueue([$0]) },
                    onExportTrack: actions.saveAs,
                    onShowCredits: { isShowingCredits = true },
                    rating: shownRating,
                    onRate: { actions.rate(track.id, $0) },
                    onSetHearted: { hearted in
                        let actions = actions
                        let trackId = track.id
                        pendingHeart.choose(hearted) {
                            await actions.setHearted(trackId, $0)
                        }
                    },
                    playlists: actions.playlists(),
                    onGoToAlbum: { actions.goToAlbum(track) },
                    removal: removal
                )
            }
            .macPopover(isPresented: $isShowingCredits, arrowEdge: .bottom) {
                credits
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
    private var credits: some View {
        let actions = actions
        return MacTrackCredits(
            reads: actions.credits,
            trackId: track.id,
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
    let track: MenuTrack

    @Environment(\.listedTrackActions)
    private var actions

    func body(content: Content) -> some View {
        content
            .contentShape(Rectangle())
            .onTapGesture(count: 2) { actions.goToAlbum(track) }
    }
}
