import AppKit
import BaeKit
import FakeCore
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
/// others, both deletes ask first, a delete that succeeds closes the page,
/// and one that fails shows on the app's alert; §5.3, a track menu's Add to
/// playlist.
@MainActor
@Suite("Changing the library from an album's page", .serialized)
struct AlbumPageChangeTests {
    @Test("A playlist in a track menu's Add to playlist gets the track")
    func addingATrackToAPlaylist() async throws {
        try await WindowAlbum.open { run, _ in
            try await run.openPage(of: PageAlbum.title)
            let track = PageAlbum.tracks[1]
            let row = try await run.pageText(track)
            try await run.withKeyFocus {
                try await run.checkAlbumInteraction(
                    .addTrackToPlaylist,
                    call: RecordedCall(
                        "appendPickedToPlaylist",
                        "\(WindowAlbum.rowPlaylistId), \(BridgeTrackList.release), \([PageAlbum.trackId(1)])"
                    )
                ) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Add to playlist")
                    try await run.chooseInMenu("Row Playlist")
                }
            }
            try await run.openPlaylistPage("Row Playlist")
            #expect(try run.sidePaneLists(track))
        }
    }

    @Test("A playlist in the picked tracks' Add to playlist gets them")
    func addingPickedTracksToAPlaylist() async throws {
        try await WindowAlbum.open { run, _ in
            try await run.openPage(of: PageAlbum.title)
            let tracks = PageAlbum.tracks
            try await run.pick([tracks[2], tracks[1]])
            let row = try await run.pageText(tracks[2])
            try await run.withKeyFocus {
                try await run.checkAlbumInteraction(
                    .addPickedToPlaylist,
                    call: RecordedCall(
                        "appendPickedToPlaylist",
                        "\(WindowAlbum.pickedPlaylistId), \(BridgeTrackList.release), \([PageAlbum.trackId(1), PageAlbum.trackId(2)])"
                    )
                ) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Add to playlist")
                    try await run.chooseInMenu("Picked Playlist")
                }
            }
            try await run.openPlaylistPage("Picked Playlist")
            #expect(try run.sidePaneLists(tracks[1]))
            #expect(try run.sidePaneLists(tracks[2]))
        }
    }

    @Test("Set as primary release makes the shown release the primary one")
    func settingThePrimaryRelease() async throws {
        try await WindowAlbum.open(
            change: .primaryRelease(
                PageAlbum.releases(order: [
                    PageAlbum.otherReleaseId, PageAlbum.releaseId,
                ])
            )
        ) { run, _ in
            try await run.openPage(of: PageAlbum.title)
            try await run.showSecondRelease(of: PageAlbum.title)
            let options = try run.pageControl("Album options")
            try await run.withKeyFocus {
                try await run.checkAlbumInteraction(
                    .setPrimaryRelease,
                    call: RecordedCall(
                        "setPrimaryRelease",
                        "\(PageAlbum.albumId), \(PageAlbum.otherReleaseId)"
                    )
                ) {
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
            }
        }
    }

    @Test("Delete release, then Delete, takes the release off the album")
    func deletingARelease() async throws {
        try await WindowAlbum.open(
            change: .deleteRelease(
                PageAlbum.releases(order: [PageAlbum.otherReleaseId])
            )
        ) { run, _ in
            try await run.openPage(of: PageAlbum.title)
            let options = try run.pageControl("Album options")
            try await run.withKeyFocus {
                try await run.checkAlbumInteraction(
                    .deleteRelease,
                    call: RecordedCall("deleteRelease", PageAlbum.releaseId)
                ) {
                    try await run.deleteFromPage(
                        "Delete release",
                        options: options
                    )
                }
            }
            let closed = run.showsDetail(of: nil)
            #expect(closed, "\(run.detailState())")
            try await run.openPage(of: PageAlbum.title)
            #expect(
                try run.pageWords()
                    .contains("\(PageAlbum.title) Other 1")
            )
        }
    }

    @Test("Delete album…, then Delete, takes the album off the grid")
    func deletingTheAlbum() async throws {
        try await WindowAlbum.open(change: .delete) { run, _ in
            try await run.openPage(of: PageAlbum.title)
            let options = try run.pageControl("Album options")
            try await run.withKeyFocus {
                try await run.checkAlbumInteraction(
                    .deleteAlbumFromPage,
                    call: RecordedCall("deleteAlbum", PageAlbum.albumId)
                ) {
                    try await run.deleteFromPage(
                        "Delete album…",
                        options: options
                    )
                }
            }
            let closed = run.showsDetail(of: nil)
            #expect(closed, "\(run.detailState())")
            #expect(run.recording.card(PageAlbum.title) == nil)
            #expect(try !run.lists(PageAlbum.title))
        }
    }

    @Test(
        "A delete that fails after the page closed says so on the app's alert",
        arguments: [
            (
                "Delete release",
                RecordedCall("deleteRelease", PageAlbum.releaseId),
                LateDeleteInteraction.refuseReleaseAfterClose
            ),
            (
                "Delete album…",
                RecordedCall("deleteAlbum", PageAlbum.albumId),
                LateDeleteInteraction.refuseAlbumAfterClose
            ),
        ]
    )
    func failingADeleteAfterThePageClosed(
        item: String,
        call: RecordedCall,
        interaction: LateDeleteInteraction
    ) async throws {
        let failure = BridgeError.Diagnostic(
            category: .database,
            detail: "the delete was refused"
        )
        try await WindowAlbum.open(change: .refuseDelete(failure)) { run, app in
            // The app's alert shows in the window that is the main one.
            run.window.identifier = ErrorAlertWindow.main.identifier
            app.line.hold(call: call.name)
            try await run.openPage(of: PageAlbum.title)
            let options = try run.pageControl("Album options")
            let close = try run.pageControl("Close")
            try await run.withKeyFocus {
                try await run.checkAlbumInteraction(
                    .lateDelete(interaction),
                    call: call,
                    answer: {
                        try run.click(centerOf: close)
                        try await run.settled("the page to close") {
                            run.showsDetail(of: nil)
                        }
                        try #require(app.line.handOnHeld(call: call.name))
                        try await run.settled("the alert to show") {
                            run.questionPanel != nil
                        }
                    }
                ) {
                    try await run.deleteFromPage(item, options: options)
                }
                let alert = try #require(run.questionPanel)
                let words = try run.layerWords(in: alert)
                #expect(words.contains("Delete failed"), "\(words)")
                HostedInput.press(try run.button("OK", of: alert))
                try await run.settled("the alert to close") {
                    run.questionPanel == nil
                }
            }
        }
    }

    @Test(
        "A release delete that ends after another album opened leaves it open"
    )
    func finishingAReleaseDeleteOverAnotherAlbum() async throws {
        try await WindowAlbum.open(
            change: .deleteRelease(
                PageAlbum.releases(order: [PageAlbum.otherReleaseId])
            )
        ) { run, app in
            app.line.hold(call: "deleteRelease")
            try await run.openPage(of: PageAlbum.title)
            let options = try run.pageControl("Album options")
            try await run.withKeyFocus {
                try await run.checkAlbumInteraction(
                    .lateDelete(.finishReleaseOverAnotherAlbum),
                    call: RecordedCall("deleteRelease", PageAlbum.releaseId),
                    answer: {
                        try await run.openPage(of: "Album 39")
                        try #require(
                            app.line.handOnHeld(call: "deleteRelease")
                        )
                    }
                ) {
                    try await run.deleteFromPage(
                        "Delete release",
                        options: options
                    )
                }
            }
            #expect(run.showsDetail(of: "album-39"), "\(run.detailState())")
        }
    }
}

extension GridWindow {
    /// Deletes through `item` of the menu that the open page's `options`
    /// button opens, and confirms the delete.
    fileprivate func deleteFromPage(
        _ item: String,
        options: AccessibilityTree.Node
    ) async throws {
        try click(centerOf: options)
        try await chooseInMenu(item)
        try await pressInQuestion("Delete")
    }

    /// Whether the side pane, at the window's right, lists `words`.
    fileprivate func sidePaneLists(_ words: String) throws -> Bool {
        let page = try #require(recording.passes().last).visible.maxX
        return try texts()
            .contains { $0.text == words && $0.frame.minX >= page }
    }
}
