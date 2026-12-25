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
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The release editor's catalog search over the fake core, which answers
/// the search with the results the test gives, so the search's work counts the
/// same on each run. Spec §3.8, the release editor's Search.
extension ReleaseEditorPressingInteractionTests {
    @Test("Return in the search form lists the releases the catalog finds")
    func searchListsTheCatalogsReleases() async throws {
        let artist = "Harbor Kettle"
        let found = try #require(
            PreviewData.manualSearchRun.groups.first?.titles.first
        )
        try await EditorFixture.open(
            handle: EditorFixture.handle(prepare: { handle, _, _ in
                handle.fakeImport.candidateSearch.answer.change {
                    $0 = Self.settledSearch
                }
            })
        ) { run in
            try await EditorFixture.openEditor(in: run)
            // The form takes the artist before the count starts, so the
            // count of the search holds none of the typing's work.
            let field = try await Self.filledSearchForm(artist, in: run)
            let over = try await run.overBudget(
                .releaseEditor(.searchCatalog),
                settling: "the search to list \(found)",
                until: {
                    try run.layerWords(in: field.window)
                        .contains { $0.contains(found) }
                }
            ) {
                try HostedInput.keyDown(.return, in: field.window)
            }
            #expect(
                run.calls("import.startCandidateSearch").count == 1,
                "Return starts one search"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Opens the editor's Search and types `artist` into its form, and
    /// returns the Artist field once the form's Search takes it.
    static func filledSearchForm(_ artist: String, in run: HarnessWindow)
        async throws -> LayerControl
    {
        let search = try await run.layerControl(
            named: "Search",
            "the editor's Search"
        )
        try run.press(search)
        let field = try await run.layerElement("Artist")
        try await run.focus(field.window)
        try EditorFixture.type(artist, into: field, in: run)
        try await run.settled("the search form to take the artist") {
            try AccessibilityTree.layerNodes(in: field.window)
                .filter {
                    $0.role == "AXButton" && run.names($0).contains("Search")
                }
                .allSatisfy { $0.enabled }
        }
        return field
    }

    /// Searches the catalog from the editor, over a fake core whose search
    /// answers with `settledSearch`, and returns the listed pressing with the
    /// catalog number 6006-2.
    static func searchedPressing(in run: HarnessWindow) async throws
        -> LayerControl
    {
        let found = try #require(
            PreviewData.manualSearchRun.groups.first?.titles.first
        )
        let field = try await filledSearchForm("Harbor Kettle", in: run)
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
        return try await run.layerElement(cell)
    }

    /// A search that settles at once with the manual search fixture's
    /// sources and releases, for the query the form asked.
    static let settledSearch:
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
