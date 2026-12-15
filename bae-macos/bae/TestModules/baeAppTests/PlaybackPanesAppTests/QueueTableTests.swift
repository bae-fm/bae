import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import PlaybackPanes
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

@Suite("The queue's table")
struct QueueTableTests {
    private static let size = NSSize(width: 420, height: 400)

    /// What a hosted table's actions did.
    @MainActor
    private final class Calls {
        let removals = CallLog<String>()
        let reorders = CallLog<String>()
        let inserts = CallLog<String>()
        /// Holds each removal's write until `releaseRemovals()`.
        private var held: [CheckedContinuation<Void, Never>] = []
        private var released = false

        func holdRemoval() async {
            guard !released else { return }
            await withCheckedContinuation { held.append($0) }
        }

        func releaseRemovals() {
            released = true
            held.forEach { $0.resume() }
            held = []
        }
    }

    /// The views of the table's rows whose bodies the budget counts.
    private static let counted = ["QueueEntryRowView", "QueueLaneHeader"]

    /// How many times each counted view has run its body.
    @MainActor
    private static func bodies(_ recorder: MotionRecorder) throws -> [Int] {
        try counted.map { try recorder.viewWork.bodies(of: $0) }
    }

    @MainActor
    private static func table(
        _ items: [BridgeQueueEntry],
        context: QueueLane? = nil,
        calls: Calls,
        recorder: MotionRecorder
    ) -> some View {
        QueueTable(
            content: QueueTableContent(
                manual: QueueLane(
                    id: .manual,
                    title: nil,
                    shuffled: false,
                    count: items.count,
                    itemAt: { items.indices.contains($0) ? items[$0] : nil },
                    loadEpoch: nil,
                    holdRow: nil,
                    onClear: {},
                    onSetShuffle: nil
                ),
                context: context,
                failure: nil
            ),
            actions: QueueTableActions(
                onSkipTo: { _ in },
                onRemove: {
                    calls.removals.record($0)
                    await calls.holdRemoval()
                },
                onReorder: { id, lane, position in
                    calls.reorders.record("\(id) \(lane) \(position)")
                },
                onWriteFailed: { _ in },
                onInsertTracks: { tracks, gap in
                    calls.inserts.record("\(tracks) \(gap)")
                },
                onDropFailed: { _ in }
            ),
            rowHover: QueueRowHover(),
            fit: { _ in }
        )
        .motionRecorder(recorder)
    }

    /// A removed row leaves the table at once, with the table's own removal,
    /// and core is asked to remove it. When the write returns and the lane
    /// still has the entry, the row is back.
    @MainActor
    @Test("a removed row leaves the table and is sent to core")
    func removeLeavesAtOnce() async throws {
        let calls = Calls()
        let recorder = try HostedResize.counter()
        let items = Array(PreviewData.queueEntries.prefix(3))
        try await AppHostedWindow.with(
            Self.table(items, calls: calls, recorder: recorder),
            in: .stores,
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let table = try #require(
                host.firstDescendant(ofType: QueueNSTableView.self)
            )
            // A heading and three rows.
            #expect(table.numberOfRows == 4)
            // Right-click the last row: its menu opens in a panel of its own,
            // and a line is picked as VoiceOver picks it.
            let rect = table.rect(ofRow: 3)
            let point = table.convert(
                NSPoint(x: rect.midX, y: rect.midY),
                to: nil
            )
            let before = try Self.bodies(recorder)
            try openContextMenu(at: point, in: host)
            let element = try #require(
                menuItem(titled: String(localized: "Remove from queue")),
                "the row's menu has Remove from queue"
            )
            #expect(element.accessibilityPerformPress())

