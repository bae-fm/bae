import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The pick list's found rows (spec §2.3, *Long lists*): a long search builds
/// the rows near its view, and a row that arrives above them leaves them where
/// they were.
@MainActor
@Suite("Pick list")
struct MacPickListTests {
    private static let size = NSSize(width: 360, height: 480)
    private static let rowHeight: CGFloat = 40
    /// The rows that fit in the 280 points the found rows draw before they
    /// scroll.
    private static let rowsInView = 7

    /// What the found rows drew.
    @MainActor
    final class Drawn {
        /// The rows built since the last clear, by number.
        var built: Set<Int> = []
        /// Where each row's top stands in the window.
        var tops: [Int: CGFloat] = [:]
    }

    private struct FoundRow: View {
        let number: Int
        let drawn: Drawn

        var body: some View {
            drawn.built.insert(number)
            return Text(verbatim: "Result \(number)")
                .frame(maxWidth: .infinity)
                .frame(height: MacPickListTests.rowHeight)
                .onGeometryChange(for: CGFloat.self) {
                    $0.frame(in: .global).minY
                } action: {
                    drawn.tops[number] = $0
                }
        }
    }

    private func pickList(_ rows: [Int], drawn: Drawn) -> some View {
        MacPickList(
            query: .constant(""),
            placeholder: "Find a thing, or type a new name",
            fieldLabel: "Thing",
            note: nil,
            add: nil,
            onAdd: {}
        ) {
        } suggested: {
        } found: {
            ForEach(rows, id: \.self) { number in
                FoundRow(number: number, drawn: drawn)
            }
        }
        .frame(
            width: Self.size.width,
            height: Self.size.height,
            alignment: .top
        )
    }

    /// Scroll the found rows to `offset`.
    private func scroll(_ host: NSView, to offset: CGFloat) async throws {
        let scroll = try #require(
            host.firstDescendant(ofType: NSScrollView.self)
        )
        scroll.contentView.scroll(to: NSPoint(x: 0, y: offset))
        scroll.reflectScrolledClipView(scroll.contentView)
        try await SnapshotTestSupport.settle(host)
    }

    @Test("a long result list builds only the rows near its view")
    func longResultListBuildsOnlyTheRowsNearView() async throws {
        let drawn = Drawn()
        try await SnapshotTestSupport.withHostedWindow(
            pickList(Array(0..<200), drawn: drawn),
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let found = try #require(
                host.firstDescendant(ofType: NSScrollView.self)
            )
            #expect(found.frame.height == 280)
            var farthest = try #require(drawn.built.max())
            #expect(
                farthest <= Self.rowsInView * 2,
                "built row \(farthest) of 200"
            )
            drawn.built = []
            // Row 50 comes to the top.
            try await scroll(host, to: 50 * Self.rowHeight)
            #expect(drawn.built.contains(50))
            farthest = try #require(drawn.built.max())
            #expect(
                farthest <= 50 + Self.rowsInView * 2,
                "built row \(farthest) of 200"
            )
        }
    }

    @Test("a row added above keeps the rows in view still")
    func aRowAddedAboveKeepsTheRowsInViewStill() async throws {
        let drawn = Drawn()
        try await SnapshotTestSupport.withHostedWindow(
            pickList(Array(0..<200), drawn: drawn),
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            // Halfway down row 7, so row 8 is the first whole one.
            try await scroll(host, to: 7.5 * Self.rowHeight)
            let before = try #require(drawn.tops[8])
            host.rootView.content = pickList(
                [200] + Array(0..<200),
                drawn: drawn
            )
            try await SnapshotTestSupport.settle(host)
            #expect(drawn.tops[8] == before)
        }
    }

    fileprivate static func person(_ number: Int) -> BridgeArtistSearchResult {
        BridgeArtistSearchResult(
            artist: BridgeExistingPerson(
                personId: "person-\(number)",
                name: "Person \(number)",
                sortName: nil,
                musicbrainzArtistId: nil,
                discogsArtistId: nil
            ),
            image: nil,
            matchedOtherName: nil,
            says: nil
        )
    }

    /// The top of the row named `name` in the window, or nil while no row
    /// has that name.
    private func top(of name: String, in window: NSWindow) throws -> CGFloat? {
        try AccessibilityTree.read(of: window, subject: "the picker").nodes
            .first { $0.controlName == name }
            .map { $0.center(in: window).y }
    }

    /// A search's list that answers the people a test sends it.
    private struct AnsweringSearch {
        let rows = Feed<ListViewDelivery<BridgeArtistSearchResult>>()
        let counts = Feed<LibraryListCount>()

        var queries: BridgeListQueries<BridgeArtistSearchResult> {
            BridgeListQueries(
                view: { [rows] _, _ in
                    ListViewQuery(
                        setVisible: { _, _ in },
                        values: PulledValues(read: {
                            ListViewAnswer(window: try await rows.next())
                        })
                    )
                },
                count: { [counts] in
                    PulledValues(read: { try await counts.next() })
                }
            )
        }

        @MainActor
        func answer(_ numbers: [Int]) {
            rows.emit(
                ListViewDelivery(
                    start: 0,
                    rows: numbers.map(MacPickListTests.person)
                )
            )
            counts.emit(
                LibraryListCount(
                    rows: UInt64(numbers.count),
                    items: UInt64(numbers.count),
                    extra: .library(.none)
                )
            )
        }
    }

    @Test("a person who arrives above the picker's rows leaves them still")
    func aPersonWhoArrivesAboveLeavesThePickersRowsStill() async throws {
        let search = AnsweringSearch()
        let queries = search.queries
        let clock = ManualClock()
        let picker = MacPeoplePicker(
            field: nil,
            artistSearch: { _ in queries },
            query: "Person",
            onChange: { _ in },
            onClose: {}
        )
        .environment(\.debounceClock, DebounceClock(clock))
        .environment(
            PersonSources(catalogPeople: { _ in .fixed(.searching) })
        )
        .environment(ImageStore(fetchLibraryImageBytes: { _, _ in nil }))
        .frame(
            width: Self.size.width,
            height: Self.size.height,
            alignment: .top
        )
        try await SnapshotTestSupport.withHostedWindow(
            picker,
            size: Self.size
        ) { window, host in
            // The search's pause and the catalogs', which the loading row
            // stands for.
            await clock.untilSleeps(begun: 2)
            clock.advance(by: .milliseconds(500))
            search.answer(Array(0..<200))
            try await Wait.untilLaidOut(host) {
                try top(of: "Person 0", in: window) != nil
            }
            try await SnapshotTestSupport.settle(host)
            let scroll = try #require(
                host.firstDescendant(ofType: NSScrollView.self)
            )
            // The library's people arrived above the catalogs' loading row,
            // and the list still shows the first of them.
            #expect(scroll.contentView.bounds.origin.y == 0)
            scroll.contentView.scroll(to: NSPoint(x: 0, y: 300))
            scroll.reflectScrolledClipView(scroll.contentView)
            try await SnapshotTestSupport.settle(host)
            let before = try #require(try top(of: "Person 8", in: window))
            search.answer([200] + Array(0..<200))
            try await SnapshotTestSupport.settle(host)
            #expect(try top(of: "Person 8", in: window) == before)
        }
    }
}
