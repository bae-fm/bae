import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosLibrary
import IosServices
import SwiftUI

/// The full player over the open library, from the playback store: the
/// track playing, its position, the transport, the volume, and Play on…,
/// the queue and repeat, which open the Play on and queue sheets over it.
/// Swiping the card down closes it, and so does playback ending or a failed
/// read of what plays, which the mini player then says. More opens the track
/// menu of the track playing; a page it opens shows once the player closes.
public struct IosFullPlayerContainer: View {

    public init() {}
    @CountsBody(IosFullPlayerContainer.self)
    private var countsBody

    @Environment(PlaybackScreens.self)
    private var screens
    @Environment(\.openLibraryRoute)
    private var open

    public var body: some View {
        TrackMenuHost { opener in IosFullPlayerScreen(opener: opener) }
            .environment(
                \.openLibraryRoute,
                { route in
                    screens.closeFullPlayer()
                    open(route)
                }
            )
            .countsLayout(countsBody)
    }
}

/// The full player's card and the sheets it opens.
private struct IosFullPlayerScreen: View {
    @CountsBody(IosFullPlayerScreen.self)
    private var countsBody

    let opener: TrackMenuOpener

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
        let content = playerContent
        Group {
            if let content {
                IosPullToClose(close: { screens.closeFullPlayer() }) {
                    Group {
                        switch content {
                        case .waiting:
                            IosSpinner()
                                .frame(maxWidth: .infinity, maxHeight: .infinity)
                                .background(Theme.background)
                        case .ready(let track, let settings):
                            player(track, settings: settings)
                        }
                    }
                    .accessibilityAction(.escape) { screens.closeFullPlayer() }
                }
                // The card's background draws under the status bar and home indicator.
                .ignoresSafeArea()
            }
        }
        .onChange(of: content != nil, initial: true) { _, open in
            if !open { screens.closeFullPlayer() }
        }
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

    private enum Content {
        case waiting
        case ready(BridgeNowPlayingTrack, PlaybackSettings)
    }

    private var playerContent: Content? {
        guard playbackStore.valuesReadFailure == nil,
            playbackStore.queueStatusReadFailure == nil,
            let track = playbackStore.nowPlaying.nowPlayingTrack
        else { return nil }
        guard let settings = playbackStore.settings else { return .waiting }
        return .ready(track, settings)
    }

    private func player(
        _ track: BridgeNowPlayingTrack,
        settings: PlaybackSettings
    ) -> some View {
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
