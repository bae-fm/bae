import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The lookups the person makes in a Found folder's import pane, over the
/// fake core. Spec §3.5, §3.6 and §3.8, Identify.
@MainActor
@Suite("Lookups in an import folder's pane")
struct ImportPaneLookupTests {
    @Test("Automatic asks core to identify the folder and opens its results")
    func identifiesAutomatically() async throws {
        try await ImportPaneFixture.open { run in
            let automatic = try run.control("Automatic")
            let over = try await run.overBudget(
                .importPane(.identifyAutomatically),
                settling: "core to be asked and the results to open",
                until: {
                    run.calls("import.identifyAutomatically").count == 1
                        && run.calls("import.subscribeCandidateRuntime")
                            .count == 1
                }
            ) {
                try HostedInput.click(automatic, in: run.window)
            }
            #expect(
                run.calls("import.identifyAutomatically")
                    == [ImportPaneFixture.encodedKey]
            )
            #expect(try run.element(named: "Back", as: .button) != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Return in the search form lists the releases the catalogs find")
    func searchListsTheCatalogsReleases() async throws {
        let found = try #require(
            PreviewData.manualSearchRun.groups.first?.titles.first
        )
        try await ImportPaneFixture.open(prepare: Self.answerSearch) { run in
            try await run.withKeyFocus {
                try await Self.fillSearchForm(in: run)
                let over = try await run.overBudget(
                    .importPane(.searchCatalog),
                    settling: "the search to list \(found)",
                    until: {
                        run.calls("import.startCandidateSearch").count == 1
                    }
                ) {
                    try HostedInput.keyDown(.return, in: run.window)
                }
                #expect(
                    run.calls("import.startCandidateSearch") == [
                        "\(ImportPaneFixture.encodedKey), \(Self.query)"
                    ]
                )
                #expect(
                    try run.windowWords().contains { $0.contains(found) }
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A pressing in the results applies its release to the draft")
    func picksAPressing() async throws {
        let picked = "Album Title One"
        try await ImportPaneFixture.open { fake in
            Self.answerSearch(fake)
            fake.candidates.write.change {
                $0 = { command, candidate in
                    guard case .selectRelease = command else {
                        throw Self.unexpected(command)
                    }
                    var after = candidate
                    after.summary?.metadataDraft.albumTitle = picked
                    return after
                }
            }
        } _: { run in
            try await run.withKeyFocus {
                try await Self.fillSearchForm(in: run)
                try HostedInput.keyDown(.return, in: run.window)
                try await run.settled("the search to list its releases") {
                    run.calls("import.startCandidateSearch").count == 1
                }
                let pressing = try Self.pressing(in: run)
                let over = try await run.overBudget(
                    .importPane(.pickPressing),
                    settling: "the pane to show the picked release",
                    until: {
                        run.calls("import.selectCandidateRelease").count == 1
                    }
                ) {
                    try HostedInput.click(pressing, in: run.window)
                }
                #expect(run.calls("import.catalogApply").count == 1)
                #expect(
                    run.calls("import.selectCandidateRelease").first?
                        .hasPrefix(ImportPaneFixture.encodedKey) == true
                )
                #expect(try Self.field("Album title", shows: picked, in: run))
                #expect(
                    try run.element(named: "Back", as: .button) == nil,
                    "the pane leaves the results for the draft"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Return commits the typed album title to the draft")
    func commitsAlbumTitle() async throws {
        let typed = "Edited Album Title"
        try await ImportPaneFixture.open { fake in
            fake.candidates.write.change {
                $0 = { command, candidate in
                    guard case .setEditField(.albumTitle, let value) = command
                    else { throw Self.unexpected(command) }
                    var after = candidate
                    after.summary?.metadataDraft.albumTitle = value
                    return after
                }
            }
        } _: { run in
            try await run.withKeyFocus {
                try await Self.typeAlbumTitle(typed, in: run)
                let over = try await run.overBudget(
                    .importPane(.editAlbumTitle),
                    settling: "the draft to take the title",
                    until: {
                        run.calls("import.setCandidateEditField").count == 1
                    }
                ) {
                    try HostedInput.keyDown(.return, in: run.window)
                }
                #expect(
                    run.calls("import.setCandidateEditField") == [
                        "\(ImportPaneFixture.encodedKey), albumTitle, \(typed)"
                    ]
                )
                #expect(try Self.field("Album title", shows: typed, in: run))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Import starts the import, and the pane shows its progress")
    func startsImport() async throws {
        let step = BridgeImportStep.preparing(step: .validatingSourceFiles)
        try await ImportPaneFixture.open { fake in
            fake.candidates.write.change {
                $0 = { command, candidate in
                    guard command == .startImport else {
                        throw Self.unexpected(command)
                    }
                    var after = candidate
                    after.head.importStatus = .importing(step: step)
                    return after
                }
            }
        } _: { run in
            let start = try run.control("Import")
            let over = try await run.overBudget(
                .importPane(.startImport),
                settling: "the pane to show the import's progress",
                until: { run.calls("import.startImport").count == 1 }
            ) {
                try HostedInput.click(start, in: run.window)
            }
            #expect(
                run.calls("import.startImport")
                    == [ImportPaneFixture.encodedKey]
            )
            #expect(try run.lists(step.localizedText))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    // MARK: - The search form

    static let query = BridgeSearchQuery.general(
        artist: "Harbor Kettle",
        album: ""
    )

    /// The fake's search answers each query with the manual search fixture's
    /// sources and releases.
    static func answerSearch(_ fake: FakeImport) {
        fake.candidateSearch.answer.change {
            $0 = { query in
                FakeCandidateSearch.Answer(
                    head: BridgeTypedSearchHead(
                        query: query,
                        unusableBarcode: nil,
                        status: .found
                    ),
                    sources: PreviewData.manualSearchRun.sources,
                    groups: PreviewData.manualSearchRun.groups
                )
            }
        }
    }

    /// Opens Search, types the query's artist and waits until the form
    /// enables its Search, in the case's key focus scope.
    static func fillSearchForm(in run: HarnessWindow) async throws {
        try run.press("Search")
        try await run.settled("the search form to open") {
            run.calls("import.subscribeCandidateSearchHead").count == 1
        }
        // Search opens the form and starts nothing.
        try #require(run.calls("import.identifyAutomatically").isEmpty)
        try #require(run.calls("import.startCandidateSearch").isEmpty)
        let field = try run.control("Artist", as: .textField)
        try HostedInput.click(field, in: run.window)
        try await run.settled("the artist field to take the keys") {
            run.isEditingText
        }
        guard case .general(let artist, _) = query else { return }
        try HostedInput.type(artist, in: run.window)
        try await run.settled("the search form to take the artist")
        try #require(
            try run.elements(of: .button)
                .contains { run.names($0).contains("Search") && $0.enabled }
        )
    }

    /// Whether the window's field named `name` shows `value`.
    static func field(
        _ name: String,
        shows value: String,
        in run: HarnessWindow
    ) throws -> Bool {
        try AccessibilityTree.layerNodes(in: run.window)
            .contains { node in
                guard case .text(let text) = node.value else { return false }
                return run.names(node).contains(name) && text == value
            }
    }

    /// Presses *OK* in the window's alert and waits for it to close.
    static func dismissAlert(in run: HarnessWindow) async throws {
        let alert = try #require(run.window.attachedSheet)
        HostedInput.press(try run.button("OK", of: alert))
        try await run.settled("the alert to close") {
            run.window.attachedSheet == nil
        }
    }

    /// The results' row of the pressing whose catalog number is 6006-2.
    static func pressing(in run: HarnessWindow) throws
        -> AccessibilityTree.Node
    {
        let nodes = try run.nodes()
        return try #require(
            nodes.first { node in
                run.words(node).contains { $0.contains("6006-2") }
            },
            "the results list no catalog number 6006-2: \(nodes.flatMap(run.words))"
        )
    }

    nonisolated static func unexpected(
        _ command: FakeImportCandidates.Command
    ) -> BridgeError {
        .Diagnostic(
            category: .internal,
            detail: "Unexpected pane command: \(command)"
        )
    }
}

/// Typing over the pane's fields.
extension ImportPaneLookupTests {
    /// Types `title` over the album title, whose field keeps the focus. The
    /// window has the key focus.
    static func typeAlbumTitle(
        _ title: String,
        in run: HarnessWindow
    ) async throws {
        try await type(
            title,
            into: try run.control("Album title", as: .textField),
            named: "Album title",
            in: run
        )
    }

    /// Types `text` over all of `field`, named `name`, which keeps the focus.
    /// The window has the key focus.
    static func type(
        _ text: String,
        into field: AccessibilityTree.Node,
        named name: String,
        in run: HarnessWindow
    ) async throws {
        try HostedInput.click(field, in: run.window)
        try await run.settled("the \(name) field to take the keys") {
            run.isEditingText
        }
        let editor = try #require(run.window.firstResponder as? NSTextView)
        editor.selectAll(nil)
        try HostedInput.type(text, in: run.window)
        try await run.settled()
    }
}
