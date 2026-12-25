import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

@testable import AlbumTracks
@testable import Fixtures
@testable import LibraryScreen
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// The windows whose track menu opens from somewhere other than a list of
    /// a side pane: the now-playing bar and a work's recordings.
    static var trackMenuScenes: [ShotScene] {
        [
            ShotScene(
                id: "mac.playback.bar.track-menu",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                let uiStore = UiStore()
                let backing = boardLibraryBacking(uiStore: uiStore)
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
                workPage(height: 900) {
                    withTrackMenu($0, at: CGPoint(x: 700, y: 628))
                }
            },
            ShotScene(
                id: "mac.library.work",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                workPage(height: 760) { $0 }
            },
        ]
    }

    /// The board's Low Tide Suite as a page opened in place of the albums
    /// view, in a window `height` points tall, dressed by `dress`.
    @MainActor
    private static func workPage<Dressed: View>(
        height: CGFloat,
        _ dress: (AnyView) -> Dressed
    ) -> ShotStage {
        let uiStore = UiStore()
        let backing = LibraryView.previewWorkBacking(
            uiStore: uiStore,
            workPage: boardSuiteDetail
        )
        let projections = LibraryProjectionStore(library: backing.library)
        let images = coverStore()
        let window = ShotScenes.libraryWindow(
            uiStore: uiStore,
            backing: backing,
            playbackStore: boardPlayback(),
            images: images,
            projections: projections,
            size: CGSize(width: 1200, height: height)
        )
        return ShotStage(AnyView(dress(AnyView(window))), images: images) {
            projections.work.delivered
        }
    }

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

    /// The board's Low Tide Suite: its three parts, the two releases that
    /// carry it and two of its recordings.
    private static let boardSuiteDetail = WorkPageValue(
        work: BridgeWorkSummary(
            workId: "work-suite",
            title: "Low Tide Suite",
            composerNames: "Ada Lindqvist",
            representativeCover: cover("Blue Room Sessions")
        ),
        parts: ["I. Ebb", "II. Slack Water", "III. Flood"]
            .map { title in
                BridgeWorkSummary(
                    workId: "work-\(title)",
                    title: title,
                    composerNames: "Ada Lindqvist",
                    representativeCover: cover("Blue Room Sessions")
                )
            },
        releases: [
            BridgeWorkReleaseSummary(
                releaseId: "rel-blue-room",
                albumId: "album-blue-room",
                albumTitle: "Blue Room Sessions",
                name: .described(
                    year: nil,
                    media: bridgeMediaTerms(media: PreviewData.media(.cd))
                ),
                media: bridgeMediaTerms(media: PreviewData.media(.cd)),
                cover: cover("Blue Room Sessions")
            ),
            BridgeWorkReleaseSummary(
                releaseId: "rel-glass-harbor",
                albumId: "album-glass-harbor",
                albumTitle: "Glass Harbor",
                name: .named(name: "2014 reissue"),
                media: [.worded(label: .verbatim(text: "LP"))],
                cover: cover("Glass Harbor")
            ),
        ],
        tracks: [
            ("I. Ebb", 432_000), ("II. Slack Water", 408_000),
        ]
        .map { part, ms in
            BridgeListedTrack(
                trackId: "track-\(part)",
                display: BridgeTrackDisplay(
                    title: "Low Tide Suite: \(part)",
                    artistLine: .named("Northlight String Quartet"),
                    albumId: "album-blue-room",
                    releaseId: "rel-blue-room",
                    albumTitle: "Blue Room Sessions",
                    coverImage: cover("Blue Room Sessions")
                ),
                durationClock: BridgeDurationClock.length(ms: UInt64(ms)),
                durationMs: UInt64(ms),
                // The board's library rates with stars, so each row keeps
                // the empty slot for them after its length.
                rating: .stars(mine: nil)
            )
        }
        .map { BridgeTrackRow(track: $0, current: nil) },
        sections: BridgeWorkSections(
            childWorkCount: 3,
            releaseCount: 2,
            trackCount: 2
        )
    )

    /// The playlists a track menu offers to add its track to: none made yet,
    /// so the menu ends in New playlist….
    private static let trackMenuPlaylists = TrackPlaylistChoices(
        offer: .offered([], targetsEmpty: true),
        onAdd: { _, _ in },
        onNewPlaylist: { _ in },
        onShowDetails: { _ in }
    )
}
