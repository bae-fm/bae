import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A catalog still answering a typed search can take a while, so its line
/// spins, and says it is searching it; the words are the
/// `import-search-searching` shot's.
@MainActor
@Suite("Find online searching line")
struct FindOnlineSearchingTests {
    @Test("a catalog still searching spins on its line, and only then")
    func searchingCatalogSpins() async throws {
        #expect(try await spinners(PreviewData.searchRunInFlight) == 1)
        #expect(try await spinners(PreviewData.manualSearchRun) == 0)
    }

    /// A catalog that failed a search says why in the help tag of its name.
    @Test
    func aFailedCatalogDescribesWhy() async throws {
        let failed = search(
            status: .noMatches,
            sources: [
                BridgeSourceSearchEntry(
                    source: .musicBrainz,
                    state: .failed(failure: .network)
                )
            ]
        )
        try await withResults(failed) { window, _ in
            let help = try AccessibilityTree.helpTag(
                of: window,
                role: kAXStaticTextRole,
                saying: "MusicBrainz",
                subject: "the results"
            )
            #expect(help == "Could not reach the metadata provider")
        }
    }

    /// The results stand a group's gap under the form, and a catalog still
    /// searching a group's gap under the results.
    @Test
    func resultsAndTheirSourceLineAreAGroupApart() async throws {
        let searching = BridgeSourceSearchEntry(
            source: .musicBrainz,
            state: .searching
        )
        try await withResults(
            search(status: .searching, sources: [searching])
        ) { window, _ in
            let line = try sourceLine(window)
            let list = try #require(
                try nodes(window)
                    .first {
                        $0.role == NSAccessibility.Role.scrollArea.rawValue
                    }
            )
            #expect(line.minY - list.frame.minY == ThemeSpace.group)
        }
        try await withResults(
            search(
                status: .searching,
                sources: [searching],
                groups: PreviewData.searchRunInFlight.groups
            )
        ) { window, _ in
            let line = try sourceLine(window)
            // The results end with the Discogs data notice.
            let notice = try #require(
                try nodes(window)
                    .last {
                        $0.role == NSAccessibility.Role.link.rawValue
                            && $0.names.contains(bridgeDiscogsDataNotice())
                    }
            )
            #expect(line.minY - notice.frame.maxY == ThemeSpace.group)
        }
    }

    private func search(
        status: BridgeSearchStatus,
        sources: [BridgeSourceSearchEntry],
        groups: [BridgeReleaseGroup] = []
    ) -> TypedSearch {
        TypedSearch(
            head: BridgeTypedSearchHead(
                query: .general(artist: "Mara Quill", album: "Low Tide Hours"),
                unusableBarcode: nil,
                status: status
            ),
            sources: sources,
            groups: groups
        )
    }

    private func nodes(_ window: NSWindow) throws -> [AccessibilityTree.Node] {
        try AccessibilityTree.read(of: window, subject: "the results").nodes
    }

    private func sourceLine(_ window: NSWindow) throws -> CGRect {
        let text = try #require(
            try nodes(window)
                .first { $0.textWords == "Searching MusicBrainz…" }
        )
        return try #require(text.wordsBox)
    }

    private func spinners(_ search: TypedSearch) async throws -> Int {
        try await withResults(search) { _, host in
            SnapshotTestSupport.descendants(of: host)
                .filter { $0 is NSProgressIndicator }
                .count
        }
    }

    /// `search`'s results hosted and settled, for the length of `body`.
    private func withResults<Value>(
        _ search: TypedSearch,
        _ body: (NSWindow, NSView) throws -> Value
    ) async throws -> Value {
        let size = NSSize(width: 660, height: 460)
        return try await AppHostedWindow.with(
            FindOnlineSearchResults(
                search: search,
                isImporting: false,
                loadingPick: nil,
                onRetry: {},
                onSelect: { _ in }
            )
            .frame(width: size.width, height: size.height),
            in: .mainWindow,
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            return try body(window, host)
        }
    }
}
