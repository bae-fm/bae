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

/// The person looks at a release from an album's page: picks another release,
/// opens its Details, its pictures and its artist, and reads and closes
/// Details. The tests that stay on the page open it alone over a fake core,
/// and the tests that open another page or the pictures open it in a window
/// of the running app. Each test checks what the app then shows, and each
/// view's work against its budget.
///
/// Spec, §2.4, *The album page*: each artist the page names is a link that
/// opens the person's page; the release picker chooses the shown release;
/// §2.4, *Details*: the Details button opens the release's sheet, whose names
/// and works are links that close the sheet and open their pages; §4: the
/// album's cover opens the release's pictures.
@MainActor
@Suite("Looking at a release from an album's page", .serialized)
struct AlbumPageReleaseTests {
    @Test("A release picked in the picker shows its tracks")
    func pickingAReleaseShowsIt() async throws {
        try await PageAlbum.open { run in
            let segments = try run.elements(of: .tab).sorted { $0.x < $1.x }
            try #require(segments.count == 2)
            let over = try await run.overBudget(.chooseRelease) {
                try run.click(centerOf: segments[1])
            }
            let words = try run.windowWords()
            #expect(words.contains(PageAlbum.otherTrack))
            #expect(!words.contains(PageAlbum.track))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Details opens the release's sheet with its credits")
    func detailsOpensTheSheet() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                let details = try run.enabledElement(named: "Details")
                let over = try await run.overBudget(.openDetails) {
                    try run.click(centerOf: details)
                }
                let sheet = try #require(run.window.attachedSheet)
                let words = try run.layerWords(in: sheet)
                for expected in [PageAlbum.title, PageAlbum.work, "Done"] {
                    #expect(
                        words.contains { $0.contains(expected) },
                        "the sheet does not show \(expected): \(words)"
                    )
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Done closes the Details sheet")
    func doneClosesDetails() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                try await run.openDetails(
                    from: run.enabledElement(named: "Details")
                )
                let done = try await run.layerControl(named: "Done", "Done")
                let over = try await run.overBudget(.closeDetails) {
                    try run.press(done)
                }
                #expect(run.window.attachedSheet == nil)
                #expect(try run.windowWords().contains(PageAlbum.track))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("The artist's name in Details opens the artist's page")
    func artistInDetailsOpensTheirPage() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.withKeyFocus {
                try await run.openDetails()
                let artist = try await run.layerElement(PageAlbum.artist)
                let over = try await run.overBudget(.openArtistFromDetails) {
                    try run.press(artist, at: .wordsStart)
                }
                #expect(run.window.attachedSheet == nil)
                #expect(
                    try run.element(startingWith: "Back", as: .button) != nil
                )
                #expect(try run.lists(PageAlbum.artist))
                #expect(!run.target.uiStore.libraryPages.isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A work's title in Details opens the work's page")
    func workInDetailsOpensItsPage() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.withKeyFocus {
                try await run.openDetails()
                let work = try await run.layerElement(PageAlbum.work)
                let over = try await run.overBudget(.openWorkFromDetails) {
                    try run.press(work, at: .wordsStart)
                }
                #expect(run.window.attachedSheet == nil)
                #expect(
                    try run.element(startingWith: "Back", as: .button) != nil
                )
                #expect(try run.lists(PageAlbum.work))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("The artist's name on the page opens the artist's page")
    func artistOnThePageOpensTheirPage() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.title)
            let artist = try run.pageControl(PageAlbum.artist)
            try await run.withKeyFocus {
                let over = try await run.overBudget(.openArtistFromAlbum) {
                    try run.clickWords(of: artist)
                }
                #expect(
                    try run.element(startingWith: "Back", as: .button) != nil
                )
                #expect(try run.lists(PageAlbum.artist))
                #expect(!run.target.uiStore.libraryPages.isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A click on the cover opens the release's pictures on it")
    func coverOpensThePictures() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.title)
            // The cover, 340 points wide, is left of the header's column,
            // whose Play button stands level with its lower half.
            let play = run.frame(of: try run.pageControl("Play"))
            try await run.withKeyFocus {
                let over = try await run.overBudget(.browseImages) {
                    try run.click(
                        at: CGPoint(x: play.minX - 150, y: play.midY)
                    )
                }
                #expect(run.target.uiStore.lightbox != nil)
                #expect(try run.element(named: "Close", as: .button) != nil)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}

extension GridWindow {
    /// Opens the page of the album and its Details sheet, as the test's
    /// setup.
    fileprivate func openDetails() async throws {
        try await openPage(of: PageAlbum.title)
        try await openDetails(from: pageControl("Details"))
    }
}

extension HarnessWindow {
    /// Clicks the page's Details button, `details`, and waits for its sheet
    /// to show the work, as the test's setup.
    fileprivate func openDetails(from details: AccessibilityTree.Node)
        async throws
    {
        // The sheet takes the Mac's key focus, in the case's key focus scope.
        try await focus()
        try click(centerOf: details)
        try await settled("the Details sheet to show the work") {
            guard let sheet = window.attachedSheet else { return false }
            return try layerWords(in: sheet)
                .contains { $0.contains(PageAlbum.work) }
        }
    }
}
