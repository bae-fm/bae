import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacServices
import OSLog
import SwiftUI

private let logger = Logger.bae("MacNowPlayingBarContainer")

/// Reads the stores for `MacNowPlayingBar`, so the bar re-evaluates when what it
/// shows changes: a playback value (core sends one only when it changed), the
/// queue's shuffle, or the bar's settings. A new playback
/// line never re-evaluates it: it hands the bar the store, whose line only the
/// seek bar's view reads.
public struct MacNowPlayingBarContainer: View {
    @CountsBody(MacNowPlayingBarContainer.self)
    private var countsBody

    @Environment(Playback.self)
    var playback
    @Environment(Queue.self)
    var queue
    @Environment(PlaybackStore.self)
    var playbackStore
    @Environment(\.commandCount)
    private var commandCount
    @Environment(UiStore.self)
    var uiStore
    @Environment(ConfigStore.self)
    var configStore
    @Environment(CastStore.self)
    var castStore
    @Environment(BugReports.self)
    var bugReports
    let onDropToQueue: ([String]) -> Void

    public init(
        onDropToQueue: @escaping ([String]) -> Void
    ) {
        self.onDropToQueue = onDropToQueue
    }

    public var body: some View {
        let uiStore = uiStore
        let np = playbackStore.nowPlaying
        let library = np.display?.library
        let cover: ImageContent? =
            library?.coverImage
            .map {
                .libraryImage($0)
            }
        MacNowPlayingBar(
            trackTitle: np.display?.title,
            // The artist while the side-end card is open, which says the side
            // ended; after it closes, the line says why playback is paused.
            secondaryLine: playbackStore.presentedSidePausePrompt == nil
                ? np.secondaryLine : library?.artistLine?.text,
            cover: cover,
            isPlaying: np.isPlaying,
            playbackStore: playbackStore,
            buffered: playbackStore.trackBuffered(forTrack: np.trackId),
            waitsOnStorage: np.waitsOnStorage,
            showRemainingTime: configStore.config.showRemainingTime,
            settings: playbackStore.settings,
            receiverWithoutVolume: castStore.receiverWithoutVolume,
            shuffled: playbackStore.shuffled,
            isQueuePresented: { uiStore.showSidePane },
            onPlayPause: { playback.playPause(for: playbackStore.nowPlaying) },
            onNext: { playback.nextTrack() },
            onPrevious: { playback.previousTrack() },
            onSeek: { ratio in playback.seekByRatio(ratio) },
            onToggleRemainingTime: {
                // Write-through: the config subscription re-renders the
                // bar, so there is nothing to flip locally.
                let showRemaining = !configStore.config.showRemainingTime
                UnansweredCommand.task(counting: commandCount) {
                    do {
                        try await playback.setShowRemainingTime(showRemaining)
                    }
                    catch {
                        uiStore.showError(error)
                    }
                }
            },
            onVolumeDrag: { playback.setVolumeLive($0) },
            onVolumeChange: { level in
                do {
                    try await playback.setVolume(level)
                }
                catch {
                    // Every way playback can fail to store a volume is a bug. A
                    // call with nothing to show, as one that the library's close
                    // ended, is no failure.
                    guard let shown = DisplayError(error) else {
                        logger.debug(
                            "Setting the volume ended with nothing to show: \(String(reflecting: error))"
                        )
                        return
                    }
                    logger.reportBug(
                        operation: "set the volume",
                        detail: AppBug(
                            "playback did not store the volume",
                            error: error
                        ),
                        to: bugReports
                    )
                    uiStore.showError(shown)
                }
            },
            onSetMuted: { playback.setMuted($0) },
            onSetShuffle: { queue.setShuffle($0) },
            onSetQueuePresented: { uiStore.setSidePanePresented($0) },
            onSetRepeatMode: { playback.setRepeatMode($0) },
            onDropToQueue: onDropToQueue,
            onNavigateToAlbum: {
                let action = NowPlayingNavigationAction(
                    playbackStore: playbackStore,
                    uiStore: uiStore,
                    bugReporter: bugReports
                )
                if action.isEnabled {
                    action.perform()
                }
            },
            queueAddPublisher: playbackStore.queueItemsAddedPublisher,
            // Casting is opt-in, and while it is off core browses nothing and
            // refuses every session — so the bar simply has no Cast control.
            castControl: configStore.config.castEnabled
                ? AnyView(CastButton()) : AnyView(EmptyView()),
            playingTrack: np.display?.listed
        )
        .countsLayout(countsBody)
    }
}
