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
        // The board shows the name Late night typed, so the scene shows the
        // sheet New playlist opens with that name in its field.
        ShotScene(id: "ios.playlists.new-playlist") {
            playlistsScreen(
                sheet: AnyView(
                    PlaylistSheet(title: Text("New playlist"), name: "Late night") { _, _ in }
                )
            )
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
        // Add to playlist… opens from a track's long-press menu, which a shot
        // cannot open, so the scene shows the sheet as that menu's item opens it.
        ShotScene(id: "ios.playlists.add-to-playlist") {
            albumPage(
                BoardAlbum.lowTideHours,
                sheet: AnyView(
                    AddToPlaylistSheet(trackId: BoardAlbum.playingTrackId)
                ),
                readsAddTargets: true
            )
        },
    ]

    /// Playlists, opened from Albums, listing the boards' playlists.
    /// With `sheet` over it, when the scene shows one.
    private static func playlistsScreen(sheet: AnyView? = nil) -> ShotStage {
        let shot = ShotLibrary()
        let playlists = shot.awaited(PulledValues.fixed(BoardPlaylists.playlists))
        let canCreate = shot.awaited(PulledValues.fixed(true))
        shot.library = Library(
            playlistReads: PlaylistReads(
                playlists: { playlists },
                canCreatePlaylist: { canCreate }
            )
        )
        shot.playing()
        let screen = PlaylistsScreenContainer(back: Text("Albums"))
        guard let sheet else { return shot.stage(screen) }
        return shot.stage(
            screen.sheet(isPresented: .constant(true)) { sheet },
            isDrawn: { $0.windowPresentsSheets(1) }
        )
    }

    /// Late night's page, opened from Playlists.
    private static func lateNight() -> ShotStage {
        let shot = ShotLibrary()
        let head = BoardPlaylists.lateNightHead
        let entries = BoardPlaylists.lateNightEntries
        let playlistHead = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in id == head.summary.id ? head : nil
            }
        )
        let playlistEntries = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in id == head.summary.id ? entries : nil
            }
        )
        let canCreate = shot.awaited(PulledValues.fixed(true))
        shot.library = Library(
            playlistReads: PlaylistReads(
                canCreatePlaylist: { canCreate },
                playlistHead: { playlistHead },
                playlistEntries: { playlistEntries }
            )
        )
        shot.playing()
        return shot.stage(
            PlaylistPageContainer(playlistId: head.summary.id, back: Text("Playlists"))
        )
    }
}
