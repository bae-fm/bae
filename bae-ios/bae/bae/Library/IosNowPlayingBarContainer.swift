import BaeKit
import SwiftUI

/// The mini player over the library screen and its pages: what plays, with
/// play or pause and next, and the line of how far it has played, which
/// follows the track's position each display frame; or why bae couldn't read
/// what plays. Nothing before anything has played. Once the person closes
/// the side pause, the artist's line says the side ended. A tap on the track
/// opens the full player.
struct IosNowPlayingBarContainer: View {
    @Environment(PlaybackStore.self)
    private var playbackStore
    @Environment(Playback.self)
    private var playback
    @Environment(CastStore.self)
    private var castStore
    @Environment(PlaybackScreens.self)
    private var screens

    var body: some View {
        if playbackStore.valuesReadFailure != nil {
            bar(.failed(String(localized: "Could not read what is playing.")))
        }
        else if let playing = playbackStore.nowPlaying.nowPlayingTrack {
            bar(
                .track(
                    title: playing.display.title,
                    artist: playbackStore.presentedSidePausePrompt == nil
                        ? playbackStore.nowPlaying.secondaryLine
                        : playing.display.library?.artistLine.text,
                    cover: playing.display.library?.coverImage.map(ImageContent.libraryImage),
                    casting: castStore.castingDeviceName
                )
            )
        }
    }

    private func bar(_ track: IosNowPlayingBarTrack) -> some View {
        let nowPlaying = playbackStore.nowPlaying
        return IosNowPlayingBar(
            track: track,
            playing: nowPlaying.isPlaying,
            waiting: nowPlaying.waitsOnStorage,
            position: playbackStore.trackPosition(forTrack: nowPlaying.trackId),
            onPlayPause: { playback.playPause(for: playbackStore.nowPlaying) },
            onNext: { playback.nextTrack() },
            onOpen: { screens.openFullPlayer() }
        )
    }
}
