import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI
import Testing

@testable import LibraryBrowse
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// A browse list keeps the row on top of it where it is when rows come or go
/// above the rows on screen, though its count and its rows answer in either
/// order. Another order's list follows no row.
///
/// Spec, §9.2, *Long lists*.
@MainActor
@Suite("Browse list top row")
struct BrowseListTopRowTests {
    private static let size = NSSize(width: 360, height: 400)
    private static let rowHeight: CGFloat = 30
    /// The offset halfway down row 16.
    private static let midList: CGFloat = 16.5 * rowHeight
    /// The offset at the end of 200 rows.
    private static let end = 200 * rowHeight - size.height

    private static let ids = (0..<200).map { "row-\($0)" }

    @Test("a row that arrives above the screen leaves the top row in place")
    func aRowThatArrivesAboveLeavesTheTopRowInPlace() async throws {
        try await scrolled(to: Self.midList) { screen in
            screen.rows.deliver(["added"] + Self.ids)
            screen.rows.count(201)
            try await screen.stands(at: Self.midList + Self.rowHeight)
        }
    }

    @Test(
        "at the list's top, a row that arrives above the first leaves the rows on screen"
    )
    func atTheTopARowThatArrivesAboveLeavesTheTopRowInPlace() async throws {
        try await scrolled(to: 0) { screen in
            screen.rows.deliver(["added"] + Self.ids)
            screen.rows.count(201)
            try await screen.stands(at: Self.rowHeight)
        }
    }

    @Test("a row that leaves above the screen leaves the top row in place")
    func aRowThatLeavesAboveLeavesTheTopRowInPlace() async throws {
        try await scrolled(to: Self.midList) { screen in
            screen.rows.deliver(Self.ids.filter { $0 != "row-3" })
            screen.rows.count(199)
            try await screen.stands(at: Self.midList - Self.rowHeight)
        }
    }

    /// The row on top is then too far up for the scroll view to build it at the
    /// offset it had.
    @Test(
        "rows that leave above with the row that the top edge cuts leave the top row in place"
    )
    func rowsThatLeaveWithTheCutRowLeaveTheTopRowInPlace() async throws {
        try await scrolled(to: 100.5 * Self.rowHeight) { screen in
            let left = 41...100
            screen.rows.deliver(
                Self.ids.enumerated().filter { !left.contains($0.offset) }
                    .map(\.element)
            )
            screen.rows.count(Self.ids.count - left.count)
            try await screen.stands(at: 40.5 * Self.rowHeight)
        }
    }

    @Test("at the list's end, rows that answer before their count stay")
    func atTheEndRowsBeforeTheirCountKeepTheTopRow() async throws {
        try await scrolled(to: Self.end) { screen in
            screen.rows.deliver(["added"] + Self.ids)
            try await screen.stands(at: Self.end + Self.rowHeight)
            screen.rows.count(201)
            try await screen.stands(at: Self.end + Self.rowHeight)
        }
    }

    @Test("at the list's end, a count that answers before its rows stays")
    func atTheEndACountBeforeItsRowsKeepsTheTopRow() async throws {
        try await scrolled(to: Self.end) { screen in
            screen.rows.count(199)
            try await screen.stands(at: Self.end)
            screen.rows.deliver(Self.ids.filter { $0 != "row-3" })
            try await screen.stands(at: Self.end - Self.rowHeight)
        }
    }

    @Test("a sync that adds five screens above leaves the top row in place")
    func aSyncThatAddsFiveScreensAboveLeavesTheTopRowInPlace() async throws {
        try await scrolled(to: Self.midList) { screen in
            let reports = screen.rows.reports
            let made = reports.value.count
            let before = try #require(reports.value.last)
            let shown = before.positions.count
            let added = 5 * shown
            let ids = (0..<added).map { "added-\($0)" } + Self.ids
            // Core's window starts a screen above the top row where it now is.
            let start = before.positions.lowerBound + added - shown

            screen.rows.deliver(
                ids,
                window: start..<(start + 3 * shown),
                topRowMovedBy: added
            )
            screen.rows.count(ids.count)

            try await screen.stands(
                at: Self.midList + CGFloat(added) * Self.rowHeight
            )
            // Each report since names the rows where they are now, so none
            // moves core's window back.
            let moved = BridgeRowsOnScreen(
                first: before.first + UInt64(added),
                last: before.last + UInt64(added),
                keepsTopRow: true
            )
            let since = reports.value.dropFirst(made)
            #expect(!since.isEmpty)
            #expect(since.allSatisfy { $0 == moved }, "\(since)")
        }
    }

    @Test(
        "rows that arrive above while the person scrolls leave the scroll going",
        arguments: HostedScroll.Kind.allCases,
        [1, 100]
    )
    func rowsThatArriveAboveLeaveAScrollGoing(
        _ kind: HostedScroll.Kind,
        added: Int
    ) async throws {
        try await scrolled(to: Self.midList) { screen in
            let document = try #require(screen.scroll.documentView)
            let height = document.frame.height
            let scroll = try HostedScroll(kind, in: screen.scroll)
            for _ in 0..<3 { try await scroll.goOn() }

            let ids = (0..<added).map { "added-\($0)" } + Self.ids
            screen.rows.deliver(
                ids,
                window: ids.indices,
                topRowMovedBy: added
            )
            screen.rows.count(ids.count)
            try await screen.rows.taken()
            for _ in 0..<9 { try await scroll.goOn() }
            try scroll.end()

            let grown = CGFloat(added) * Self.rowHeight
            #expect(document.frame.height == height + grown)
            #expect(scroll.frames.allSatisfy(scroll.moves), "\(scroll.frames)")
        }
    }

