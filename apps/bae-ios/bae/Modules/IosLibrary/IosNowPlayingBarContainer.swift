import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The mini player over the library screen and its pages: what plays, with
/// play or pause and next, and the line of how far it has played, which
/// moves along the track's playback line; or why bae couldn't read
/// what plays. Nothing before anything has played. Once the person closes
/// the side pause, the artist's line says the side ended. A tap on the track
/// opens the full player.
struct IosNowPlayingBarContainer: View {
    @CountsBody(IosNowPlayingBarContainer.self)
    private var countsBody

    @Environment(PlaybackStore.self)
    private var playbackStore
    @Environment(Playback.self)
    private var playback
    @Environment(CastStore.self)
    private var castStore
    @Environment(PlaybackScreens.self)
    private var screens

    var body: some View {
        Group {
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
        .countsLayout(countsBody)
    }

    private func bar(_ track: IosNowPlayingBarTrack) -> some View {
        let nowPlaying = playbackStore.nowPlaying
        return IosNowPlayingBar(
            track: track,
            playing: nowPlaying.isPlaying,
            waiting: nowPlaying.waitsOnStorage,
            playbackStore: playbackStore,
            onPlayPause: { playback.playPause(for: playbackStore.nowPlaying) },
            onNext: { playback.nextTrack() },
            onOpen: { screens.openFullPlayer() }
        )
        // The bar's margins are here, so a screen with nothing playing
        // gives its foot none.
        .padding(.horizontal, ThemeSpace.related)
        .padding(.bottom, ThemeSpace.related)
    }
}
