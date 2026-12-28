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

/// The search form of the pane's *Find online*, what the fake's search answers
/// it with, and the releases it lists.
extension ImportPaneFixture {
    static let query = BridgeSearchQuery.general(
        artist: "Harbor Kettle",
        album: ""
    )

    /// The fake's search answers each query with the manual search fixture's
    /// sources and releases.
    static func answerSearch(_ fake: FakeImport) {
        fake.candidateSearch.answer.change { $0 = { found($0) } }
    }

    /// The fake keeps a search of `query` from before, so that a search lists
    /// its releases as it opens.
    static func keepSearch(_ fake: FakeImport) {
        fake.candidateSearch.earlier.change { $0 = found(query) }
    }

    private nonisolated static func found(_ query: BridgeSearchQuery)
        -> FakeCandidateSearch.Answer
    {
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

    /// The results' row of the pressing whose catalog number is
    /// `catalogNumber`.
    static func pressing(
        _ catalogNumber: String,
        in run: HarnessWindow
    ) throws -> AccessibilityTree.Node {
        let nodes = try run.nodes()
        return try #require(
            nodes.first { node in
                run.words(node).contains { $0.contains(catalogNumber) }
            },
            "the results list no catalog number \(catalogNumber): \(nodes.flatMap(run.words))"
        )
    }

    /// Lists the releases the fake's search answers the query with.
    static func listReleases(in run: HarnessWindow) async throws {
        try await fillSearchForm(in: run)
        try HostedInput.keyDown(.return, in: run.window)
        try await run.settled("the search to list its releases") {
            run.calls("import.startCandidateSearch").count == 1
        }
    }

    /// Clicks the results' row of the pressing whose catalog number is
    /// `catalogNumber`.
    static func pick(
        _ catalogNumber: String,
        in run: HarnessWindow
    ) throws {
        try HostedInput.click(
            try pressing(catalogNumber, in: run),
            in: run.window
        )
    }
}
