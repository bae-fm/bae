import AppKit
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person changes what the library holds from an open album's page, in a
/// window of the running app: adds tracks to a playlist, changes the primary
/// release, and deletes a release or the album. Each test checks what the app
/// then shows, and each view's work against its budget.
///
/// Spec, §2.1: Set as primary release moves a release before the album's
/// others, both deletes ask first, and a delete that succeeds closes the
/// page; §5.3, a track menu's Add to playlist.
@MainActor
@Suite("Changing the library from an album's page", .serialized)
struct AlbumPageChangeTests {
    @Test("A playlist in a track menu's Add to playlist gets the track")
    func addingATrackToAPlaylist() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.played)
            let track = run.tracks(of: PageAlbum.played)[1]
            let row = try await run.pageText(track)
            try await run.withKeyFocus {
                let over = try await run.overBudget(.addTrackToPlaylist) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Add to playlist")
                    try await run.chooseInMenu("Row Playlist")
                }
                try await run.openPlaylistPage("Row Playlist")
                #expect(try run.sidePaneLists(track))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A playlist in the picked tracks' Add to playlist gets them")
    func addingPickedTracksToAPlaylist() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.played)
            let tracks = run.tracks(of: PageAlbum.played)
            try await run.pick([tracks[2], tracks[1]])
            let row = try await run.pageText(tracks[2])
            try await run.withKeyFocus {
                let over = try await run.overBudget(.addPickedToPlaylist) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Add to playlist")
                    try await run.chooseInMenu("Picked Playlist")
                }
                try await run.openPlaylistPage("Picked Playlist")
                #expect(try run.sidePaneLists(tracks[1]))
                #expect(try run.sidePaneLists(tracks[2]))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Set as primary release makes the shown release the primary one")
    func settingThePrimaryRelease() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.primaryChanged)
            try await run.showSecondRelease(of: PageAlbum.primaryChanged)
            let options = try run.pageControl("Album options")
            try await run.withKeyFocus {
                let over = try await run.overBudget(.setPrimaryRelease) {
                    try run.click(centerOf: options)
                    try await run.chooseInMenu("Set as primary release")
                }
                #expect(try run.releaseSegments().first?.selected == true)
                try run.click(centerOf: try run.pageControl("Album options"))
                try await run.settled("the album menu to open") {
                    OpenMenu.line("Delete release") != nil
                }
                #expect(OpenMenu.line("Set as primary release") == nil)
                try run.key(.escape)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Delete release, then Delete, takes the release off the album")
    func deletingARelease() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.releaseDeleted)
            let options = try run.pageControl("Album options")
            try await run.withKeyFocus {
                let over = try await run.overBudget(.deleteRelease) {
                    try run.click(centerOf: options)
                    try await run.chooseInMenu("Delete release")
                    try await run.pressInQuestion("Delete")
                }
                #expect(run.showsDetail(of: nil), "\(run.detailState())")
                try await run.openPage(of: PageAlbum.releaseDeleted)
                #expect(
                    try run.pageWords()
                        .contains("\(PageAlbum.releaseDeleted) Other 1")
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Delete album…, then Delete, takes the album off the grid")
    func deletingTheAlbum() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.deleted)
            let options = try run.pageControl("Album options")
            try await run.withKeyFocus {
                let over = try await run.overBudget(.deleteAlbumFromPage) {
                    try run.click(centerOf: options)
                    try await run.chooseInMenu("Delete album…")
                    try await run.pressInQuestion("Delete")
                }
                #expect(run.showsDetail(of: nil), "\(run.detailState())")
                #expect(run.recording.card(PageAlbum.deleted) == nil)
                #expect(try !run.lists(PageAlbum.deleted))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}

extension GridWindow {
    /// Presses the button titled `title` of the question bae asks over the
    /// window, once it shows.
    fileprivate func pressInQuestion(_ title: String) async throws {
        try await settled("the question to show") { questionPanel != nil }
        let panel = try #require(questionPanel)
        HostedInput.press(try button(title, of: panel))
    }

    /// Opens the side pane on the playlist `name`'s page.
    fileprivate func openPlaylistPage(_ name: String) async throws {
        target.uiStore.openSidePane(.playlists)
        try await settled(
            "the playlists to list \(name): \(buttonNames())"
        ) {
            try element(startingWith: "\(name),", as: .button) != nil
        }
        let row = try element(startingWith: "\(name),", as: .button)
        try click(centerOf: try #require(row))
        try await settled("the page of \(name) to show")
        afterwards { [uiStore = target.uiStore] in uiStore.closePlaylist() }
    }

    /// Whether the side pane, at the window's right, lists `words`.
    fileprivate func sidePaneLists(_ words: String) throws -> Bool {
        let page = try #require(recording.passes().last).visible.maxX
        return try texts()
            .contains { $0.text == words && $0.frame.minX >= page }
    }
}
