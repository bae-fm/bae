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

/// The person opens what a track's menu offers on an album's page: its
/// Credits, a name in them, Save as… and New playlist…. The tests that stay on
/// the page open it alone over a fake core, and the tests that open another
/// page or use the title bar's search open it in a window of the running app.
/// Each test checks what the app then shows, and each view's work against its
/// budget.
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
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A work's title in a track's Credits opens the work's page")
    func workInCreditsOpensItsPage() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.title)
            let row = try await run.pageText(PageAlbum.track)
            try await run.withKeyFocus {
                try await run.openCredits(at: row.center)
                let work = try await run.layerElement(PageAlbum.work)
                let over = try await run.overBudget(.openFromTrackCredits) {
                    try run.press(work, at: .wordsStart)
                }
                #expect(
                    try run.element(startingWith: "Back", as: .button) != nil
                )
                #expect(try run.lists(PageAlbum.work))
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

    @Test("Cancel closes the New playlist sheet, which stays closed")
    func cancellingTheNewPlaylist() async throws {
        try await GridWindow.open(.landscape) { run in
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
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}
