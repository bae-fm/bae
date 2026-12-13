import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosLibrary
import IosServices
import SwiftUI

/// Presents the full player over the library once its reads can draw the
/// complete card. The library stays available while the first settings read
/// is pending. A failed read or the end of playback closes the player.
public struct IosFullPlayerContainer: ViewModifier {
    private let animates: Bool

    @Environment(PlaybackScreens.self)
    private var screens
    @Environment(PlaybackStore.self)
    private var playbackStore
    @Environment(\.openLibraryRoute)
    private var open

    public init(animates: Bool) {
        self.animates = animates
    }

    public func body(content: Content) -> some View {
        let requested = screens.isFullPlayerOpen
        let track = requested ? playbackStore.nowPlaying.nowPlayingTrack : nil
        let unavailable =
            requested
            && (track == nil || playbackStore.valuesReadFailure != nil
                || playbackStore.queueStatusReadFailure != nil)
        let shown: (track: BridgeNowPlayingTrack, settings: PlaybackSettings)? =
            track.flatMap { track in
                guard !unavailable, let settings = playbackStore.settings else { return nil }
                return (track, settings)
            }
        return
            content
            .castCodeSheet(shown: shown == nil)
            .accessibilityHidden(shown != nil)
            .overlay {
                if let shown {
                    TrackMenuHost { opener in
                        IosFullPlayerScreen(
                            opener: opener,
                            track: shown.track,
                            settings: shown.settings
                        )
                    }
                    .environment(
                        \.openLibraryRoute,
                        { route in
                            screens.closeFullPlayer()
                            open(route)
                        }
                    )
                    .transition(.move(edge: .bottom))
                }
            }
            .countedAnimation(animates ? .snappy : nil, value: shown != nil)
            .onChange(of: unavailable, initial: true) { _, unavailable in
                if unavailable { screens.closeFullPlayer() }
            }
    }
}

/// The full player's card and the sheets it opens.
private struct IosFullPlayerScreen: View {
    @CountsBody(IosFullPlayerScreen.self)
    private var countsBody

    let opener: TrackMenuOpener
    let track: BridgeNowPlayingTrack
    let settings: PlaybackSettings

    @Environment(PlaybackStore.self)
    private var playbackStore
    @Environment(Playback.self)
    private var playback
    @Environment(CastStore.self)
    private var castStore
    @Environment(ConfigStore.self)
    private var configStore
    @Environment(PlaybackScreens.self)
    private var screens
    @Environment(SessionMessages.self)
    private var messages
    @Environment(BugReports.self)
    private var bugReports
    @Environment(Queue.self)
    private var queue
    @Environment(\.openLibraryRoute)
    private var open

    @State
    private var isQueueOpen = false

    var body: some View {
        IosPullToClose(close: { screens.closeFullPlayer() }) {
            player
                .accessibilityAction(.escape) { screens.closeFullPlayer() }
        }
        // The card's background draws under the status bar and home indicator.
        .ignoresSafeArea()
        .environmentSheet(isPresented: $isQueueOpen) {
            IosPlaybackQueue()
        }
        .environmentSheet(
            isPresented: Binding(
                get: { screens.isCastPickerOpen },
                set: { screens.setCastPickerOpen($0) }
            )
        ) {
            IosPlaybackCastPicker()
        }
        .castCodeSheet(shown: !isQueueOpen && !screens.isCastPickerOpen)
        .countsLayout(countsBody)
    }

    private var player: some View {
        let nowPlaying = playbackStore.nowPlaying
        let library = track.display.library
        return IosFullPlayer(
            title: track.display.title,
            library: library.map { display in
                IosFullPlayerLibraryTrack(
                    artist: display.artistLine.text,
                    cover: display.coverImage.map(ImageContent.libraryImage),
                    menu: IosTrackMenuActions(
                        TrackMenuTrack(
                            trackId: track.track.trackId,
                            releaseId: display.releaseId,
                            albumId: display.albumId
                        ),
                        playsRelease: false,
                        playback: playback,
                        queue: queue,
                        opener: opener,
                        open: open
                    )
                )
            },
            playing: nowPlaying.isPlaying,
            waiting: nowPlaying.waitsOnStorage,
            casting: castStore.castingDeviceName != nil,
            playbackStore: playbackStore,
            volume: castStore.receiverWithoutVolume.map {
                IosFullPlayerVolume.setOn(receiver: $0)
            }
                ?? .level(settings.volume),
            repeatMode: settings.repeatMode,
            actions: IosFullPlayerActions(
                seek: { playback.seekByRatio($0) },
                previous: { playback.previousTrack() },
                playPause: { playback.playPause(for: playbackStore.nowPlaying) },
                next: { playback.nextTrack() },
                dragVolume: { playback.setVolumeLive($0) },
                setVolume: setVolume,
                playOn: configStore.config.castEnabled
                    ? { screens.setCastPickerOpen(true) } : nil,
                queue: { isQueueOpen = true },
                setRepeat: { playback.setRepeatMode($0) }
            )
        )
    }

    private func setVolume(_ level: Float) -> AsyncStream<Never> {
        let (answer, completion) = AsyncStream.makeStream(of: Never.self)
        messages.perform(
            "set the volume",
            receive: { result in
                completion.finish()
                if case .failure(let error) = result {
                    // A refused write here is a bug because the player offers
                    // volume only for an output that accepts it.
                    bugReports.report(
                        operation: "set the volume",
                        detail: String(reflecting: error)
                    )
                }
                return false
            }
        ) {
            try await playback.setVolume(level)
        }
        return answer
    }
}
