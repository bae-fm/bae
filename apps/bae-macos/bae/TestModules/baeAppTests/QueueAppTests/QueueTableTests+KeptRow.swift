import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import PlaybackPanes
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The row that the table keeps in place while a move is out.
extension QueueTableTests {
    @MainActor
    @Test("a placeholder on top keeps its place as a row is dropped under it")
    func aPlaceholderOnTopKeepsItsPlaceAsARowIsDroppedUnderIt() async throws {
        let named = CallLog<QueueTopTrack>()
        try await Self.dropUnderAPlaceholder(keep: named.record) {
            _,
            _,
            calls in
            let placeholder = DrawnListPlace(row: 40, movedSince: 0)
            #expect(named.all.last == .onScreen(placeholder, kept: true))
            try await calls.releaseWrites()
        }
    }

    @MainActor
    @Test("a refused drop under a placeholder leaves the rows in place")
    func aRefusedDropUnderAPlaceholderLeavesTheRowsInPlace() async throws {
        try await Self.dropUnderAPlaceholder { table, host, calls in
            try await calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)

            #expect(
                try Self.placedEntries(of: table).first
                    == PlacedEntry(id: "entry-41", top: QueueRowMetrics.height)
            )
        }
    }

    /// The heading of what's playing from is above its first track.
    @MainActor
    @Test("a refused drop above the first upcoming track leaves it in place")
    func aRefusedDropAboveTheFirstUpcomingTrackLeavesItInPlace() async throws {
        let calls = Calls()
        let manual = Lane(Self.numberedEntries(1, prefix: "u"))
        let context = Lane(Self.numberedEntries(60))
        try await Self.withLaneTable(
            manual: manual,
            context: context,
            calls: calls
        ) { table, host, _ in
            // Two headings and the Up Next entry are above the first one.
            try Self.scroll(table, toRow: 3, offset: 0)
            try await SnapshotTestSupport.settle(host)
            let payload = try #require(
                try Self.startDrag(of: table, row: 6)
            )
            Self.drop(payload, on: table, at: table.rect(ofRow: 3).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            try await SnapshotTestSupport.settle(host)
            let under = PlacedEntry(id: "entry-0", top: QueueRowMetrics.height)
            #expect(try Self.placedEntries(of: table).contains(under))

            try await calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)

            // The Up Next entry can show above the heading by now.
            #expect(try Self.placedEntries(of: table).contains(under))
        }
    }

    /// Scrolls what's playing from until a placeholder is on top with entries
    /// under it, drops the fourth entry under it between the placeholder and
    /// the entry under that with the move's write held, and runs `body`.
    @MainActor
    private static func dropUnderAPlaceholder(
        keep: @escaping @MainActor (QueueTopTrack) -> Void = { _ in },
        _ body:
            @MainActor (
                QueueNSTableView, HostedView<AnyView>, Calls
            ) async throws -> Void
    ) async throws {
        let calls = Calls()
        let context = Lane(numberedEntries(60))
        context.unread = [40]
        try await withLaneTable(
            manual: Lane([]),
            context: context,
            calls: calls,
            keep: keep
        ) { table, host, _ in
            // A heading and the entries: the place 40 is table row 41.
            try scroll(table, toRow: 41, offset: 0)
            try await SnapshotTestSupport.settle(host)
            let payload = try #require(try startDrag(of: table, row: 45))
            drop(payload, on: table, at: table.rect(ofRow: 42).minY + 2)
            try await Wait.until { !calls.reorders.all.isEmpty }
            try await SnapshotTestSupport.settle(host)

            try await body(table, host, calls)
        }
    }
}
