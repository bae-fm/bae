import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

@testable import ComponentShots
@testable import LibraryScreen
@testable import MacServices
@testable import PlaybackPanes
@testable import ShotStaging
@testable import ShotsHarness
@testable import bae
@testable import baeTestSupport

extension ShotScene {
    /// The queue open over the library window, with a track playing and
    /// after the playing track was deleted from the library.
    static var playbackScenes: [ShotScene] {
        [
            ShotScene(
                id: "mac.playback.queue",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                queueStage(isDrawn: hoverSecondEntry)
            },
            ShotScene(
                id: "mac.playback.queue.track-menu",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                queueStage(dressed: { window in
                    AnyView(
                        withTrackMenu(
                            window,
                            at: CGPoint(x: 900, y: 262),
                            removal: .fromQueue {}
                        )
                    )
                })
            },
            ShotScene(
                id: "mac.playback.queue.now-playing-menu",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                queueStage(dressed: { window in
                    AnyView(
                        withTrackMenu(
                            window,
                            at: CGPoint(x: 900, y: 150),
                            playing: true
                        )
                    )
                })
            },
            ShotScene(
                id: "mac.playback.queue.track-removed",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                let uiStore = UiStore()
                uiStore.setSidePanePresented(true)
                let backing = boardLibraryBacking(
                    uiStore: uiStore,
                    albumCount: 6
                )
                let playbackStore = boardPlayback(removedFromLibrary: true)
                let images = coverStore()
                let manual = manualQueue
                let upcoming = boardUpcoming
                let queue = Queue(upcomingQueries: { _ in
                    .fixed(upcoming, answers: UnansweredCount())
                })
                playbackStore.applyUpNext(
                    BridgeUpNext(count: UInt32(manual.count), entries: manual)
                )
                playbackStore.applyQueueStatus(
                    BridgeQueueStatus(
                        context: BridgePlaybackContext(
                            kind: .release,
                            sourceTitle: "Low Tide Hours"
                        ),
                        shuffled: false,
                        repeatMode: .off,
                        hasNext: true,
                        hasPrevious: false,
                        isEmpty: false
                    )
                )
                return ShotStage(
                    ShotScenes.libraryWindow(
                        uiStore: uiStore,
                        backing: backing,
                        playbackStore: playbackStore,
                        images: images,
                        size: CGSize(width: 1200, height: 760),
                        window: AnyView(
                            MacMainWindowContainer()
                                .layerEnvironment { $0.environment(queue) }
                        )
                    ),
                    images: images,
                    isReady: {
                        backing.session.albums.list?.positionCount == 6
                            && playbackStore.upcomingStackCount
                                == upcoming.count
                    }
                )
            },
            ShotScene(
                id: "mac.playback.queue.nothing-up-next",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                queueStage(
                    content: QueueShot(context: nil, manual: [], upcoming: [])
                )
            },
            ShotScene(
                id: "mac.playback.queue.tail-failed",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                queueStage(
                    content: QueueShot(
                        manual: [],
                        upcoming: Array(boardUpcoming.prefix(3)),
                        unreadFrom: 2
                    )
                )
            },
            ShotScene(
                id: "mac.playback.queue.these-tracks",
                size: CGSize(width: 1200, height: 760),
                frame: .window(title: "bae", titleBar: .hidden)
            ) {
                queueStage(
                    content: QueueShot(
                        context: BridgePlaybackContext(
                            kind: .tracks,
                            sourceTitle: nil
                        ),
                        manual: [],
                        upcoming: [
                            queueEntry(
                                "Tin Roof",
                                album: "Low Tide Hours",
                                duration: 341_000
                            ),
                            queueEntry(
                                "Margins",
                                album: "Northbound",
                                duration: 295_000
                            ),
                            queueEntry(
                                "Night Ferry",
                                album: "Driftwood",
                                duration: 276_000
                            ),
                        ]
                    )
                )
            },
        ]
    }

