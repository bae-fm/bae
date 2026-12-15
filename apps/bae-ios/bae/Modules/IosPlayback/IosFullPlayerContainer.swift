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
    @Environment(\.openLibraryRoute)
    private var open

    public init(animates: Bool) {
        self.animates = animates
    }

    public func body(content: Content) -> some View {
        content
            .castCodeSheet(shown: !screens.isFullPlayerPresented)
            .accessibilityHidden(screens.isFullPlayerPresented)
            .overlay {
                if screens.isFullPlayerOpen {
                    TrackMenuHost { opener in
                        IosFullPlayerScreen(opener: opener, animates: animates)
                    }
                    .environment(
                        \.openLibraryRoute,
                        OpenLibraryRoute { route in
                            screens.closeFullPlayer()
                            open(route)
                        }
                    )
                    .transition(.move(edge: .bottom))
                }
            }
            .countedAnimation(animates ? .snappy : nil, value: screens.isFullPlayerOpen)
    }
}

/// The full player's card and the sheets it opens.
private struct IosFullPlayerScreen: View {
    @CountsBody(IosFullPlayerScreen.self)
    private var countsBody

    let opener: TrackMenuOpener
    let animates: Bool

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
        let read = playerRead
        Group {
            if case .ready(let track, let settings) = read {
                IosPullToClose(close: { screens.closeFullPlayer() }) {
                    player(track, settings: settings)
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
                .onAppear { screens.fullPlayerDidAppear() }
                .transition(.move(edge: .bottom))
            }
        }
        .countedAnimation(animates ? .snappy : nil, value: read.isReady)
        .onChange(of: read.isUnavailable, initial: true) { _, unavailable in
            if unavailable { screens.closeFullPlayer() }
        }
        .countsLayout(countsBody)
    }

    private enum Read {
        case unavailable
        case waiting
        case ready(BridgeNowPlayingTrack, PlaybackSettings)

        var isReady: Bool {
            if case .ready = self { return true }
            return false
        }

        var isUnavailable: Bool {
            if case .unavailable = self { return true }
            return false
        }
    }

    private var playerRead: Read {
        guard playbackStore.valuesReadFailure == nil,
            playbackStore.queueStatusReadFailure == nil,
            let track = playbackStore.nowPlaying.nowPlayingTrack
        else { return .unavailable }
        guard let settings = playbackStore.settings else { return .waiting }
        return .ready(track, settings)
    }

    private func player(_ track: BridgeNowPlayingTrack, settings: PlaybackSettings) -> some View {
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
                        open: { open($0) }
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
