import SwiftUI

@testable import BaeKit
@testable import baeViews

extension ShotScene {
    /// Playlists and a playlist's page (`ios.playlists.`), as the boards
    /// draw them, with the boards' track in the bar, and the menus, sheets
    /// and dialog their taps open; and the album page's Add to playlist
    /// sheet.
    static let playlistsScenes: [ShotScene] = [
        ShotScene(id: "ios.playlists.list") {
            playlistsScreen()
        },
        ShotScene(id: "ios.playlists.new-playlist", taps: "New playlist") {
            playlistsScreen()
        },
        ShotScene(id: "ios.playlists.playlist") {
            lateNight()
        },
        ShotScene(id: "ios.playlists.menu", taps: "Playlist options") {
            lateNight()
        },
        ShotScene(id: "ios.playlists.edit", taps: ["Playlist options", "Edit playlist…"]) {
            lateNight()
        },
        ShotScene(id: "ios.playlists.delete", taps: ["Playlist options", "Delete playlist…"]) {
            lateNight()
        },
        ShotScene(id: "ios.playlists.track-menu", taps: "Options for Harbor Lights") {
            lateNight()
        },
        ShotScene(
            id: "ios.playlists.add-to-playlist",
            taps: ["Options for Harbor Lights", "Add to playlist…"]
        ) {
            albumPage(BoardAlbum.lowTideHours)
        },
    ]

    /// Playlists, opened from Albums, listing the boards' playlists.
    private static func playlistsScreen() -> ShotStage {
        let shot = ShotLibrary()
        let playlists = shot.awaited(PulledValues.fixed(BoardPlaylists.listing))
        shot.library = Library(playlists: { playlists })
        shot.playing()
        return shot.stage(PlaylistsScreenContainer(back: Text("Albums")))
    }

    /// Late night's page, opened from Playlists.
    private static func lateNight() -> ShotStage {
        let shot = ShotLibrary()
        let detail = BoardPlaylists.lateNightDetail
        let playlist = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in id == detail.summary.id ? detail : nil
            }
        )
        let playlists = shot.awaited(PulledValues.fixed(BoardPlaylists.listing))
        shot.library = Library(playlists: { playlists }, playlistDetail: { playlist })
        shot.playing()
        return shot.stage(
            PlaylistPageContainer(playlistId: detail.summary.id, back: Text("Playlists"))
        )
    }
}
