@testable import BaeKitServices
@testable import BaeKitStore
import SwiftUI

@testable import BaeKit
@testable import IosLibrary
@testable import ShotsHarness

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
                    IosPlaylistsNewPlaylist(title: Text("New playlist"), name: "Late night") {
                        _,
                        _ in
                    }
                )
            )
        },
        ShotScene(id: "ios.playlists.playlist") {
            lateNight()
        },
        ShotScene(
            id: "ios.playlists.track-menu",
            touches: [.hold("Harbor Lights, Mara Quill, Low Tide Hours, 4:32")]
        ) {
            lateNight()
        },
        // The head half gone, wholly gone, wholly gone under a name too long
        // for the bar, and wholly gone on a playlist with no picture, whose
        // bar shows its name alone.
        ShotScene(id: "ios.playlists.playlist.scrolled-half") {
            lateNight(scrolled: 220)
        },
        ShotScene(id: "ios.playlists.playlist.scrolled") {
            lateNight(scrolled: 440)
        },
        ShotScene(id: "ios.playlists.playlist.scrolled-long-name") {
            lateNight(head: BoardPlaylists.longNameHead, scrolled: 440)
        },
        ShotScene(id: "ios.playlists.playlist.scrolled-no-picture") {
            lateNight(
                head: BoardPlaylists.rainySundayHead,
                entries: BoardPlaylists.rainySundayEntries,
                playing: .windowSeat,
                scrolled: 440
            )
        },
        ShotScene(id: "ios.playlists.menu", touches: "Playlist options") {
            lateNight()
        },
        ShotScene(id: "ios.playlists.edit", touches: ["Playlist options", "Edit playlist…"]) {
            lateNight()
        },
        ShotScene(id: "ios.playlists.delete", touches: ["Playlist options", "Delete playlist…"]) {
            lateNight()
        },
        // Add to playlist… opens from a track's long-press menu, which a shot
        // cannot open, so the scene shows the sheet as that menu's item opens it.
        ShotScene(id: "ios.playlists.add-to-playlist") {
            albumPage(
                BoardAlbum.lowTideHours,
                sheet: AnyView(
                    IosPlaylistsAddToPlaylist(trackId: BoardAlbum.playingTrackId)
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
        let count = shot.awaited(PulledValues.fixed(UInt64(BoardPlaylists.playlists.count)))
        let canCreate = shot.awaited(PulledValues.fixed(true))
        shot.library = Library(
            playlistReads: PlaylistReads(
                playlists: { playlists },
                playlistCount: { _ in count },
                canCreatePlaylist: { canCreate }
            )
        )
        shot.playing()
        let screen = IosPlaylistsList(back: Text("Albums"))
        guard let sheet else { return shot.stage(screen) }
        return shot.stage(
            screen.sheet(isPresented: .constant(true)) { sheet },
            isDrawn: { $0.windowPresentsSheets(1) }
        )
    }

    /// Late night's page, or that of the playlist `head` and `entries` give,
    /// opened from Playlists, its first `scrolled` points gone, with `playing`
    /// in the bar.
    private static func lateNight(
        head: BridgePlaylistHead = BoardPlaylists.lateNightHead,
        entries: [BridgePlaylistEntryRow] = BoardPlaylists.lateNightEntries,
        playing: BoardAlbum.Playing = .lowTideHours,
        scrolled: CGFloat = 0
    ) -> ShotStage {
        let shot = ShotLibrary(track: playing)
        let playlistHead = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in id == head.summary.card.id ? head : nil
            }
        )
        let playlistEntries = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in id == head.summary.card.id ? entries : nil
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
        shot.playing(cover: playing.trackId == BoardAlbum.Playing.lowTideHours.trackId)
        return shot.stage(
            IosPlaylistsPlaylist(playlistId: head.summary.card.id, back: Text("Playlists")),
            isDrawn: { scrolled == 0 || $0.hasScrolled(to: scrolled) }
        )
    }
}