            try await Wait.until { !calls.removals.all.isEmpty }
            #expect(calls.removals.all == [items[2].id])
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 3)
            // The table removes the row on its own layer: no row's body runs
            // again, and no heading's.
            #expect(try Self.bodies(recorder) == before)
            calls.releaseRemovals()
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 4)
        }
    }

    /// The context lane counts the whole rest of the library, so opening the
    /// pane must not mount, and must not hold places for, rows thousands of
    /// slots below the viewport: each row the table shows makes the list read
    /// the rows around it.
    @MainActor
    @Test("only rows near the viewport ask the list to read around them")
    func holdsOnlyNearTheViewport() async throws {
        let holds = HoldRecorder()
        let calls = Calls()
        let recorder = try HostedResize.counter()
        let context = QueueLane(
            id: .context,
            title: nil,
            shuffled: false,
            count: 5_000,
            itemAt: { _ in nil },
            loadEpoch: nil,
            holdRow: { holds.record($0) },
            onClear: {},
            onSetShuffle: nil
        )
        try await AppHostedWindow.with(
            Self.table([], context: context, calls: calls, recorder: recorder),
            in: .stores,
            size: NSSize(width: 420, height: 565)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            // 565 points of 62-point rows are about nine rows; 600 leaves
            // room for the rows the table prepares past the viewport while
            // still failing a mount of the whole lane.
            #expect(!holds.holds.isEmpty)
            #expect(holds.holds.allSatisfy { $0 < 600 })
        }
    }

    /// A row dropped below another moves in the table, which holds it there
    /// until core's write returns, and core is asked for the slot it took.
    @MainActor
    @Test("a row dropped in its lane moves and is sent to core")
    func dropReorders() async throws {
        let calls = Calls()
        let recorder = try HostedResize.counter()
        let items = Array(PreviewData.queueEntries.prefix(4))
        try await AppHostedWindow.with(
            Self.table(items, calls: calls, recorder: recorder),
            in: .stores,
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let table = try #require(
                host.firstDescendant(ofType: QueueNSTableView.self)
            )
            // The pointer is over the upper edge of the third entry's row
            // (table row 3), where the drop gap before it is.
            let edge = table.convert(
                NSPoint(x: 100, y: table.rect(ofRow: 3).minY + 2),
                to: nil
            )
            let drag = FakeDrag(
                lane: "manual",
                entryId: items[0].id,
                trackId: items[0].track.trackId,
                from: 0,
                at: edge
            )
            let before = try Self.bodies(recorder)
            // The table's own drag destination takes the drag, as AppKit
            // hands it over: it asks the controller where the row may drop.
            #expect(table.draggingEntered(drag) == .move)
            #expect(table.draggingUpdated(drag) == .move)
            #expect(table.performDragOperation(drag))
            // The table shows the move before core's write returns: the
            // second entry is under the heading, the first one below it.
            #expect(
                try Self.shownEntries(of: table, rows: 1...4) == [
                    items[1].id, items[0].id, items[2].id, items[3].id,
                ]
            )
            try await Wait.until { !calls.reorders.all.isEmpty }
            #expect(calls.reorders.all == ["\(items[0].id) manual 1"])
            try await SnapshotTestSupport.settle(host)
            // The table moves the row on its own layer: no row's body runs
            // again.
            #expect(try Self.bodies(recorder) == before)
        }
    }

    // MARK: - Helpers

    /// The ids of the entries that the table's cells in `rows` show, in order.
    @MainActor
    private static func shownEntries(
        of table: NSTableView,
        rows: ClosedRange<Int>
    ) throws -> [String] {
        try rows.map { row in
            let cell = try #require(
                table.view(atColumn: 0, row: row, makeIfNecessary: false)
                    as? QueueRowCell,
                "the table has a cell at row \(row)"
            )
            guard case .entry(_, _, let item?, _)? = cell.shown?.content
            else {
                Issue.record("row \(row) shows no entry")
                return ""
            }
            return item.id
        }
    }

    /// A drag of a queue row that the table's drop destination reads.
    private final class FakeDrag: NSObject, NSDraggingInfo, @unchecked Sendable
    {
        let pasteboard = NSPasteboard(
            name: NSPasteboard.Name(UUID().uuidString)
        )
        let location: NSPoint

        @MainActor
        init(
            lane: String,
            entryId: String,
            trackId: String,
            from: Int,
            at location: NSPoint
        ) {
            self.location = location
            super.init()
            pasteboard.declareTypes([.queueEntry], owner: nil)
            pasteboard.setString(
                [lane, entryId, trackId, String(from)]
                    .joined(separator: "\n"),
                forType: .queueEntry
            )
        }

        var draggingDestinationWindow: NSWindow? { nil }
        var draggingSourceOperationMask: NSDragOperation { [.move, .copy] }
        var draggingLocation: NSPoint { location }
        var draggedImageLocation: NSPoint { .zero }
        var draggedImage: NSImage? { nil }
        var draggingPasteboard: NSPasteboard { pasteboard }
        var draggingSource: Any? { nil }
        var draggingSequenceNumber: Int { 0 }
        var draggingFormation: NSDraggingFormation = .default
        var animatesToDestination = false
        var numberOfValidItemsForDrop = 1
        var springLoadingHighlight: NSSpringLoadingHighlight { .none }

        func slideDraggedImage(to _: NSPoint) {}
        func resetSpringLoading() {}
        func enumerateDraggingItems(
            options _: NSDraggingItemEnumerationOptions,
            for _: NSView?,
            classes _: [AnyClass],
            searchOptions _: [NSPasteboard.ReadingOptionKey: Any],
            using _: (NSDraggingItem, Int, UnsafeMutablePointer<ObjCBool>) ->
                Void
        ) {}
    }

    /// Every place the hosted table held in the list.
    @MainActor
    private final class HoldRecorder {
        private(set) var holds: [Int] = []

        func record(_ index: Int) {
            holds.append(index)
        }
    }

    /// A right click at `point` (in the window's coordinates) on the view
    /// that takes right clicks there.
    @MainActor
    private func openContextMenu(at point: NSPoint, in host: NSView) throws {
        let window = try #require(host.window)
        let catcher = try #require(
            SnapshotTestSupport.descendants(of: host)
                .last {
                    String(describing: type(of: $0))
                        .contains("ContextClickView")
                        && $0.convert($0.bounds, to: nil).contains(point)
                },
            "a view takes the row's right click"
        )
        let event = try #require(
            NSEvent.mouseEvent(
                with: .rightMouseDown,
                location: point,
                modifierFlags: [],
                timestamp: ProcessInfo.processInfo.systemUptime,
                windowNumber: window.windowNumber,
                context: nil,
                eventNumber: 0,
                clickCount: 1,
                pressure: 1
            )
        )
        catcher.rightMouseDown(with: event)
    }

    /// The open menu's line called `title`, as VoiceOver finds it.
    @MainActor
    private func menuItem(titled title: String) -> NSAccessibilityElement? {
        OpenMenu.lines()?.first { $0.accessibilityLabel() == title }
    }
}
