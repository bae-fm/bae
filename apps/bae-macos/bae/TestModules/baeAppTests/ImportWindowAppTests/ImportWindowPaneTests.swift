import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Which pane the Import screen shows for each selection, and what the pane's
/// buttons do.
@MainActor
@Suite("The Import screen's pane")
struct ImportWindowPaneTests {
    private static let empty = "Select a folder"

    @Test("The pane asks for a folder until one is selected")
    func asksForAFolderUntilOneIsSelected() async throws {
        let head = "ImportCandidateHeadSubscription"
        try await Self.open(ImportPaneFixture.handle()) { run in
            #expect(try run.lists(Self.empty))
            #expect(
                try run.lists(
                    "Choose a scanned folder to search for metadata."
                )
            )
            let table = try ImportListFixture.table(in: run)
            // The table takes a click as the key window's.
            try await run.withKeyFocus {
                run.app.line.hold(read: head)
                let opening = try await run.overBudget(
                    .importPane(.openFolder),
                    settling: "the folder's draft to show",
                    until: {
                        try run.element(named: "Automatic", as: .button)
                            != nil
                    }
                ) {
                    try HostedInput.click(row: 0, in: table)
                    try await run.settled()
                    // Core has yet to say where the folder stands.
                    #expect(try !run.lists(Self.empty))
                    #expect(
                        try run.element(named: "Automatic", as: .button)
                            == nil
                    )
                    #expect(run.app.line.handOn(read: head))
                }
                #expect(opening.isEmpty, "\(opening.joined(separator: "\n"))")

                let leaving = try await run.overBudget(
                    .importPane(.deselectFolder),
                    settling: "the pane to ask for a folder",
                    until: { try run.lists(Self.empty) }
                ) {
                    try HostedInput.click(
                        row: 0,
                        in: table,
                        modifiers: .command
                    )
                }
                #expect(table.selectedRowIndexes.isEmpty)
                #expect(leaving.isEmpty, "\(leaving.joined(separator: "\n"))")
            }
        }
    }

    @Test("Selecting another folder closes the first folder's lightbox")
    func aNewSelectionClosesTheFoldersLightbox() async throws {
        let images = PreviewData.mappingImages
        var candidate = ImportPaneFixture.candidate
        candidate.images = BridgeCandidateImages(images: images)
        let picture = try #require(images.first)
        try await ImportPaneFixture.openInMainWindow(
            candidate: candidate,
            pictureBytes: BoardArtwork.gradient(named: "Folder picture")
        ) {
            fake in
            ImportPaneFixture.addSecondFolder(to: fake)
            fake.folderImages.change {
                $0 = { request in
                    BridgeFolderImages(
                        images: images,
                        focus: images.first { $0.fileId == request.focus }
                            .map {
                                BridgeFolderImageFocus(
                                    image: $0,
                                    neighbors: nil
                                )
                            }
                    )
                }
            }
        } _: { run in
            // The lightbox takes the Mac's key focus while it shows.
            try await run.withKeyFocus {
                try run.press(picture.name)
                _ = try await run.layerControl(
                    named: "Close",
                    "the lightbox to show the picture"
                )
                let table = try ImportListFixture.table(in: run)

                // The lightbox's panel keeps the keys until it closes, so
                // the count starts without making the window key.
                let over = try await run.overBudget(
                    .importPane(.openFolderUnderLightbox)
                ) {
                    run.target.uiStore.navigateToImportCandidate(
                        ImportPaneFixture.secondKey
                    )
                }

                #expect(run.target.uiStore.lightbox == nil)
                #expect(table.selectedRowIndexes == [1])
                #expect(
                    run.calls("importCandidateLeftOut.setId").last
                        == ImportPaneFixture.secondKey.base64EncodedString()
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A folder whose import runs shows the step and no Import button")
    func showsTheStepOfAnImportThatRuns() async throws {
        var candidate = ImportPaneFixture.candidate
        candidate.head.importStatus = .importing(
            step: ImportPaneFixture.importStep
        )
        try await Self.open(
            ImportPaneFixture.handle(candidate: candidate)
        ) { run in
            let table = try ImportListFixture.table(in: run)
            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .importPane(.openImportingFolder),
                    settling: "the import's step to show",
                    until: {
                        try run.lists(
                            ImportPaneFixture.importStep.localizedText
                        )
                    }
                ) {
                    try HostedInput.click(row: 0, in: table)
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
            #expect(try run.element(named: "Import", as: .button) == nil)
        }
    }

    @Test("Clear metadata of a selection asks first, and runs once confirmed")
    func asksBeforeAnActionReplacesMetadata() async throws {
        let command = BridgeCandidateAction.clearMetadata
        let call = "importList.runSelectionAction"
        try await ImportPaneFixture.open { fake in
            ImportPaneFixture.addSecondFolder(
                to: fake,
                offeringBoth: command
            )
            fake.list.selectionAction.change { $0 = { _, _, _ in [] } }
        } _: { run in
            // The table takes a click as the key window's, and the question
            // takes the keys.
            try await run.withKeyFocus {
                try await Self.selectBoth(in: run)

                let asking = try await run.overBudget(
                    .importPane(.askToClearSelectionMetadata),
                    settling: "the question to open",
                    until: { run.window.attachedSheet != nil }
                ) {
                    try HostedInput.click(
                        try run.control("Clear metadata 2"),
                        in: run.window
                    )
                }
                let question = try #require(run.window.attachedSheet)
                #expect(
                    try run.alertWords(in: question)
                        .contains {
                            $0.contains(
                                "This replaces metadata and cover choices"
                            )
                        }
                )
                #expect(run.calls(call).isEmpty, "\(run.calls(call))")
                #expect(asking.isEmpty, "\(asking.joined(separator: "\n"))")

                let confirming = try await run.overBudget(
                    .importPane(.clearSelectionMetadata),
                    settling: "the question to close",
                    until: { run.window.attachedSheet == nil }
                ) {
                    HostedInput.press(
                        try run.button(command.label(count: 2), of: question)
                    )
                }
                #expect(run.calls(call).count == 1, "\(run.calls(call))")
                #expect(
                    confirming.isEmpty,
                    "\(confirming.joined(separator: "\n"))"
                )
            }
        }
    }

    /// Spec, *In windows with controls*: the Mac's buttons join Tab's order
    /// while macOS's Keyboard navigation setting is on, which a test can turn
    /// on only in a hosted window, so Tab's walk is checked over the text
    /// fields.
    @Test(
        "A screen reader reads the list's controls then the pane's, and Tab goes from the list's field to the pane's"
    )
    func readsAndTabsThroughTheListAndThenThePane() async throws {
        let controls = [
            "Filter",
            "Sorting, filtering and watched folders",
            "Reveal in Finder",
            "Automatic",
            "Search",
            "Metadata",
            "Import",
            "Change cover",
            "Album title",
        ]
        try await ImportPaneFixture.open { run in
            let read = try run.nodes().flatMap(run.names)
            #expect(Self.inOrder(controls, within: read), "\(read)")

            try await run.withKeyFocus {
                let filter = try run.control("Filter", as: .textField)
                try HostedInput.click(filter, in: run.window)
                try await run.settled("the filter to take the keys") {
                    run.isEditingText
                }
                var tabbed: [String] = []
                for _ in 0..<read.count
                where !tabbed.contains("Album title") {
                    try run.key(.tab)
                    try await run.settled()
                    tabbed += try run.nodes()
                        .filter { $0.focused == true }
                        .flatMap(run.names)
                }
                #expect(tabbed.contains("Album title"), "\(tabbed)")
            }
        }
    }

    /// Whether `names` has each of `expected`, in that order.
    private static func inOrder(_ expected: [String], within names: [String])
        -> Bool
    {
        var rest = names[...]
        return expected.allSatisfy { name in
            guard let index = rest.firstIndex(of: name) else { return false }
            rest = rest[(index + 1)...]
            return true
        }
    }

    /// Opens the Import screen over `handle` with no folder selected.
    static func open(
        _ handle: FakeAppHandle,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await HarnessWindow.open(handle: handle) {
            ImportListFixture.window
        } _: { run in
            run.target.uiStore.navigateToImport()
            try await run.settled()
            try await body(run)
        }
    }

    /// Command-clicks the second row to select it beside the first. The
    /// window has the key focus.
    private static func selectBoth(in run: HarnessWindow) async throws {
        let table = try ImportListFixture.table(in: run)
        try HostedInput.click(row: 1, in: table, modifiers: .command)
        try await run.settled("the two rows to be selected") {
            try run.lists("2 selected")
        }
    }
}
