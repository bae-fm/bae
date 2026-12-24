import AppKit
import BaeKit
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import PlaybackPanes
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

extension QueueTableTests {
    static let size = NSSize(width: 420, height: 400)

    /// What a hosted table's actions did.
    @MainActor
    final class Calls {
        let removals = CallLog<String>()
        let reorders = CallLog<String>()
        let inserts = CallLog<String>()
        /// Holds each removal's and reorder's write until `releaseWrites()`.
        private var held: [CheckedContinuation<Void, Never>] = []
        private var released = false

        func holdWrite() async {
            guard !released else { return }
            await withCheckedContinuation { held.append($0) }
        }

        func releaseWrites() {
            released = true
            for continuation in held { continuation.resume() }
            held = []
        }
    }

    /// The views of the table's rows whose bodies the budget counts.
    static let counted = ["QueueEntryRowView", "QueueLaneHeader"]

    /// How many times each counted view has run its body.
    @MainActor
    static func bodies(_ recorder: MotionRecorder) throws -> [Int] {
        try counted.map { try recorder.viewWork.bodies(of: $0) }
    }

    @MainActor
    static func table(
        _ items: [BridgeQueueEntry],
        context: QueueLane? = nil,
        calls: Calls,
        recorder: MotionRecorder
    ) -> some View {
        QueueTable(
            content: QueueTableContent(
                manual: lane(.manual, items),
                context: context,
                failure: nil
            ),
            actions: QueueTableActions(
                onSkipTo: { _ in },
                onRemove: {
                    calls.removals.record($0)
                    await calls.holdWrite()
                },
                onReorder: { id, lane, position in
                    calls.reorders.record("\(id) \(lane) \(position)")
                    await calls.holdWrite()
                },
                onWriteFailed: { _ in },
                onInsertTracks: { tracks, gap in
                    calls.inserts.record("\(tracks) \(gap)")
                },
                onDropFailed: { _ in }
            ),
            fit: { _ in }
        )
        .motionRecorder(recorder)
    }

    /// The lane `id` with every entry of `items` read.
    static func lane(
        _ id: BridgeQueueLane,
        _ items: [BridgeQueueEntry]
    ) -> QueueLane {
        QueueLane(
            id: id,
            title: nil,
            shuffled: false,
            count: items.count,
            itemAt: { items.indices.contains($0) ? items[$0] : nil },
            loadEpoch: nil,
            holdRow: nil,
            onClear: {},
            onSetShuffle: nil
        )
    }

    /// A width a test changes, as the pane's would.
    @MainActor
    @Observable
    final class Width {
        var value: CGFloat
        init(_ value: CGFloat) { self.value = value }
    }

    struct Sized<Content: View>: View {
        let width: Width
        let content: Content

        var body: some View {
            content.frame(width: width.value)
        }
    }

    /// The lane's entries, which a test changes as core's answer would.
    @MainActor
    @Observable
    final class Lane {
        var items: [BridgeQueueEntry]
        /// The places whose entries the lane's list has not read.
        var unread: Set<Int> = []
        init(_ items: [BridgeQueueEntry]) { self.items = items }
    }

    /// The context lane of `lane`, which reads each entry as the table asks
    /// for it, as the upcoming list's lane does.
    @MainActor
    static func contextLane(_ lane: Lane) -> QueueLane {
        QueueLane(
            id: .context,
            title: nil,
            shuffled: false,
            count: lane.items.count,
            itemAt: {
                lane.items.indices.contains($0) && !lane.unread.contains($0)
                    ? lane.items[$0] : nil
            },
            loadEpoch: nil,
            holdRow: nil,
            onClear: {},
            onSetShuffle: nil
        )
    }

    /// The table of the manual lane `lane`, over the context lane `context`.
    struct LaneTable: View {
        let lane: Lane
        var context: Lane?
        let calls: Calls
        let recorder: MotionRecorder

        var body: some View {
            QueueTableTests.table(
                lane.items,
                context: context.map { QueueTableTests.contextLane($0) },
                calls: calls,
                recorder: recorder
            )
        }
    }

    /// Presses the row at `row` and moves the pointer, as the person drags
    /// it, and returns what the drag carries, nil when the row starts none.
    @MainActor
    static func startDrag(
        of table: QueueNSTableView,
        row: Int
    ) throws -> String? {
        var payload: String?
        table.startRowDrag = { item, _, _ in
            payload = (item.item as? NSPasteboardItem)?
                .string(forType: .queueEntry)
        }
        let window = try #require(table.window)
        let rect = table.rect(ofRow: row)
        let start = table.convert(
            NSPoint(x: rect.midX, y: rect.midY),
            to: nil
        )
        let moved = NSPoint(x: start.x + 20, y: start.y)
        // The press queues its release, which AppKit's tracking loop takes
        // when the table runs one, so the loop does not block the test.
        try HostedInput.click(row: row, in: table)
        try HostedInput.sendPointer(.leftMouseDragged, at: moved, in: window)
        try HostedInput.sendPointer(.leftMouseUp, at: moved, in: window)
        return payload
    }

    /// Drops the drag that carries `payload` at `y` in the table's own
    /// coordinates, as AppKit hands it to the table's drop destination.
    @MainActor
    static func drop(
        _ payload: String,
        on table: QueueNSTableView,
        at y: CGFloat
    ) {
        let drag = FakeDrag(
            payload: payload,
            at: table.convert(NSPoint(x: 100, y: y), to: nil)
        )
        // The table's own drag destination takes the drag: it asks the
        // controller where the row may drop.
        #expect(table.draggingEntered(drag) == .move)
        #expect(table.draggingUpdated(drag) == .move)
        #expect(table.performDragOperation(drag))
    }

    // MARK: - Helpers

    /// The ids of the entries that the table's cells in `rows` show, in order.
    @MainActor
    static func shownEntries(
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
    final class FakeDrag: NSObject, NSDraggingInfo, @unchecked Sendable {
        let pasteboard = NSPasteboard(
            name: NSPasteboard.Name(UUID().uuidString)
        )
        let location: NSPoint

        @MainActor
        init(payload: String, at location: NSPoint) {
            self.location = location
            super.init()
            pasteboard.declareTypes([.queueEntry], owner: nil)
            #expect(pasteboard.setString(payload, forType: .queueEntry))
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
    final class HoldRecorder {
        private(set) var holds: [Int] = []

        func record(_ index: Int) {
            holds.append(index)
        }
    }

    /// A right click at `point` (in the window's coordinates) on the view
    /// that takes right clicks there.
    @MainActor
    func openContextMenu(at point: NSPoint, in host: NSView) throws {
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
    func menuItem(titled title: String) -> NSAccessibilityElement? {
        OpenMenu.lines()?.first { $0.accessibilityLabel() == title }
    }
}
