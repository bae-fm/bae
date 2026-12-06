import BaeKit
import SwiftUI
import os.log

private let logger = Logger.bae("IosFullPlayerContainer")

/// The full player over the open library, from the playback store: the
/// track playing, its position, the transport, the volume, and Play on…,
/// the queue and repeat, which open the Play on and queue sheets over it.
/// Swiping the card down closes it, and so does playback ending or a failed
/// read of what plays, which the mini player then says. More opens the track
/// menu of the track playing; a page it opens shows once the player closes.
struct IosFullPlayerContainer: View {
    @Environment(PlaybackScreens.self)
    private var screens
    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        TrackMenuHost { opener in IosFullPlayerScreen(opener: opener) }
            .environment(
                \.openLibraryRoute,
                { route in
                    screens.closeFullPlayer()
                    open(route)
                }
            )
    }
}

/// The full player's card and the sheets it opens.
private struct IosFullPlayerScreen: View {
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
    /// How far the person has pulled the card down.
    @State
    private var pull: CGFloat = 0

    /// How far a pull must go, or how fast, to close the card.
    private static var closingPull: CGFloat { 120 }

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = SwiftUIWork.did(.fullPlayer)
        Group {
            // Core sends the settings in every playback value, so a track
            // that plays comes with them.
            if playbackStore.valuesReadFailure == nil,
                let track = playbackStore.nowPlaying.nowPlayingTrack,
                let settings = playbackStore.settings
            {
                player(track, settings: settings)
            }
        }
        .onChange(of: isShown, initial: true) { _, shown in
            if !shown { screens.closeFullPlayer() }
        }
        .sheet(isPresented: $isQueueOpen) {
            IosPlaybackQueue()
        }
        .sheet(
            isPresented: Binding(
                get: { screens.isCastPickerOpen },
                set: { screens.setCastPickerOpen($0) }
            )
        ) {
            IosPlaybackCastPicker()
        }
        .castCodeSheet(shown: !isQueueOpen && !screens.isCastPickerOpen)
    }

    /// Whether the player has a track to show.
    private var isShown: Bool {
        playbackStore.valuesReadFailure == nil && playbackStore.nowPlaying.isActive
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
            position: playbackStore.trackPosition(forTrack: nowPlaying.trackId),
            volume: castStore.receiverWithoutVolume.map { IosFullPlayerVolume.setOn(receiver: $0) }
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
        .offset(y: pull)
        .gesture(
            DragGesture()
                .onChanged { drag in pull = max(0, drag.translation.height) }
                .onEnded { drag in
                    if drag.predictedEndTranslation.height > Self.closingPull {
                        screens.closeFullPlayer()
                    }
                    else {
                        withAnimation(.snappy) { pull = 0 }
                    }
                }
        )
        .accessibilityAction(.escape) { screens.closeFullPlayer() }
    }

    private func setVolume(_ level: Float) async {
        do {
            try await playback.setVolume(level)
        }
        catch {
            // Every way playback can fail to store a volume is a bug.
            let detail = String(reflecting: error)
            logger.error("Failed to set the volume: \(detail)")
            bugReports.report(operation: "set the volume", detail: detail)
            messages.show(error)
        }
    }
}
