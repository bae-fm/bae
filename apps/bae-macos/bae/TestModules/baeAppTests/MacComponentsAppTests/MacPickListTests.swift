import AppKit
import SwiftUI
import Testing

@testable import MacComponents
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
}
