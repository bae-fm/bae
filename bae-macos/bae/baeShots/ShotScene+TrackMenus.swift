import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    /// `window` with a track list's track menu drawn open at `origin`, as the
    /// boards draw it, Go to album highlighted. `playing` is the menu of the
    /// playing track, which has no Play; `removal` is what the list adds to
    /// take its track out.
    @MainActor
    static func withTrackMenu<Window: View>(
        _ window: Window,
        at origin: CGPoint,
        playing: Bool = false,
        removal: TrackRemoval? = nil
    ) -> some View {
        ZStack(alignment: .topLeading) {
            window
            MacMenuInPlace(
                {
                    TrackMenu(
                        trackId: "board-track",
                        targets: ["board-track"],
                        picking: nil,
                        onPlay: playing ? nil : {},
                        onAddNext: { _ in },
                        onAddToQueue: { _ in },
                        onExportTrack: { _ in },
                        onShowCredits: {},
                        rating: .stars(mine: nil),
                        onRate: { _ in },
                        onSetHearted: { _ in },
                        playlists: trackMenuPlaylists,
                        onGoToAlbum: {},
                        removal: removal
                    )
                },
                // Go to album: Play, Play next, Add to queue, a divider,
                // Rate, Add to playlist, Credits and Save as… come before it.
                highlighted: playing ? 8 : 9
            )
            .padding(.leading, origin.x)
            .padding(.top, origin.y)
        }
    }

    /// The playlists a track menu offers to add its track to: none made yet,
    /// so the menu ends in New playlist….
    private static let trackMenuPlaylists = TrackPlaylistChoices(
        listing: BridgePlaylistListing(
            listed: [],
            addTargets: [],
            total: 0,
            addTargetCount: 0,
            canCreate: true
        ),
        onAdd: { _, _ in },
        onNewPlaylist: { _ in }
    )
}
