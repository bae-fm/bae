import AppKit
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person asks for a copy of a release, or for its storage, from an
/// album's menu, on the album's page over a fake core. Each test checks that
/// the panel or sheet the choice asks for opens, and each view's work against
/// its budget. Each system panel is cancelled, so nothing is written.
///
/// Spec, §2.1 and §5.3: the album's menu offers the release's own items.
@MainActor
@Suite("Copies and storage from an album's page", .serialized)
struct AlbumPageOutputTests {
    @Test("Save as… in the album's menu opens the folder panel with formats")
    func saveAsOpensTheFolderPanel() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                let options = try run.enabledElement(named: "Album options")
                let asked = run.panels
                let over = try await run.overBudget(.saveAlbumAs) {
                    try run.click(centerOf: options)
                    try await run.chooseInMenu("Save as…")
                }
                let panel = asked.shown
                #expect(panel?.prompt == "Export here")
                #expect(panel?.hasAccessory == true)
                #expect(
                    run.calls("subscribeSaveChoice")
                        == ["flac"]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Export… in the album's menu opens the folder panel")
    func exportOpensTheFolderPanel() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                let options = try run.enabledElement(named: "Album options")
                let asked = run.panels
                let over = try await run.overBudget(.exportRelease) {
                    try run.click(centerOf: options)
                    try await run.chooseInMenu("Export…")
                }
                let panel = asked.shown
                #expect(panel?.prompt == "Export here")
                #expect(panel?.hasAccessory == false)
                #expect(run.calls("enqueueExport").isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Manage storage… opens the release's Storage sheet")
    func manageStorageOpensTheSheet() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                let options = try run.enabledElement(named: "Album options")
                let over = try await run.overBudget(.manageStorage) {
                    try run.click(centerOf: options)
                    try await run.chooseInMenu("Manage storage…")
                }
                let sheet = try #require(run.window.attachedSheet)
                let words = try run.layerWords(in: sheet)
                for expected in ["Storage", PageAlbum.fileName] {
                    #expect(words.contains(expected), "\(words)")
                }
                #expect(
                    run.calls("releaseFiles.setRequest").last?
                        .contains(PageAlbum.releaseId) == true
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}
