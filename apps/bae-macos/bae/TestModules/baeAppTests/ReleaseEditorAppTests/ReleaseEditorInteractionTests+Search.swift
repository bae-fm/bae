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

/// The release editor's catalog search over the fake core, which answers
/// the search in the order the test gives, so the search's work counts the
/// same on each run. Spec §3.8, the release editor's Search.
extension ReleaseEditorInteractionTests {
    @Test("Return in the search form lists the releases the catalog finds")
    func searchListsTheCatalogsReleases() async throws {
        let artist = "Harbor Kettle"
        let found = try #require(
            PreviewData.manualSearchRun.groups.first?.titles.first
        )
        try await EditorFixture.open(
            handle: EditorFixture.handle(prepare: { handle, _, _ in
                handle.fakeImport.candidateSearch.steps.change {
                    $0 = Self.settledSearch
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
            try EditorFixture.type(artist, into: field, in: run)
            // The form enables its Search once it takes the artist, so the
            // count of the search holds none of the typing's work.
            try await run.settled("the search form to take the artist") {
                try AccessibilityTree.layerNodes(in: field.window)
                    .filter {
                        $0.role == "AXButton"
                            && run.names($0).contains("Search")
                    }
                    .allSatisfy { $0.enabled }
            }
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

    /// A search that settles at once with the manual search fixture's
    /// sources and releases, for the query the form asked.
    private static let settledSearch:
        @Sendable (BridgeSearchQuery) -> [FakeCandidateSearch.Step] = { query in
            [
                FakeCandidateSearch.Step(
                    head: BridgeTypedSearchHead(
                        query: query,
                        unusableBarcode: nil,
                        status: .found
                    ),
                    sources: PreviewData.manualSearchRun.sources,
                    groups: PreviewData.manualSearchRun.groups
                )
            ]
        }
}
