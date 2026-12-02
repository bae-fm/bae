import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    /// The windows whose track menu opens from somewhere other than a list of
    /// a side pane: the now-playing bar and a work's recordings.
    static let trackMenuScenes: [ShotScene] = [
        ShotScene(
            id: "mac.playback.bar.track-menu",
            size: CGSize(width: 1200, height: 760),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            let uiStore = UiStore()
            let backing = boardLibraryBacking(uiStore: uiStore, albumCount: 6)
            let images = coverStore()
            let window = ShotScenes.libraryWindow(
                uiStore: uiStore,
                backing: backing,
                playbackStore: boardPlayback(),
                images: images,
                size: CGSize(width: 1200, height: 760)
            )
            return ShotStage(
                AnyView(
                    withTrackMenu(
                        window,
                        at: CGPoint(x: 90, y: 512),
                        playing: true
                    )
                ),
                images: images
            ) { (backing.session.albums.list?.positionCount ?? 0) > 0 }
        },
        ShotScene(
            id: "mac.library.work.track-menu",
            size: CGSize(width: 1200, height: 900),
            frame: .window(title: "bae", titleBar: .hidden)
        ) {
            let uiStore = UiStore()
            uiStore.setLibraryBrowserMode(.composers)
            let backing = LibraryView.previewComposerBacking(uiStore: uiStore)
            let images = coverStore()
            let window = ShotScenes.libraryWindow(
                uiStore: uiStore,
                backing: backing,
                playbackStore: boardPlayback(),
                images: images,
                size: CGSize(width: 1200, height: 900)
            )
            return ShotStage(
                AnyView(
                    withTrackMenu(window, at: CGPoint(x: 700, y: 628))
                ),
                images: images
            ) { backing.session.composers.list != nil }
        },
    ]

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
