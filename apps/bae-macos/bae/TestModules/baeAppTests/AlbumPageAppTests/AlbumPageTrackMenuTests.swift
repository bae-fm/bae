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

/// The person opens what a track's menu offers on an album's page: its
/// Credits, Save as…, New playlist… and, when the playlists could not be read,
/// Details…. The work page's tests open a work from
/// the Credits. The tests that stay on the page open it alone over a fake
/// core, and the test that uses the New playlist sheet's Cancel opens it in a
/// window of the running app. Each test checks what the app then shows, and
/// each view's work against its budget.
///
/// Spec, §2.4, *A track's credits*: each track's menu offers Credits, a
/// popover titled with the track's title and number; §5.3 and §9.7, the track
/// menu.
@MainActor
@Suite("A track's menu on an album's page", .serialized)
struct AlbumPageTrackMenuTests {
    @Test("Credits shows the track's title, number and work")
    func creditsShowsTheTracksCredits() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                let row = try run.textFrame(PageAlbum.track)
                let over = try await run.overBudget(.showTrackCredits) {
                    try await run.openCredits(at: row.center)
                }
                let work = try await run.layerElement(PageAlbum.work)
                let words = try run.layerWords(in: work.window)
                for expected in [
                    PageAlbum.track, "Track 1", PageAlbum.composer,
                ] {
                    #expect(
                        words.contains { $0.contains(expected) },
                        "the popover does not show \(expected): \(words)"
                    )
                }
                #expect(
                    run.calls("trackCredits.setId")
                        == [PageAlbum.trackId(0)]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Save as… opens the save panel with the track's name")
    func saveAsOpensTheSavePanel() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                let row = try run.textFrame(PageAlbum.track)
                let asked = run.panels
                let over = try await run.overBudget(.saveTrackAs) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Save as…")
                }
                let name = asked.shown?.name
                #expect(
                    name?.contains(PageAlbum.track) == true,
                    "\(name ?? "")"
                )
                #expect(
                    run.calls("saveTrackSuggestedName")
                        == [PageAlbum.trackId(0)]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A track's save that fails after the page closes shows Export failed")
    func closingThePageLeavesTheTrackSaving() async throws {
        let shown = AlbumPageScreen.Shown()
        try await PageAlbum.open(shown: shown) { run in
            try await run.withKeyFocus {
                run.app.handle.fakeTransfers.saveTrackError.change {
                    $0 = .Diagnostic(
                        category: .config,
                        detail: "Test save refusal"
                    )
                }
                run.app.line.hold(call: "saveTrack")
                run.panels.answer = .OK
                let row = try run.textFrame(PageAlbum.track)
                let over = try await run.overBudget(
                    .leaving(.closeAlbumPageWhileSavingTrack)
                ) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Save as…")
                    try await run.settled("the track to save") {
                        !run.calls("saveTrack").isEmpty
                    }
                    shown.isShown = false
                    try await run.settled("the page to close") {
                        shown.hasClosed
                    }
                    #expect(
                        run.app.line.handOnHeld(call: "saveTrack"),
                        "Closing the page ended the save"
                    )
                }
                let alert = try #require(
                    run.questionPanel,
                    "The failed save showed no alert"
                )
                let words = try run.layerWords(in: alert)
                #expect(words.contains("Export failed"), "\(words)")
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("New playlist… in Add to playlist opens the sheet for a new one")
    func newPlaylistOpensTheSheet() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                let row = try run.textFrame(PageAlbum.track)
                let over = try await run.overBudget(.newPlaylistWithTrack) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Add to playlist")
                    try await run.chooseInMenu("New playlist…")
                }
                let sheet = try #require(run.window.attachedSheet)
                let words = try run.layerWords(in: sheet)
                #expect(
                    words.contains { $0.contains("Who sees it") },
                    "\(words)"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Details… in Add to playlist shows why the read failed")
    func playlistReadDetailsShowsTheCause() async throws {
        let playlists = FakePlaylistState()
        let failure = BridgeError.Diagnostic(
            category: .databaseBusy,
            detail: "Test read failure"
        )
        playlists.failAddTargetsReads(with: failure)
        let cause = try #require(DisplayError(failure)).line
        try await PageAlbum.open(playlists: playlists) { run in
            try await run.withKeyFocus {
                let row = try run.textFrame(PageAlbum.track)
                let over = try await run.overBudget(.showPlaylistReadFailure) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Add to playlist")
                    try await run.chooseInMenu("Details…")
                }
                let alert = try #require(
                    run.questionPanel,
                    "Details… showed no alert"
                )
                let words = try run.alertWords(in: alert)
                #expect(
                    words.contains("Could not read your library"),
                    "\(words)"
                )
                #expect(
                    words.contains("\(cause)\n\nTest read failure"),
                    "\(words)"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Cancel closes the New playlist sheet, which stays closed")
    func cancellingTheNewPlaylist() async throws {
        try await WindowAlbum.open { run, _ in
            try await run.openPage(of: PageAlbum.title)
            let row = try await run.pageText(PageAlbum.track)
            try await run.withKeyFocus {
                try run.rightClick(at: row.center)
                try await run.chooseInMenu("Add to playlist")
                try await run.chooseInMenu("New playlist…")
                let cancel = try await run.layerControl(
                    named: "Cancel",
                    "Cancel"
                )
                let over = try await run.overBudget(.cancelNewPlaylist) {
                    try run.press(cancel)
                }
                #expect(run.window.attachedSheet == nil)
                // Another field takes the keyboard, which ends the editing of
                // the sheet's name field.
                try await run.focusSearchField()
                try await run.settled()
                #expect(run.window.attachedSheet == nil)
                #expect(run.calls("createOfPicked").isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}
