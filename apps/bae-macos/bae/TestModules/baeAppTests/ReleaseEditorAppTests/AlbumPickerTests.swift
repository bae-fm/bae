import AppKit
import BaeKit
import FakeCore
import Testing

@testable import BaeKitServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The release editor's album picker when its search fails. Spec §3.8, the
/// album.
@MainActor
@Suite("Album picker", .serialized)
struct AlbumPickerTests {
    private static let cause = "The album read stopped"

    private static let failure = BridgeError.Diagnostic(
        category: .internal,
        detail: cause
    )

    @Test("A failed search opens its details")
    func aFailedSearchOpensItsDetails() async throws {
        try await withFailedSearch { run, panel, _, line in
            let details = try await run.layerControl(
                named: "Details",
                "the failed search's Details"
            )
            let over = try await run.overBudget(
                .releaseEditor(.openAlbumSearchFailureDetails)
            ) {
                try run.press(details)
                try await run.settled("Details to open the failure's alert") {
                    panel.attachedSheet != nil
                }
            }
            let alert = try #require(panel.attachedSheet)
            let words = try run.alertWords(in: alert)
            #expect(words.contains(line), "\(words)")
            try await run.closeAlert(saying: Self.cause, over: panel)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A search that answers after a failure shows its albums")
    func aSearchThatAnswersAfterAFailureShowsItsAlbums() async throws {
        let album = EditorFixture.existingAlbum
        try await withFailedSearch { run, panel, handle, line in
            #expect(
                try !run.layerWords(in: panel)
                    .contains { $0.contains(album.title) }
            )
            handle.publishAlbumSearch(
                .success([EditorFixture.existingAlbumResult]),
                for: album.title
            )
            try await run.settled("the found album to show") {
                try run.layerWords(in: panel)
                    .contains { $0.contains(album.title) }
            }
            #expect(
                try !run.layerWords(in: panel).contains { $0.contains(line) }
            )
        }
    }

    /// SwiftUI runs a view's `task(id:)` a few times in one display frame and
    /// drops the later changes.
    @Test("Letters typed at once reach the search, which reads the whole text")
    func eachLetterTypedAtOnceReachesTheSearch() async throws {
        let words = "Album" + HostedInput.lettersTypedAtOnce
        let clock = ManualClock()
        let handle = EditorFixture.handle()
        handle.seedAlbumSearch([
            words: .success([EditorFixture.existingAlbumResult])
        ])
        try await EditorFixture.open(
            handle: handle,
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let editor = try #require(run.window.attachedSheet)
            let (panel, text) = try await EditorFixture.openAlbumSearch(
                in: editor,
                run: run
            )
            let begun = clock.sleepsBegun
            try await HostedInput.insertEachLetter(words, into: text) { typed in
                // Each letter ends the pause and begins another.
                try await clock.untilSleeps(begun: begun + typed.count)
            }
            clock.advance(by: .milliseconds(200))
            try await run.settled("the found album to show") {
                try run.layerWords(in: panel)
                    .contains {
                        $0.contains(EditorFixture.existingAlbum.title)
                    }
            }
            let page = BridgePagedList.searchAlbums(query: words)
            #expect(
                run.calls("subscribeListPage")
                    == ["\(page), 0, \(UInt64.max)"]
            )
        }
    }

    /// Opens the editor's album picker on a search whose read failed, and
    /// runs `body` once the picker says so, with the failure's line.
    private func withFailedSearch(
        _ body: (HarnessWindow, NSWindow, FakeAppHandle, String) async throws
            -> Void
    ) async throws {
        let clock = ManualClock()
        let words = EditorFixture.existingAlbum.title
        let handle = EditorFixture.handle()
        handle.seedAlbumSearch([words: .failure(Self.failure)])
        let line = try #require(DisplayError(Self.failure)).line
        try await EditorFixture.open(
            handle: handle,
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let editor = try #require(run.window.attachedSheet)
            let panel = try await EditorFixture.searchAlbums(
                for: words,
                in: editor,
                run: run,
                clock: clock
            )
            try await run.settled("the picker to say the search failed") {
                try run.layerWords(in: panel).contains { $0.contains(line) }
            }
            try await body(run, panel, handle, line)
        }
    }
}
