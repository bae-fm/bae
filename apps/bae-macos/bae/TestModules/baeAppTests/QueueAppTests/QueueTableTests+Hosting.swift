import AppKit
import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import BaeKitViews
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
        /// Whether a removal's or a move's write fails once it returns.
        var refuses = false
        /// Each holds its writes until it opens.
        let removalWrites = FetchGate()
        let reorderWrites = FetchGate()
        /// The commands that the hosted table runs.
        let commands = UnansweredCount()

        /// Lets the held writes return, and waits for their commands to end: a
        /// released write resumes off the main thread, which a settle does not
        /// cover.
        func releaseWrites() async throws {
            await removalWrites.open()
            await reorderWrites.open()
            try await Wait.until { commands.value == 0 }
        }
    }

    /// The views of the table's rows whose bodies the budget counts.
    static let counted = ["QueueEntryRowView", "QueueLaneHeader"]

    /// How many times each counted view has run its body.
    @MainActor
    static func bodies(_ recorder: MotionRecorder) throws -> [Int] {
        try bodies(recorder.viewWork)
    }

    /// The same, as the counter `work` of a window has them.
    @MainActor
    static func bodies(_ work: ViewWorkCounter) throws -> [Int] {
        try counted.map { try work.bodies(of: $0) }
    }

    @MainActor
    static func table(
        _ items: [BridgeQueueEntry],
        context: QueueLane? = nil,
        calls: Calls,
        recorder: MotionRecorder,
        keep: @escaping @MainActor (QueueTopTrack) -> Void = { _ in },
        reducesMotion: Bool = true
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
                    await calls.removalWrites.pass()
                    if calls.refuses { throw Refused() }
                },
                onReorder: { id, gap in
                    calls.reorders.record("\(id) \(gap)")
                    await calls.reorderWrites.pass()
                    if calls.refuses { throw Refused() }
                },
                onWriteFailed: { _ in },
                onInsertTracks: { tracks, gap in
                    calls.inserts.record("\(tracks) \(gap)")
                },
                onDropFailed: { _ in }
            ),
            fit: { _ in },
            keep: keep
        )
        .motionRecorder(recorder)
        .environment(\.commandCount, calls.commands)
        // A test of the table at rest would otherwise wait out each spring.
        .reducingMotion(reducesMotion)
    }

    /// The write that a test has core refuse.
    struct Refused: Error {}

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
            list: nil,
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
        /// How far down the list core has moved the track the table keeps, as
        /// its sum says it.
        var moved = 0
        /// The play that filled the lane, as its list says it.
        var play: Int64 = 1
        /// The places whose entries the lane's list has not read.
        var unread: Set<Int> = []
        init(_ items: [BridgeQueueEntry]) { self.items = items }
    }

    /// The context lane of `lane`, which reads each entry as the table asks
    /// for it, as the upcoming list's lane does, and whose holds `holds`
    /// records.
    @MainActor
    static func contextLane(
        _ lane: Lane,
        holds: HoldRecorder? = nil
    ) -> QueueLane {
        QueueLane(
            id: .context,
            title: nil,
            shuffled: false,
            count: lane.items.count,
            itemAt: {
                lane.items.indices.contains($0) && !lane.unread.contains($0)
                    ? lane.items[$0] : nil
            },
            list: QueueLaneList(
                epoch: nil,
                holdRow: { await holds?.hold($0) },
                topRowMovedBy: { lane.moved },
                play: { lane.play }
            ),
            onClear: {},
            onSetShuffle: nil
        )
    }

    /// The table of the manual lane `lane`, over the context lane `context`.
    struct LaneTable: View {
        let lane: Lane
        var context: Lane?
        var holds: HoldRecorder?
        let calls: Calls
        let recorder: MotionRecorder
        var keep: @MainActor (QueueTopTrack) -> Void = { _ in }
        var reducesMotion = true

        var body: some View {
            QueueTableTests.table(
                lane.items,
                context: context.map {
                    QueueTableTests.contextLane($0, holds: holds)
                },
                calls: calls,
                recorder: recorder,
                keep: keep,
                reducesMotion: reducesMotion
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
    /// coordinates, as AppKit hands it to the table's drop destination, which
    /// takes it as `operation`.
    @MainActor
    static func drop(
        _ payload: String,
        on table: QueueNSTableView,
        at y: CGFloat,
        as operation: NSDragOperation = .move
    ) {
        let drag = queueDrag(payload: payload, at: point(in: table, at: y))
        #expect(offer(drag, to: table, as: operation))
    }

    /// Hands `drag` to the table's own drop destination, which asks the
    /// controller where it may drop and answers `operation`, and returns
    /// whether the table took the drop.
    @MainActor
    static func offer(
        _ drag: FakeDrag,
        to table: QueueNSTableView,
        as operation: NSDragOperation
    ) -> Bool {
        #expect(table.draggingEntered(drag) == operation)
        #expect(table.draggingUpdated(drag) == operation)
        return table.performDragOperation(drag)
    }

    /// The point of the window at `y` in the table's own coordinates.
    @MainActor
    static func point(in table: NSTableView, at y: CGFloat) -> NSPoint {
        table.convert(NSPoint(x: 100, y: y), to: nil)
    }

    /// A drag of the tracks `trackIds` from elsewhere in bae, over the table
    /// at `y`.
    @MainActor
    static func trackDrag(
        _ trackIds: [String],
        over table: NSTableView,
        at y: CGFloat
    ) -> FakeDrag {
        FakeDrag(
            payloads: trackIds,
            type: .string,
            operations: [.copy],
            at: point(in: table, at: y)
        )
    }

    /// The line that shows where a drag would land, nil while none shows.
    @MainActor
    static func insertionLine(of table: NSTableView) -> NSView? {
        table.subviews.first {
            $0 is QueueRowHostingView && !$0.isHidden && $0.frame.height == 2
        }
    }

    /// Moves the pointer to the middle of the row at `row`.
    @MainActor
    static func hover(row: Int, of table: NSTableView) throws {
        let cell = try #require(
            table.view(atColumn: 0, row: row, makeIfNecessary: false)
                as? QueueRowCell,
            "the table has a cell at row \(row)"
        )
        let rect = table.rect(ofRow: row)
        try HostedInput.hover(
            at: table.convert(NSPoint(x: rect.midX, y: rect.midY), to: nil),
            in: cell.host,
            of: try #require(table.window)
        )
    }

    /// The middle of each Remove from queue button that `window` lists, in the
    /// window's coordinates.
    @MainActor
    static func removeButtons(in window: NSWindow) throws -> [NSPoint] {
        try AccessibilityTree.read(of: window, subject: "the queue").nodes
            .filter {
                $0.role == NSAccessibility.Role.button.rawValue
                    && $0.names.contains(
                        String(localized: "Remove from queue")
                    )
            }
            .map { $0.center(in: window) }
    }

    /// Hosts the table of a queue with the manual lane `manual` over the
    /// context lane `context`, once it has settled.
    @MainActor
    static func withLaneTable(
        manual: Lane,
        context: Lane? = nil,
        calls: Calls,
        keep: @escaping @MainActor (QueueTopTrack) -> Void = { _ in },
        _ test:
            @MainActor (
                _ table: QueueNSTableView,
                _ host: HostedView<AnyView>,
                _ recorder: MotionRecorder
            ) async throws -> Void
    ) async throws {
        let recorder = MotionRecorder()
        try await AppHostedWindow.with(
            LaneTable(
                lane: manual,
                context: context,
                calls: calls,
                recorder: recorder,
                keep: keep
            ),
            in: .stores,
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let table = try #require(
                host.firstDescendant(ofType: QueueNSTableView.self)
            )
            try await test(table, host, recorder)
        }
    }

    // MARK: - Helpers

    /// The warnings that AppKit logs, while `body` runs, of a table changed
    /// during its own work with its delegate. AppKit only logs them, with
    /// `NSLog`, which writes to standard error; a file takes standard error
    /// for the length of `body`, and its text then goes on to where standard
    /// error went. The last line comes from `NSLog` too, so the read fails
    /// when the file does not take what `NSLog` writes.
    @MainActor
    static func reentrancyWarnings(
        during body: () async throws -> Void
    ) async throws -> [String] {
        let url = FileManager.default.temporaryDirectory
            .appending(path: UUID().uuidString)
        try Data().write(to: url)
        defer {
            #expect(throws: Never.self) {
                try FileManager.default.removeItem(at: url)
            }
        }
        let file = try FileHandle(forUpdating: url)
        let standardError = dup(STDERR_FILENO)
        try #require(standardError >= 0)
        try #require(dup2(file.fileDescriptor, STDERR_FILENO) >= 0)
        var failure: (any Error)?
        do { try await body() }
        catch { failure = error }
        let end = "The capture of standard error ends."
        NSLog("%@", end)
        try #require(dup2(standardError, STDERR_FILENO) >= 0)
        close(standardError)
        try file.seek(toOffset: 0)
        let written = try file.readToEnd() ?? Data()
        try FileHandle.standardError.write(contentsOf: written)
        if let failure { throw failure }
        let text = try #require(String(bytes: written, encoding: .utf8))
        let lines = text.split(separator: "\n").map(String.init)
        try #require(
            lines.contains { $0.hasSuffix(end) },
            "the file takes what NSLog writes"
        )
        return lines.filter {
            $0.contains("reentrant operation in its NSTableView delegate")
        }
    }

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
            guard case .entry(_, let item?)? = cell.shown?.content
            else {
                Issue.record("row \(row) shows no entry")
                return ""
            }
            return item.id
        }
    }

    /// Whether `table` draws its row at `row` as an unread entry's placeholder.
    @MainActor
    static func isPlaceholder(_ table: NSTableView, row: Int) -> Bool {
        let cell =
            table.view(atColumn: 0, row: row, makeIfNecessary: false)
            as? QueueRowCell
        guard case .entry(_, nil)? = cell?.shown?.content else { return false }
        return true
    }

    /// A drag of a queue row that the table's drop destination reads.
    @MainActor
    static func queueDrag(payload: String, at location: NSPoint) -> FakeDrag {
        FakeDrag(
            payload: payload,
            type: .queueEntry,
            operations: [.move, .copy],
            at: location
        )
    }

    /// The places the hosted table holds in the list.
    @MainActor
    final class HoldRecorder {
        /// Every place the table held, in the order it took them.
        private(set) var taken: [Int] = []
        private var counts: [Int: Int] = [:]

        /// The places the table holds now.
        var held: Set<Int> { Set(counts.keys) }

        /// Holds `index` for as long as the calling task runs.
        func hold(_ index: Int) async {
            taken.append(index)
            counts[index, default: 0] += 1
            await Task.untilCancelled()
            counts[index, default: 0] -= 1
            if counts[index] == 0 { counts[index] = nil }
        }
    }

    /// The list the context lane reads, which a test replaces as the store
    /// does.
    @MainActor
    @Observable
    final class ListName {
        private(set) var list = NSObject()
        /// The replaced lists, kept so that no new one takes their identity.
        private var replaced: [NSObject] = []

        var epoch: LoadEpoch {
            LoadEpoch(instance: ObjectIdentifier(list))
        }

        func replace() {
            replaced.append(list)
            list = NSObject()
        }
    }

    /// The table over a context lane of `count` unread rows of the list
    /// `name` names, whose holds `holds` records.
    struct UnreadTable: View {
        let count: Int
        let name: ListName
        let holds: HoldRecorder
        let calls: Calls
        let recorder: MotionRecorder

        var body: some View {
            QueueTableTests.table(
                [],
                context: QueueLane(
                    id: .context,
                    title: nil,
                    shuffled: false,
                    count: count,
                    itemAt: { _ in nil },
                    list: QueueLaneList(
                        epoch: name.epoch,
                        holdRow: { await holds.hold($0) },
                        topRowMovedBy: { 0 },
                        play: { nil }
                    ),
                    onClear: {},
                    onSetShuffle: nil
                ),
                calls: calls,
                recorder: recorder
            )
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

    /// Picks Remove from queue in the menu of the table's `row`, as VoiceOver
    /// picks a line.
    @MainActor
    func removeFromQueue(
        row: Int,
        of table: NSTableView,
        in host: NSView
    ) throws {
        let rect = table.rect(ofRow: row)
        try openContextMenu(
            at: table.convert(NSPoint(x: rect.midX, y: rect.midY), to: nil),
            in: host
        )
        let element = try #require(
            menuItem(titled: String(localized: "Remove from queue")),
            "the row's menu has Remove from queue"
        )
        #expect(element.accessibilityPerformPress())
    }

    /// The open menu's line called `title`, as VoiceOver finds it.
    @MainActor
    func menuItem(titled title: String) -> NSAccessibilityElement? {
        OpenMenu.lines()?.first { $0.accessibilityLabel() == title }
    }
}
