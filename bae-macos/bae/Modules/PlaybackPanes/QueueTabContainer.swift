import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI

/// Reads the stores for `QueueTabContent`: now-playing and the lanes come off
/// the `PlaybackStore`, and every command goes to `Queue` and `Playback`.
struct QueueTabContainer: View {
    @CountsBody(QueueTabContainer.self)
    private var countsBody

    @Environment(Playback.self)
    private var playback
    @Environment(PlaybackStore.self)
    private var playbackStore
    @Environment(Queue.self)
    private var queue
    @Environment(UiStore.self)
    private var uiStore
    @Environment(BugReports.self)
    private var bugReports

    @State
    private var rowHover: QueueRowHover
    let onInsertTracks: ([String], Int) -> Void

    init(
        initialHoveredEntry: String?,
        onInsertTracks: @escaping ([String], Int) -> Void
    ) {
        _rowHover = State(
            initialValue: QueueRowHover(entryId: initialHoveredEntry)
        )
        self.onInsertTracks = onInsertTracks
    }

    var body: some View {
        let navigation = NowPlayingNavigationAction(
            playbackStore: playbackStore,
            uiStore: uiStore,
            bugReporter: bugReports
        )
        let onGoToNowPlaying: (() -> Void)? =
            navigation.isEnabled ? { navigation.perform() } : nil
        let np = playbackStore.nowPlaying
        let library = np.display?.library
        let cover: ImageContent? =
            library?.coverImage
            .map {
                .libraryImage($0)
            }
        QueueTabContent(
            rowHover: rowHover,
            manual: playbackStore.manualQueue,
            upNextCount: playbackStore.upNextCount,
            isEmpty: playbackStore.queueIsEmpty,
            context: playbackStore.queueContext,
            shuffled: playbackStore.shuffled,
            upcoming: QueueUpcoming(store: playbackStore, queue: queue),
            nowPlaying: np.isActive
                ? QueueNowPlaying(
                    title: np.display?.title,
                    artist: library?.artistLine.text,
                    cover: cover,
                    playbackStore: playbackStore,
                    track: np.display?.listed
                ) : nil,
            onShowUpcoming: { await playbackStore.showUpcoming(queue: queue) },
            isPlaying: np.isPlaying,
            onGoToNowPlaying: onGoToNowPlaying,
            onPlayPause: {
                playback.playPause(for: playbackStore.nowPlaying)
            },
            onClearUpNext: {
                Task {
                    do { try await queue.clearUpNext() }
                    catch { uiStore.showError(error) }
                }
            },
            onClearPlayingFrom: {
                Task {
                    do { try await queue.clearPlayingFrom() }
                    catch { uiStore.showError(error) }
                }
            },
            onSkipTo: { entryId in
                Task {
                    do { try await queue.skipToEntry(entryId) }
                    catch { uiStore.showError(error) }
                }
            },
            onRemove: { entryId in
                Task {
                    do { try await queue.removeEntry(entryId) }
                    catch { uiStore.showError(error) }
                }
            },
            onReorder: { entryId, lane, position in
                try await queue.reorderEntry(entryId, lane, position)
            },
            onReorderFailed: { uiStore.showError($0) },
            onInsertTracks: onInsertTracks,
            onDropFailed: { uiStore.showError($0) },
            onSetShuffle: { queue.setShuffle($0) },
        )
        .clearsPicksWhenShown()
        .countsLayout(countsBody)
    }
}
