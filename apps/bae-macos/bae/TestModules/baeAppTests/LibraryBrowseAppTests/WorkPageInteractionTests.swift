import AppKit
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The person opens a work's page from a composer's page and uses it, in a
/// window of the running app: its parts, releases and recordings, and Back.
/// The library's first work has a part, a release and two recordings, and its
/// composer's page lists them.
///
/// Spec, §2.4, *A composer's page* and *A work's page*: a composer's page
/// lists its works with their parts indented, and a part opens the page of the
/// work it is part of; a work's page lists its parts, releases and recordings,
/// and a part on it opens its own page; a release opens its album; a recording
/// opens its album at the track on a double click and offers the track menu
/// (§9.7); a work's page opens in place of what the Library showed, with Back
/// (§2.1).
@MainActor
@Suite("A work's page")
struct WorkPageInteractionTests {
    private static let composer = "Composer 01"
    private static let work = "Work 01"
    private static let part = "Movement One"
    private static let album = "Album 05"
    private static let recording = "Album 05 Track 1"

    @Test("A work on a composer's page opens its page with Back")
    func workOnTheComposerPageOpensItsPage() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openComposerPage()
            let work = try await run.composerPageRow(Self.work)
            let over = try await run.overBudget(
                .openWorkFromComposerPage,
                settling: "the work's page to open",
                until: { run.target.uiStore.libraryPages.count == 2 }
            ) {
                try run.click(at: work)
            }

            #expect(try run.lists(Self.work))
            #expect(try run.lists(Self.recording))
            #expect(run.buttonNames().contains("Back to \(Self.composer)"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A part on a composer's page opens the page of its work")
    func partOnTheComposerPageOpensItsWorksPage() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openComposerPage()
            let part = try await run.composerPageRow(Self.part)
            let over = try await run.overBudget(
                .openPartFromComposerPage,
                settling: "the page of the part's work to open",
                until: { run.target.uiStore.libraryPages.count == 2 }
            ) {
                try run.click(at: part)
            }

            #expect(try run.lists(Self.work))
            #expect(try run.listsRow(Self.part))
            #expect(run.buttonNames().contains("Back to \(Self.composer)"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A part on a work's page opens its own page")
    func partOnTheWorksPageOpensItsPage() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openWorkPage()
            let part = try await run.pageRow(Self.part)
            let over = try await run.overBudget(
                .openPartFromWorkPage,
                settling: "the part's page to open",
                until: { run.target.uiStore.libraryPages.count == 3 }
            ) {
                try run.click(at: part)
            }

            #expect(try run.lists(Self.part))
            #expect(try !run.listsRow(Self.part))
            #expect(run.buttonNames().contains("Back to \(Self.work)"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A release on a work's page opens its album in the grid")
    func releaseOnTheWorksPageOpensItsAlbum() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openWorkPage()
            let release = try await run.pageRow(Self.album)
            let over = try await run.overBudget(
                .openReleaseFromWorkPage,
                settling: "the album to open in the grid",
                until: {
                    run.target.uiStore.libraryPages.isEmpty
                        && (run.recording.passes().last?.detail?.height ?? 0)
                            > 40
                }
            ) {
                try run.click(at: release)
            }

            #expect(try run.lists(Self.recording))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A double click on a recording opens its album at the track")
    func doubleClickOnARecordingOpensItsAlbumAtTheTrack() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openWorkPage()
            let row = try await run.recordingRow(Self.recording)
            let over = try await run.overBudget(
                .openAlbumFromRecording,
                settling: "the track to be revealed in its album",
                until: {
                    run.target.uiStore.libraryPages.isEmpty
                        && (run.recording.passes().last?.detail?.height ?? 0)
                            > 40
                }
            ) {
                try run.doubleClick(at: row)
            }

            #expect(run.target.uiStore.libraryPages.isEmpty)
            #expect(try run.gridShows(Self.recording))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Credits in a recording's menu opens the track's credits")
    func creditsInARecordingsMenuOpensTheCredits() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openWorkPage()
            let row = try await run.recordingRow(Self.recording)
            let over = try await run.overBudget(.showRecordingCredits) {
                try await run.openCredits(at: row)
            }
            try await run.reopenCredits(at: row)
            let title = try await run.layerElement(Self.recording)
            let words = try run.layerWords(in: title.window)
            #expect(
                words.contains { $0.contains(Self.work) },
                "the popover does not show \(Self.work): \(words)"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Back on a work's page shows the composer's page again")
    func backShowsThePageTheWorkWasOpenedFrom() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openWorkPage()
            let back = try #require(
                try run.element(startingWith: "Back to", as: .button)
            )
            let point = run.frame(of: back).center
            let over = try await run.overBudget(
                .backFromWorkPage,
                settling: "the composer's page to show again",
                until: { run.target.uiStore.libraryPages.count == 1 }
            ) {
                try run.click(at: point)
            }

            #expect(try run.lists(Self.composer))
            #expect(try run.listsRow(Self.work))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}

extension GridWindow {
    /// Opens the page of the composer named `composer` from a search, as the
    /// setup of an interaction with it, and returns once its works list.
    fileprivate func openComposerPage() async throws {
        try await search(for: "Composer 01")
        try await pickResult("Composer 01")
        try await settled("the composer's page to open") {
            target.uiStore.libraryPages.count == 1
        }
        _ = try await composerPageRow("Work 01")
    }

    /// Opens the page of the first work from its composer's page.
    fileprivate func openWorkPage() async throws {
        try await openComposerPage()
        try click(at: try await composerPageRow("Work 01"))
        try await settled("the work's page to open") {
            target.uiStore.libraryPages.count == 2
        }
        _ = try await recordingRow("Album 05 Track 1")
    }

    /// Where the row of the work or part titled `title` stands on the open
    /// composer's page, once the page lists it in place.
    fileprivate func composerPageRow(_ title: String) async throws -> CGPoint {
        try await resultPoint(title)
    }

    /// Where the row of the part or release titled `title` stands on the open
    /// work's page, once the page lists it in place.
    fileprivate func pageRow(_ title: String) async throws -> CGPoint {
        try await resultPoint(title)
    }

    /// Whether the open page lists a row, a button, titled `title`.
    fileprivate func listsRow(_ title: String) throws -> Bool {
        try elements(of: .button)
            .contains { node in
                names(node)
                    .contains { $0 == title || $0.hasPrefix("\(title),") }
            }
    }

    /// Where the recording titled `title` stands on the open work's page, once
    /// the page lists it.
    fileprivate func recordingRow(_ title: String) async throws -> CGPoint {
        var found: CGPoint?
        try await settled("the page to list the recording \(title)") {
            found = try texts().first { $0.text == title }?.frame.center
            return found != nil
        }
        return try #require(found)
    }
}
