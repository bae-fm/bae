import AppKit
import BaeKit
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The release editor's Identify controls over the fake core. Spec §3.8,
/// Identify.
extension ReleaseEditorInteractionTests {
    @Test("Automatic asks core to identify the release and opens the search")
    func identifiesAutomatically() async throws {
        try await EditorFixture.open(handle: EditorFixture.handle()) { run in
            try await EditorFixture.openEditor(in: run)
            let automatic = try await run.layerControl(
                named: "Automatic",
                "the editor's Automatic"
            )
            let over = try await run.overBudget(
                .releaseEditor(.identifyReleaseAutomatically),
                settling: "the search to open and core to be asked",
                until: {
                    let words = try run.layerWords(in: automatic.window)
                    return run.calls("import.autoIdentifyRelease").count == 1
                        && words.contains("Back")
                }
            ) {
                try run.press(automatic)
            }
            #expect(
                run.calls("import.autoIdentifyRelease")
                    == [EditorFixture.album.release.id]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Back closes the search and shows the release summary again")
    func leavesTheSearch() async throws {
        try await EditorFixture.open(handle: EditorFixture.handle()) { run in
            try await EditorFixture.openEditor(in: run)
            let search = try await run.layerControl(
                named: "Search",
                "the editor's Search"
            )
            try run.press(search)
            let back = try await run.layerControl(
                named: "Back",
                "the search's Back"
            )
            let over = try await run.overBudget(
                .releaseEditor(.leaveReleaseSearch),
                settling: "the search to close",
                until: {
                    !(try run.layerWords(in: back.window)).contains("Back")
                }
            ) {
                try run.press(back)
            }
            let words = try run.layerWords(in: back.window)
            #expect(words.contains("Album title"))
            #expect(run.calls("releaseEdit.withField").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Picking a pressing applies its release to the form")
    func picksAPressing() async throws {
        let found = try #require(
            PreviewData.manualSearchRun.groups.first?.titles.first
        )
        try await EditorFixture.open(
            handle: EditorFixture.handle(prepare: { handle, _, _ in
                handle.fakeImport.candidateSearch.answer.change {
                    $0 = Self.pickableSearch
                }
            })
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let search = try await run.layerControl(
                named: "Search",
                "the editor's Search"
            )
            try run.press(search)
            let field = try await run.layerElement("Artist")
            try await run.focus(field.window)
            try EditorFixture.type("Harbor Kettle", into: field, in: run)
            try await run.settled("the search form to take the artist") {
                try AccessibilityTree.layerNodes(in: field.window)
                    .filter {
                        $0.role == "AXButton"
                            && run.names($0).contains("Search")
                    }
                    .allSatisfy { $0.enabled }
            }
            try HostedInput.keyDown(.return, in: field.window)
            try await run.settled("the search to list \(found)") {
                try run.layerWords(in: field.window)
                    .contains { $0.contains(found) }
            }
            let words = try run.layerWords(in: field.window)
            let cell = try #require(
                words.first { $0.contains("6006-2") },
                "the results list no catalog number: \(words)"
            )
            let pressing = try await run.layerElement(cell)
            let over = try await run.overBudget(
                .releaseEditor(.pickReleasePressing),
                settling: "the form to show the picked release",
                until: {
                    try hasField(
                        named: "Album title",
                        value: EditorFixture.pickedTitle,
                        in: field.window,
                        run: run
                    )
                }
            ) {
                try run.press(pressing)
            }
            #expect(run.calls("applyReleaseEditCatalog").count == 1)
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// A search that settles at once with the manual search fixture.
    private static let pickableSearch:
        @Sendable (BridgeSearchQuery) -> FakeCandidateSearch.Answer = { query in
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
