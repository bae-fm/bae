import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import PlaybackPanes
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

@Suite("The queue's table")
struct QueueTableTests {
    /// A removed row leaves the table at once, with the table's own removal,
    /// and core is asked to remove it. When the write returns and the lane
    /// still has the entry, the row is back, its place is held again and the
    /// removal's command ends.
    @MainActor
    @Test(
        "a removed row leaves the table and is sent to core",
        AppHost.foreground
    )
    func removeLeavesAtOnce() async throws {
        let calls = Calls()
        let recorder = MotionRecorder()
        let holds = HoldRecorder()
        let commands = UnansweredCount()
        let items = Array(PreviewData.queueEntries.prefix(3))
        try await AppHostedWindow.with(
            LaneTable(
                lane: Lane([]),
                context: Lane(items),
                holds: holds,
                calls: calls,
                recorder: recorder
            )
            .environment(\.commandCount, commands),
            in: .stores,
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let table = try #require(
                host.firstDescendant(ofType: QueueNSTableView.self)
            )
            try await Wait.until { holds.held == [0, 1, 2] }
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
            try await Wait.until { holds.held == [0, 1] }
            await calls.releaseWrites()
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 4)
            try await Wait.until { holds.held == [0, 1, 2] }
            // The place held again stays held, and the command has ended.
            try await Wait.until { commands.value == 0 }
        }
    }

    /// The context lane counts the whole rest of the library, so opening the
    /// pane must not mount, and must not hold places for, rows thousands of
    /// slots below the viewport: each place the table holds makes the list
    /// read the rows around it.
    @MainActor
    @Test("only rows near the viewport ask the list to read around them")
    func holdsOnlyNearTheViewport() async throws {
        let holds = HoldRecorder()
        try await AppHostedWindow.with(
            UnreadTable(
                count: 5_000,
                name: ListName(),
                holds: holds,
                calls: Calls(),
                recorder: MotionRecorder()
            ),
            in: .stores,
            size: NSSize(width: 420, height: 565)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            // 565 points of 62-point rows are about nine rows; 600 leaves
            // room for the rows the table prepares past the viewport while
            // still failing a mount of the whole lane.
            try await Wait.until { !holds.held.isEmpty }
            #expect(holds.taken.allSatisfy { $0 < 600 })
        }
    }

    /// A scroll lets go of the places of the rows that leave the view and
    /// holds those that enter it, and a list that replaces the lane's is held
    /// at the same places, with no row drawn again.
    @MainActor
    @Test("the holds follow the rows in view and the lane's list")
    func holdsFollowTheView() async throws {
        let holds = HoldRecorder()
        let name = ListName()
        let recorder = MotionRecorder()
        try await AppHostedWindow.with(
            UnreadTable(
                count: 100,
                name: name,
                holds: holds,
                calls: Calls(),
                recorder: recorder
            ),
            in: .stores,
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let table = try #require(
                host.firstDescendant(ofType: QueueNSTableView.self)
            )
            // The pane's 400 points show the heading and seven 53-point rows,
            // the last of them in part.
            let top = Set(0..<7)
            try await Wait.until { holds.held == top }

            table.scrollRowToVisible(60)
            try await SnapshotTestSupport.settle(host)
            // Row 60 lands just above the table's 8-point bottom inset, so
            // the view shows nine rows, the first and the last in part.
            let scrolled = Set(52..<61)
            try await Wait.until { holds.held == scrolled }

            let taken = holds.taken.count
            let before = try Self.bodies(recorder)
            name.replace()
            try await SnapshotTestSupport.settle(host)
            try await Wait.until {
                holds.taken.count == taken + scrolled.count
                    && holds.held == scrolled
            }
            #expect(Set(holds.taken.dropFirst(taken)) == scrolled)
            #expect(try Self.bodies(recorder) == before)
        }
    }

    /// A heading wraps in a narrow table and takes one line in a wide one, so
    /// its row is as tall as the heading at the table's current width. The
    /// table asks for the heights outside AppKit's own update of them.
    @MainActor
    @Test("a heading's row is measured again when the table's width changes")
    func headingsFollowTheWidth() async throws {
        let calls = Calls()
        let recorder = MotionRecorder()
        let context = QueueLane(
            id: .context,
            title: "Playing from · Blue Room Sessions at the Glass Harbor",
            shuffled: false,
            count: 1,
            itemAt: { _ in nil },
            loadEpoch: nil,
            holdRow: nil,
            onClear: {},
            onSetShuffle: nil
        )
        let width = Width(Self.size.width)
        let warnings = try await Self.reentrancyWarnings {
            try await AppHostedWindow.with(
                Sized(
                    width: width,
                    content: Self.table(
                        [],
                        context: context,
                        calls: calls,
                        recorder: recorder
                    )
                ),
                in: .stores,
                size: Self.size
            ) { _, host in
                try await SnapshotTestSupport.settle(host)
                let table = try #require(
                    host.firstDescendant(ofType: QueueNSTableView.self)
                )
                // The manual lane's heading.
                let wide = table.rect(ofRow: 0).height

                width.value = 60
                try await SnapshotTestSupport.settle(host)
                #expect(table.rect(ofRow: 0).height > wide)

                width.value = Self.size.width
                try await SnapshotTestSupport.settle(host)
                #expect(table.rect(ofRow: 0).height == wide)
            }
        }
        #expect(warnings == [])
    }

    /// One answer of core that drops two entries leaves the other rows in
    /// the table, and no row that stays goes away.
    @MainActor
    @Test("two rows removed at once are the two rows that leave")
    func removesSeveralRows() async throws {
        let calls = Calls()
        let recorder = MotionRecorder()
        let items = Array(PreviewData.queueEntries.prefix(5))
        let lane = Lane(items)
        try await AppHostedWindow.with(
            LaneTable(lane: lane, calls: calls, recorder: recorder),
            in: .stores,
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let table = try #require(
                host.firstDescendant(ofType: QueueNSTableView.self)
            )
            #expect(table.numberOfRows == 6)
            lane.items = [items[0], items[2], items[4]]
            try await SnapshotTestSupport.settle(host)
            #expect(table.numberOfRows == 4)
            #expect(
                try Self.shownEntries(of: table, rows: 1...3) == [
                    items[0].id, items[2].id, items[4].id,
                ]
            )
        }
    }

    /// While a removal has not returned, the rows' places are not core's, so
    /// a row does not start a drag: the drag pasteboard stays empty.
    @MainActor
    @Test(
        "a row does not drag while a removal is pending",
        AppHost.foreground
    )
    func noDragDuringRemoval() async throws {
        let calls = Calls()
        let recorder = MotionRecorder()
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
            // Remove the first entry and hold its write, then drag the
            // second, which is table row 1 now.
            let rect = table.rect(ofRow: 1)
            try openContextMenu(
                at: table.convert(NSPoint(x: 100, y: rect.midY), to: nil),
                in: host
            )
            let element = try #require(
                menuItem(titled: String(localized: "Remove from queue"))
            )
            #expect(element.accessibilityPerformPress())
            try await Wait.until { !calls.removals.all.isEmpty }
            try await SnapshotTestSupport.settle(host)
            let shownBefore = try Self.shownEntries(of: table, rows: 1...2)
            #expect(shownBefore == [items[1].id, items[2].id])
            let before = try Self.bodies(recorder)
            #expect(try Self.startDrag(of: table, row: 1) == nil)
            try await SnapshotTestSupport.settle(host)
            // The refused drag changes nothing on screen: the rows still
            // show the remaining entries in place, and no body ran again.
            #expect(
                try Self.shownEntries(of: table, rows: 1...2) == shownBefore
            )
            #expect(try Self.bodies(recorder) == before)
            await calls.releaseWrites()
        }
    }
}
