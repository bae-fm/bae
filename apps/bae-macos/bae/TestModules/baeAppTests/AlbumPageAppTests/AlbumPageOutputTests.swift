import AppKit
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person asks for a copy of a release, or for its storage, from an open
/// album's menu, in a window of the running app. Each test checks that the
/// panel or sheet the choice asks for opens, and each view's work against its
/// budget. Each system panel is cancelled, so nothing is written.
///
/// Spec, §2.1 and §5.3: the album's menu offers the release's own items.
@MainActor
@Suite("Copies and storage from an album's page", .serialized)
struct AlbumPageOutputTests {
    @Test("Save as… in the album's menu opens the folder panel with formats")
    func saveAsOpensTheFolderPanel() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.title)
            let options = try run.pageControl("Album options")
            var panel: SystemPanel.Shown?
            let over = try await run.overBudget(.saveAlbumAs) {
                try run.click(centerOf: options)
                try await run.chooseInMenu("Save as…")
                panel = try await SystemPanel.cancel()
            }
            #expect(panel?.prompt == "Export here")
            #expect(panel?.hasAccessory == true)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Export… in the album's menu opens the folder panel")
    func exportOpensTheFolderPanel() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.title)
            let options = try run.pageControl("Album options")
            var panel: SystemPanel.Shown?
            let over = try await run.overBudget(.exportRelease) {
                try run.click(centerOf: options)
                // Export…'s panel holds the line's press until it closes.
                let cancelled = SystemPanel.cancelModal()
                try await run.chooseInMenu("Export…")
                panel = cancelled.shown
            }
            #expect(panel?.prompt == "Export here")
            #expect(panel?.hasAccessory == false)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Manage storage… opens the release's Storage sheet")
    func manageStorageOpensTheSheet() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.openPage(of: PageAlbum.title)
            let options = try run.pageControl("Album options")
            let over = try await run.overBudget(.manageStorage) {
                try run.click(centerOf: options)
                try await run.chooseInMenu("Manage storage…")
            }
            let sheet = try #require(run.window.attachedSheet)
            let words = try run.layerWords(in: sheet)
            for expected in ["Storage", "track-1.wav"] {
                #expect(words.contains(expected), "\(words)")
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
