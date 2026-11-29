import SwiftUI

@testable import BaeKit
@testable import baeViews

extension ShotScene {
    /// Playlists and a playlist's page (`ios.playlists.`), as the boards
    /// draw them, with the boards' track in the bar.
    static let playlistsScenes: [ShotScene] = [
        ShotScene(id: "ios.playlists.list") {
            let shot = ShotLibrary()
            let playlists = shot.awaited(PulledValues.fixed(BoardPlaylists.listing))
            shot.library = Library(playlists: { playlists })
            shot.playing()
            return shot.stage(PlaylistsScreenContainer(back: Text("Albums")))
        },
        ShotScene(id: "ios.playlists.playlist") {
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
        },
    ]
}