    @Test(
        "a step of a scroll between the rows' update and its frame is not lost"
    )
    func aStepBeforeTheFrameOfTheUpdateIsNotLost() async throws {
        try await scrolled(to: Self.midList) { screen in
            let clip = screen.scroll.contentView
            let document = try #require(screen.scroll.documentView)
            let height = document.frame.height
            var stepped = false
            // The last observer before the one of `BeforeCommit`.
            let observer = CFRunLoopObserverCreateWithHandler(
                nil,
                CFRunLoopActivity.beforeWaiting.rawValue,
                true,
                1_999_998
            ) { _, _ in
                MainActor.assumeIsolated {
                    guard !stepped, document.frame.height > height else {
                        return
                    }
                    stepped = true
                    let y = clip.bounds.origin.y + HostedScroll.step
                    clip.scroll(to: NSPoint(x: 0, y: y))
                }
            }
            CFRunLoopAddObserver(CFRunLoopGetMain(), observer, .commonModes)
            defer { CFRunLoopObserverInvalidate(observer) }

            screen.rows.deliver(["added"] + Self.ids)
            screen.rows.count(201)
            try await screen.stands(
                at: Self.midList + Self.rowHeight + HostedScroll.step
            )
            #expect(stepped)
        }
    }

    @Test("a second sync before the stack settles leaves the top row in place")
    func aSecondSyncBeforeTheStackSettlesKeepsTheTopRow() async throws {
        let rows = ChangingList.albums(Self.ids)
        await rows.load()
        rows.list.fit(height: Self.size.height, rowHeight: Self.rowHeight)
        rows.list.keepsTopRow = true
        rows.list.changeHolds(taking: Set(16..<31), releasing: [])
        let made = rows.reports.value.count

        // A sync adds 75 rows above, and the stack starts to build the rows
        // where the top row now is before it lets the old ones go.
        var ids = (0..<75).map { "added-\($0)" } + Self.ids
        rows.deliver(ids, window: 76..<121, topRowMovedBy: 75)
        try await rows.taken()
        rows.list.changeHolds(taking: [91, 92], releasing: [])
        // A second sync changes a row below the screen.
        ids[120] = "changed"
        rows.deliver(ids, window: 76..<121)
        try await rows.taken()
        rows.list.changeHolds(taking: [93], releasing: [16])

        let moved = BridgeRowsOnScreen(first: 91, last: 105, keepsTopRow: true)
        let since = rows.reports.value.dropFirst(made)
        #expect(!since.isEmpty)
        #expect(since.allSatisfy { $0 == moved }, "\(since)")
        rows.list.cancel()
    }

    @Test("another order's list keeps the scroll offset and follows no row")
    func aReversedSortDoesNotFollowTheTopRow() async throws {
        let first = ChangingList.albums(Self.ids)
        let reversed = ChangingList.albums(Self.ids.reversed())
        await first.load()
        await reversed.load()
        try await SnapshotTestSupport.withHostedWindow(
            browse(first.list),
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let scroll = try await scroll(host, to: Self.midList)
            host.rootView.content = browse(reversed.list)
            try await SnapshotTestSupport.settle(host)
            #expect(scroll.contentView.bounds.origin.y == Self.midList)
        }
        first.list.cancel()
        reversed.list.cancel()
    }

    private func browse(_ list: PaginatedList<BridgeAlbum>) -> some View {
        BrowseList(list: list) { index in
            Text(verbatim: list.row(at: index)?.title ?? "")
                .frame(height: Self.rowHeight)
        }
        .environment(BugReports.recording())
        .frame(width: Self.size.width, height: Self.size.height)
    }

    private func scroll(_ host: NSView, to offset: CGFloat) async throws
        -> NSScrollView
    {
        let scroll = try #require(
            host.firstDescendant(ofType: NSScrollView.self)
        )
        try await scroll.wheel(to: offset)
        try await SnapshotTestSupport.settle(host)
        return scroll
    }

    /// Shows a list of 200 rows scrolled to `offset`, and runs `body` over
    /// it.
    private func scrolled(
        to offset: CGFloat,
        _ body: @MainActor (ScrolledList) async throws -> Void
    ) async throws {
        let rows = ChangingList.albums(Self.ids)
        await rows.load()
        try await SnapshotTestSupport.withHostedWindow(
            browse(rows.list),
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let scroll = try await scroll(host, to: offset)
            try await body(
                ScrolledList(rows: rows, host: host, scroll: scroll)
            )
        }
        rows.list.cancel()
    }
}

/// A list on screen that a test scrolled.
@MainActor
private struct ScrolledList {
    let rows: ChangingList<BridgeAlbum>
    let host: NSView
    let scroll: NSScrollView

    /// Once the list has taken what its reads answered last, its view stands
    /// at `offset`.
    func stands(
        at offset: CGFloat,
        sourceLocation: SourceLocation = #_sourceLocation
    ) async throws {
        try await rows.taken()
        try await SnapshotTestSupport.settle(host)
        #expect(
            scroll.contentView.bounds.origin.y == offset,
            sourceLocation: sourceLocation
        )
    }
}