    /// What a queue scene's panel lists: what plays from, the Up next
    /// entries, and the tracks of the context.
    @MainActor
    private struct QueueShot {
        var context: BridgePlaybackContext? = BridgePlaybackContext(
            kind: .release,
            sourceTitle: "Low Tide Hours"
        )
        var manual = ShotScene.manualQueue
        var upcoming = ShotScene.boardUpcoming
        /// Where the context's tracks stop reading: the rows before it are
        /// read, and the read of the rest fails. `nil` when all of them read.
        var unreadFrom: Int?
    }

    /// The queue open over the library window, with a track playing, the
    /// window `dressed` as the scene needs: with a menu open over it, or as
    /// it is.
    private static func queueStage(
        content: QueueShot = QueueShot(),
        isDrawn: @escaping @MainActor (NSView) -> Bool = { _ in true },
        dressed: (AnyView) -> AnyView = { $0 }
    ) -> ShotStage {
        let uiStore = UiStore()
        uiStore.setSidePanePresented(true)
        let backing = boardLibraryBacking(
            uiStore: uiStore,
            albumCount: 6
        )
        let playbackStore = boardPlayback()
        playbackStore.applyUpNext(
            BridgeUpNext(
                count: UInt32(content.manual.count),
                entries: content.manual
            )
        )
        playbackStore.applyQueueStatus(queueStatus(content))
        let images = coverStore()
        let answers = UnansweredCount()
        let upcoming = content.upcoming
        let unreadFrom = content.unreadFrom
        let queue = Queue(upcomingQueries: { _ in
            guard let unreadFrom else {
                return .fixed(upcoming, answers: answers)
            }
            return .failing(
                LibraryView.unreadableError,
                after: unreadFrom,
                of: upcoming,
                answers: answers
            )
        })
        let window = ShotScenes.libraryWindow(
            uiStore: uiStore,
            backing: backing,
            playbackStore: playbackStore,
            images: images,
            size: CGSize(width: 1200, height: 760),
            window: AnyView(
                MacMainWindowContainer()
                    // Through the layer environment, which the side pane's own
                    // host draws with too.
                    .layerEnvironment { $0.environment(queue) }
            )
        )
        return ShotStage(
            dressed(AnyView(window)),
            images: images,
            isReady: {
                backing.session.albums.list?.delivered != nil
                    && answers.value == 0
                    && (content.context == nil
                        || playbackStore.upcomingStackCount == upcoming.count
                            && playbackStore.upcomingItem(
                                at: (unreadFrom ?? upcoming.count) - 1
                            ) != nil
                            && (unreadFrom == nil
                                || playbackStore.upcomingFailure != nil))
            },
            isDrawn: isDrawn
        )
    }

    /// Put the pointer over the second Up next row once the table shows it.
    private static func hoverSecondEntry(in host: NSView) -> Bool {
        for case let cell as QueueRowCell
            in SnapshotTestSupport.descendants(of: host)
        {
            if case .entry(.manual, let item?)? = cell.shown?.content,
                item.id == manualQueue[1].id
            {
                cell.host.setPointerInside(true)
                return true
            }
        }
        return false
    }

    /// What core says of the queue that `content` lists.
    private static func queueStatus(_ content: QueueShot)
        -> BridgeQueueStatus
    {
        BridgeQueueStatus(
            context: content.context,
            shuffled: false,
            repeatMode: .off,
            hasNext: true,
            hasPrevious: false,
            isEmpty: content.manual.isEmpty && content.upcoming.isEmpty
        )
    }

    fileprivate static let manualQueue = [
        queueEntry("Margins", album: "Northbound", duration: 295_000),
        queueEntry("Night Ferry", album: "Driftwood", duration: 276_000),
    ]

    fileprivate static let boardUpcoming = [
        ("Tin Roof", UInt64(341_000)),
        ("Margins", 295_000),
        ("Weather Report Card", 276_000),
        ("Old Dog", 177_000),
        ("Night Ferry", 276_000),
    ]
    .map {
        queueEntry(
            $0.0,
            album: "Low Tide Hours",
            duration: $0.1,
            stars: $0.0 == "Weather Report Card" ? .three : nil
        )
    }
}
