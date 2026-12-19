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

/// The person opens a work's page from a composer's page, an album's Details
/// or a track's Credits, and uses it, in a window of the test's own over a
/// fake core (`WorkPageFixture`): its parts, releases and recordings, and Back.
/// The library's first work has a part, a release and two recordings, and its
/// composer's page lists them.
///
/// Spec, §2.4, *A composer's page* and *A work's page*: a composer's page
/// lists its works with their parts indented, and a part opens the page of the
/// work it is part of; a work's page lists its parts, releases and recordings,
/// and a part on it opens its own page; a release opens its album; a recording
/// opens its album at the track on a double click and offers the track menu
/// (§9.7); a work's page opens from Details and other pages in place of what
/// the Library showed, with Back (§2.1).
@MainActor
@Suite("A work's page")
struct WorkPageInteractionTests {
    private typealias Fixture = WorkPageFixture

    @Test("A work on a composer's page opens its page with Back")
    func workOnTheComposerPageOpensItsPage() async throws {
        try await open { run, app in
            try await run.openComposerPage()
            let work = try await run.row(Fixture.work)
            let over = try await run.overBudget(
                .openWorkFromComposerPage,
                settling: "the work's page to open",
                until: { run.target.uiStore.libraryPages.count == 2 }
            ) {
                try run.click(at: work)
            }

            #expect(try run.lists(Fixture.work))
            #expect(try run.lists(Fixture.recording))
            #expect(
                run.buttonNames().contains("Back to \(Fixture.composer)")
            )
            #expect(workHeads(app) == [Fixture.workId])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A part on a composer's page opens the page of its work")
    func partOnTheComposerPageOpensItsWorksPage() async throws {
        try await open { run, app in
            try await run.openComposerPage()
            let part = try await run.row(Fixture.part)
            let over = try await run.overBudget(
                .openPartFromComposerPage,
                settling: "the page of the part's work to open",
                until: { run.target.uiStore.libraryPages.count == 2 }
            ) {
                try run.click(at: part)
            }

            #expect(try run.lists(Fixture.work))
            #expect(try run.listsRow(Fixture.part))
            #expect(
                run.buttonNames().contains("Back to \(Fixture.composer)")
            )
            #expect(workHeads(app) == [Fixture.workId])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A part on a work's page opens its own page")
    func partOnTheWorksPageOpensItsPage() async throws {
        try await open { run, app in
            try await run.openWorkPage()
            let part = try await run.row(Fixture.part)
            let over = try await run.overBudget(
                .openPartFromWorkPage,
                settling: "the part's page to open",
                until: { run.target.uiStore.libraryPages.count == 3 }
            ) {
                try run.click(at: part)
            }

            #expect(try run.lists(Fixture.part))
            #expect(try !run.listsRow(Fixture.part))
            #expect(run.buttonNames().contains("Back to \(Fixture.work)"))
            // The Back of the part's page reads the title of the work it returns to.
            #expect(
                workHeads(app) == [
                    Fixture.workId, Fixture.partId, Fixture.workId,
                ]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A release on a work's page opens its album in the grid")
    func releaseOnTheWorksPageOpensItsAlbum() async throws {
        try await open { run, _ in
            try await run.openWorkPage()
            let release = try await run.row(Fixture.album)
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

            #expect(try run.lists(Fixture.recording))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A double click on a recording opens its album at the track")
    func doubleClickOnARecordingOpensItsAlbumAtTheTrack() async throws {
        try await open { run, _ in
            try await run.openWorkPage()
            let row = try await run.recordingRow(Fixture.recording)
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
            #expect(try run.gridShows(Fixture.recording))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Credits in a recording's menu opens the track's credits")
    func creditsInARecordingsMenuOpensTheCredits() async throws {
        try await open { run, _ in
            try await run.withKeyFocus {
                try await run.openWorkPage()
                let row = try await run.recordingRow(Fixture.recording)
                let over = try await run.overBudget(.showRecordingCredits) {
                    try await run.openCredits(at: row)
                }
                try await run.reopenCredits(at: row)
                let title = try await run.layerElement(Fixture.recording)
                let words = try run.layerWords(in: title.window)
                #expect(
                    words.contains { $0.contains(Fixture.work) },
                    "the popover does not show \(Fixture.work): \(words)"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A work's title in an album's Details opens the work's page")
    func workInDetailsOpensItsPage() async throws {
        try await open { run, app in
            try await run.withKeyFocus {
                try await run.openDetails()
                let work = try await run.layerElement(Fixture.work)
                let over = try await run.overBudget(.openWorkFromDetails) {
                    try run.press(work, at: .wordsStart)
                }

                #expect(run.window.attachedSheet == nil)
                #expect(
                    try run.element(startingWith: "Back", as: .button) != nil
                )
                #expect(try run.lists(Fixture.recording))
                #expect(workHeads(app) == [Fixture.workId])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A work's title in a track's Credits opens the work's page")
    func workInCreditsOpensItsPage() async throws {
        try await open { run, app in
            try await run.openPage(of: Fixture.album)
            let row = try await run.pageText(Fixture.recording)
            try await run.withKeyFocus {
                try await run.openCredits(at: row.center)
                let work = try await run.layerElement(Fixture.work)
                let over = try await run.overBudget(.openFromTrackCredits) {
                    try run.press(work, at: .wordsStart)
                }

                #expect(
                    try run.element(startingWith: "Back", as: .button) != nil
                )
                #expect(try run.lists(Fixture.recording))
                #expect(workHeads(app) == [Fixture.workId])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Back on a work's page shows the composer's page again")
    func backShowsThePageTheWorkWasOpenedFrom() async throws {
        try await open { run, _ in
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

            #expect(try run.lists(Fixture.composer))
            #expect(try run.listsRow(Fixture.work))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Runs `body` in a window over a fake core that gives the work page
    /// fixture.
    private func open(
        _ body: (GridWindow, FakeApp) async throws -> Void
    ) async throws {
        try await FakeApp.with(
            albums: Fixture.albums,
            people: Fixture.people,
            cover: FakeAlbumPage.runCover
        ) { app in
            try await GridWindow.open(.landscape, on: app, minimumCardRows: 1) {
                run in
                try await body(run, app)
            }
        }
    }

    /// The works whose heads the app asked core for, in order.
    private func workHeads(_ app: FakeApp) -> [String] {
        app.line.calls.all.filter { $0.name == "workHead.setId" }
            .map(\.arguments)
    }
}

extension GridWindow {
    /// Opens the composer's page, as the page opens in place of the grid from
    /// an album, a credit or search, and returns once its works list.
    fileprivate func openComposerPage() async throws {
        target.uiStore.openPerson(WorkPageFixture.composerId)
        try await settled("the composer's page to open") {
            target.uiStore.libraryPages.count == 1
        }
        _ = try await row(WorkPageFixture.work)
    }

    /// Opens the album's page and its Details sheet, and returns once the
    /// sheet shows the work.
    fileprivate func openDetails() async throws {
        try await openPage(of: WorkPageFixture.album)
        // The sheet takes the Mac's key focus, in the case's key focus scope.
        try await focus()
        try click(centerOf: try pageControl("Details"))
        try await settled("the Details sheet to show the work") {
            guard let sheet = window.attachedSheet else { return false }
            return try layerWords(in: sheet)
                .contains { $0.contains(WorkPageFixture.work) }
        }
    }

    /// Opens the page of the first work from its composer's page.
    fileprivate func openWorkPage() async throws {
        try await openComposerPage()
        try click(at: try await row(WorkPageFixture.work))
        try await settled("the work's page to open") {
            target.uiStore.libraryPages.count == 2
        }
        _ = try await recordingRow(WorkPageFixture.recording)
    }

    /// Where the row, a button, titled `title` stands on the open page, once
    /// the page lists it in place.
    fileprivate func row(_ title: String) async throws -> CGPoint {
        var point: CGPoint?
        try await settled("the page to list \(title)") {
            point = try elements(of: .button)
                .first { isRow($0, titled: title) }
                .map { frame(of: $0).center }
            return point != nil
        }
        return try #require(point)
    }

    /// Whether the open page lists a row, a button, titled `title`.
    fileprivate func listsRow(_ title: String) throws -> Bool {
        try elements(of: .button)
            .contains { isRow($0, titled: title) }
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
