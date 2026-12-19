import SwiftUI

@testable import BaeKit
@testable import BaeKitServices
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosFullPlayer`, as the full player opens over the library with the
    /// boards' track: playing, paused, waiting on storage, with no cover,
    /// playing on a receiver, on one with no volume, for a track the library
    /// no longer holds, and with its More menu open.
    static let iosFullPlayerScenes: [ShotScene] = [
        ShotScene(id: "ios.component.full-player.playing") {
            fullPlayer(albumsLibrary(BoardLibrary.albums, readsPlaylists: true))
        },
        ShotScene(id: "ios.component.full-player.paused") {
            let shot = albumsLibrary(BoardLibrary.albums, playing: false, readsPlaylists: true)
            shot.playbackStore.apply(
                .paused(track: BoardAlbum.playingTrack(), reason: .manual)
            )
            return fullPlayer(shot)
        },
        ShotScene(id: "ios.component.full-player.waiting") {
            let shot = albumsLibrary(BoardLibrary.albums, playing: false, readsPlaylists: true)
            shot.playbackStore.apply(
                .loading(
                    track: .prepared(track: BoardAlbum.playingTrack()),
                    waitsOnStorage: true
                )
            )
            return fullPlayer(shot)
        },
        ShotScene(id: "ios.component.full-player.no-cover") {
            let shot = albumsLibrary(BoardLibrary.albums, playing: false, readsPlaylists: true)
            shot.playing(cover: false)
            return fullPlayer(shot)
        },
        ShotScene(id: "ios.component.full-player.casting") {
            let shot = albumsLibrary(BoardLibrary.albums, readsPlaylists: true)
            shot.castStore.applyStatus(.on(device: BoardSettings.livingRoom))
            return fullPlayer(shot)
        },
        ShotScene(id: "ios.component.full-player.no-volume") {
            let shot = albumsLibrary(BoardLibrary.albums, readsPlaylists: true)
            shot.castStore.applyStatus(.on(device: BoardPlayback.livingRoomWithoutVolume))
            return fullPlayer(shot)
        },
        ShotScene(id: "ios.component.full-player.removed-from-library") {
            let shot = albumsLibrary(BoardLibrary.albums, playing: false, readsPlaylists: true)
            shot.playbackStore.apply(
                .playing(
                    track: BridgeNowPlayingTrack(
                        track: BoardAlbum.playingTrack().track,
                        display: .removed
                    )
                )
            )
            return fullPlayer(shot)
        },
        ShotScene(id: "ios.component.full-player.menu", touches: "More") {
            fullPlayer(albumsLibrary(BoardLibrary.albums, readsPlaylists: true))
        },
    ]
}
