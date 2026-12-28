import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

@testable import AlbumTracks
@testable import Fixtures
@testable import MacServices
@testable import PlaybackPanes
@testable import Playlists
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacSidePane`, one shot for each row of its preview.
    public static var macSidePaneScenes: [ShotScene] {
        [
            // `MacSidePane`, docked at the window's right: with a track playing,
            // paused, with a track that has no cover or no album, and with an
            // empty queue.
            queueTab(
                "mac.component.side-pane.playing",
                QueuePlaying(isPlaying: true, covered: true)
            ),
            queueTab(
                "mac.component.side-pane.paused",
                QueuePlaying(isPlaying: false, covered: true)
            ),
            queueTab(
                "mac.component.side-pane.no-cover",
                QueuePlaying(isPlaying: true, covered: false)
            ),
            // A track the library no longer holds: no cover, and no album for
            // Go to now playing to open.
            queueTab(
                "mac.component.side-pane.no-album",
                QueuePlaying(isPlaying: true, covered: false, goes: false)
            ),
            queueTab(
                "mac.component.side-pane.no-artist",
                QueuePlaying(isPlaying: true, covered: true, artist: nil)
            ),
            queueTab("mac.component.side-pane.empty", nil),
            sidePane(
                "mac.component.side-pane.playlists",
                tab: .playlists,
                lead: .list(canCreate: true) {}
            ) {
                let playlists = sidePanePlaylists
                PlaylistList(list: playlists, isEmpty: playlists.isEmpty)
                    .environment(
                        LibraryProjectionStore(
                            library: Library(),
                            bugReporter: BugReports(CoreBugReporter())
                        )
                    )
            },
            sidePane(
                "mac.component.side-pane.playlist-open",
                tab: .playlists,
                lead: .playlist {}
            ) {
                Color.clear
            },
            sidePane("mac.component.side-pane.history", tab: .history) {
                MacQueueSection(
                    title: String(localized: "Today"),
                    kind: .day(
                        menu: historyMenu(person: nil)
                            .inlineMenu(action: false) { _ in }
                    )
                )
                // The margin the plays' times hang into, which the preview
                // leaves 40pt wide.
                .padding(
                    .leading,
                    ThemeSpace.related + MacTrackRow.hang(leadWidth: 40)
                )
                .padding(.trailing, ThemeSpace.related)
            },
            sidePane(
                "mac.component.side-pane.history-empty",
                tab: .history
            ) {
                HistoryEmpty(menu: historyMenu(person: nil)) { _ in }
            },
            sidePane(
                "mac.component.side-pane.history-empty-for-a-person",
                tab: .history
            ) {
                HistoryEmpty(menu: historyMenu(person: benMemberId)) { _ in }
            },
        ]
    }

    /// One of Mara Quill's tracks in the queue, as the boards list it, with
    /// its album's cover unless `covered` is false.
    public static func queueEntry(
        _ title: String,
        album: String,
        duration: UInt64,
        covered: Bool = true,
        stars: BridgeStars? = nil
    ) -> BridgeQueueEntry {
        BridgeQueueEntry(
            entryId: "e-\(album)-\(title)",
            track: BridgeListedTrack(
                trackId: "t-\(album)-\(title)",
                display: BridgeTrackDisplay(
                    title: title,
                    artistLine: .named("Mara Quill"),
                    albumId: "a-\(album)",
                    releaseId: "r-\(album)",
                    albumTitle: album,
                    coverImage: covered ? cover(album) : nil
                ),
                durationClock: BridgeDurationClock.length(ms: duration),
                durationMs: duration,
                rating: .stars(mine: stars)
            )
        )
    }

    /// A queue with a track playing: the lanes it holds, whether the track
    /// plays and whether it has a cover.
    @MainActor
    private struct QueuePlaying {
        let upcoming: [BridgeQueueEntry]
        let manual: [BridgeQueueEntry]
        let isPlaying: Bool
        let covered: Bool
        /// Whether Go to now playing has an album to open.
        let goes: Bool
        /// The playing track's artist, when it has one.
        let artist: String?

        init(
            isPlaying: Bool,
            covered: Bool,
            goes: Bool = true,
            artist: String? = "Mara Quill"
        ) {
            self.artist = artist
            upcoming = [
                ShotScene.queueEntry(
                    "Tin Roof",
                    album: "Low Tide Hours",
                    duration: 341_000
                )
            ]
            manual = [
                ShotScene.queueEntry(
                    "Margins",
                    album: "Northbound",
                    duration: 295_000
                )
            ]
            self.isPlaying = isPlaying
            self.covered = covered
            self.goes = goes
        }
    }

    /// The side pane over what plays, or empty with `nil`.
    private static func queueTab(
        _ id: String,
        _ queue: QueuePlaying?
    ) -> ShotScene {
        let upcoming = queue?.upcoming ?? []
        let manual = queue?.manual ?? []
        let isPlaying = queue?.isPlaying ?? false
        let isActive = queue != nil
        return component(
            id,
            width: 420,
            height: 616,
            images: coverStore()
        ) {
            MacSidePane(
                tab: .queue,
                onSelectTab: { _ in },
                lead: { EmptyView() },
                onClose: {}
            ) {
                MacPlaybackQueue(
                    manual: manual,
                    upNextCount: UInt32(manual.count),
                    isEmpty: !isActive,
                    statusReadFailure: { nil },
                    context: isActive
                        ? QueuePlaybackContext(
                            bridge: BridgePlaybackContext(
                                kind: .release,
                                sourceTitle: "Low Tide Hours"
                            )
                        ) : nil,
                    shuffled: false,
                    upcoming: QueueUpcoming(
                        total: upcoming.count,
                        itemAt: {
                            upcoming.indices.contains($0) ? upcoming[$0] : nil
                        },
                        list: QueueLaneList(
                            epoch: nil,
                            holdRow: { _ in },
                            topRowMovedBy: { 0 },
                            play: { nil }
                        ),
                        failure: nil,
                        onRetry: {}
                    ),
                    nowPlaying: queue.map(queueNowPlaying),
                    onShowUpcoming: {},
                    isPlaying: isPlaying,
                    onGoToNowPlaying: queue?.goes == false ? nil : {},
                    onPlayPause: {},
                    onClearUpNext: {},
                    onClearPlayingFrom: {},
                    onSkipTo: { _ in },
                    onRemove: { _ in },
                    onReorder: { _, _ in },
                    onWriteFailed: { _ in },
                    onInsertTracks: { _, _ in },
                    onDropFailed: { _ in },
                    onSetShuffle: { _ in }
                )
            }
        }
    }

    /// The track `playing` names, as the side pane's top shows it.
    private static func queueNowPlaying(_ playing: QueuePlaying)
        -> QueueNowPlaying
    {
        QueueNowPlaying(
            title: "Low Tide Hours",
            artist: playing.artist,
            cover: playing.covered
                ? .libraryImage(cover("Low Tide Hours")) : nil,
            playbackStore: PreviewData.playbackStore(
                positionMs: 102_000,
                durationMs: 291_000
            )
        )
    }

    /// The playlists the side pane's preview lists: Ana's and one Ben shared.
    private static var sidePanePlaylists: [BridgePlaylistListRow] {
        let playlists = [
            boardPlaylistListing[0],
            BridgePlaylistSummary(
                card: BridgePlaylistCard(
                    id: "playlist-sunday-mornings",
                    name: "Sunday mornings",
                    sharing: .household,
                    trackCount: BridgeCountLabel(
                        key: "core.library.track_count",
                        count: 1
                    ),
                    cover: .single(cover: cover("Copper Sky"))
                ),
                owner: owner("Ben"),
                yours: false,
                headerSharing: nil,
                totalDuration: .minutesOnly(minutes: 4)
            ),
        ]
        return boardPlaylistList(playlists)
    }

    /// History's choice of whose plays, offering Ana and Ben, on the plays
    /// of the person with member id `person`, or everyone's for `nil`.
    static func historyMenu(person: String?) -> HistoryWords.Menu {
        HistoryWords.Menu(
            extra: boardHistoryMenu(
                [(anaMemberId, "Ana"), (benMemberId, "Ben")],
                person: person
            )
        )
    }

    /// The side pane on `tab`, starting its top with `lead`, holding `content`,
    /// in the preview's 600pt-tall frame.
    private static func sidePane<Content: View>(
        _ id: String,
        tab: SidePaneTab,
        lead: PlaylistsPaneLead.Shown? = nil,
        @ViewBuilder content: @escaping @MainActor () -> Content
    ) -> ShotScene {
        component(id, width: 420, height: 616, images: coverStore()) {
            // The tabs' content reads the library, the window's state and
            // the grid's order for what a click or a drop does.
            let uiStore = UiStore()
            let backing = boardLibraryBacking(uiStore: uiStore)
            MacSidePane(
                tab: tab,
                onSelectTab: { _ in },
                lead: {
                    if let lead { PlaylistsPaneLead(shown: lead) }
                },
                onClose: {},
                content: { content() }
            )
            .frame(height: 600)
            .libraryEnvironment(backing)
            .environment(uiStore)
        }
    }
}
