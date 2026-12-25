import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacServices
import SwiftUI

/// Reads the stores for `MacPlaybackQueue`: now-playing and the lanes come off
/// the `PlaybackStore`, and every command goes to `Queue` and `Playback`.
struct MacPlaybackQueueContainer: View {
    @CountsBody(MacPlaybackQueueContainer.self)
    private var countsBody

    @Environment(Playback.self)
    private var playback
    @Environment(PlaybackStore.self)
    private var playbackStore
    @Environment(Queue.self)
    private var queue
    @Environment(\.commandCount)
    private var commandCount
    @Environment(UiStore.self)
    private var uiStore
    @Environment(BugReports.self)
    private var bugReports

    let onInsertTracks: ([String], Int) -> Void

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
        MacPlaybackQueue(
            manual: playbackStore.manualQueue,
            upNextCount: playbackStore.upNextCount,
            isEmpty: playbackStore.queueIsEmpty,
            statusReadFailure: { playbackStore.queueStatusReadFailure },
            context: playbackStore.queueContext,
            shuffled: playbackStore.shuffled,
            upcoming: QueueUpcoming(
                store: playbackStore,
                queue: queue,
                counting: commandCount
            ),
            nowPlaying: np.isActive
                ? QueueNowPlaying(
                    title: np.display?.title,
                    // A track with no credited artist has no artist line.
                    artist: library.flatMap {
                        $0.artistLine.names.isEmpty ? nil : $0.artistLine.text
                    },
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
                UnansweredCommand.task(counting: commandCount) {
                    do { try await queue.clearUpNext() }
                    catch { uiStore.showError(error) }
                }
            },
            onClearPlayingFrom: {
                UnansweredCommand.task(counting: commandCount) {
                    do { try await queue.clearPlayingFrom() }
                    catch { uiStore.showError(error) }
                }
            },
            onSkipTo: { entryId in
                UnansweredCommand.task(counting: commandCount) {
                    do { try await queue.skipToEntry(entryId) }
                    catch { uiStore.showError(error) }
                }
            },
            onRemove: { entryId in
                try await queue.removeEntry(entryId)
            },
            onReorder: { entryId, gap in
                _ = try await queue.reorderEntry(entryId, gap)
            },
            onWriteFailed: { uiStore.showError($0) },
            onInsertTracks: onInsertTracks,
            onDropFailed: { uiStore.showError($0) },
            onSetShuffle: { queue.setShuffle($0) },
        )
        .clearsPicksWhenShown()
        .countsLayout(countsBody)
    }
}
