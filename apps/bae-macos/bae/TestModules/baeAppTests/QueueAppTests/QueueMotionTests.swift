import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import PlaybackPanes
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport

private typealias Lane = QueueTableTests.Lane
private typealias Calls = QueueTableTests.Calls

/// The queue's rows move on the spring when they change, and fade as they
/// leave and come.
@Suite("The queue's rows in motion")
struct QueueMotionTests {
    @MainActor
    @Test("a removal closes the rows up on the spring", AppHost.foreground)
    func aRemovalClosesTheRowsUpOnTheSpring() async throws {
        try await Self.withQueue(manual: Self.entries(4)) { queue in
            let motion = try await queue.removing(row: 2)
            #expect(try motion.top("u-2", \.after) == motion.top("u-1"))
            #expect(try motion.top("u-3", \.after) == motion.top("u-2"))
            motion.follows()
        }
    }

    @MainActor
    @Test(
        "a removal at the queue's end moves the rows above down",
        AppHost.foreground
    )
    func aRemovalAtTheQueuesEndMovesTheRowsAboveDown() async throws {
        try await Self.withQueue(manual: Self.entries(16)) { queue in
            queue.table.scrollRowToVisible(16)
            try await SnapshotTestSupport.settle(queue.host)
            // The heading is the table's first row.
            let motion = try await queue.removing(row: 12)
            #expect(
                try motion.top("u-10", \.after)
                    == motion.top("u-10") + QueueRowMetrics.height
            )
            #expect(try motion.top("u-15", \.after) == motion.top("u-15"))
            motion.follows()
        }
    }

    @MainActor
    @Test("a removed row fades out in its place", AppHost.foreground)
    func aRemovedRowFadesOutInItsPlace() async throws {
        try await Self.withQueue(manual: Self.entries(3)) { queue in
            let motion = try await queue.removing(row: 2)
            try motion.fadesOut("u-1")
        }
    }

    @MainActor
    @Test("a dropped row moves from its old place")
    func aDroppedRowMovesFromItsOldPlace() async throws {
        try await Self.withQueue(manual: Self.entries(4)) { queue in
            let motion = try await queue.dropping(row: 3, above: 1) {
                let dropped = try #require(
                    queue.table.rowView(atRow: 1, makeIfNecessary: false)
                )
                // It shows above the rows it passes.
                #expect((dropped.layer?.zPosition ?? 0) > 0)
            }
            #expect(try motion.top("u-2", \.after) == motion.top("u-0"))
            motion.follows()
            let rest = try #require(
                queue.table.rowView(atRow: 1, makeIfNecessary: false)
            )
            #expect(rest.layer?.zPosition == 0)
        }
    }

    @MainActor
    @Test("a refused move takes the row back on the spring")
    func aRefusedMoveTakesTheRowBackOnTheSpring() async throws {
        let calls = Calls()
        calls.refuses = true
        try await Self.withQueue(manual: Self.entries(4), calls: calls) {
            queue in
            let drop = try await queue.dropping(row: 3, above: 1)
            let back = try await queue.motion {
                try await calls.releaseWrites()
            } until: {
                try queue.shows("u-0", at: 1)
            }
            for row in ["u-0", "u-1", "u-2", "u-3"] {
                #expect(try back.top(row, \.after) == drop.top(row))
            }
            back.follows()
        }
    }

    @MainActor
    @Test("tracks put in Up next fade in as the rows move apart")
    func tracksPutInUpNextFadeInAsTheRowsMoveApart() async throws {
        try await Self.withQueue(manual: Self.entries(3)) { queue in
            let kept = Self.entries(3)
            let put = Self.entries(2, prefix: "new")
            let motion = try await queue.motion {
                queue.manual.items = [kept[0]] + put + kept.dropFirst()
            } until: {
                queue.table.numberOfRows == 6
            }
            motion.follows()
            for row in ["new-0", "new-1"] {
                try motion.fadesIn(row)
            }
        }
    }

    @MainActor
    @Test("a track that playback takes moves the rows up")
    func aTrackThatPlaybackTakesMovesTheRowsUp() async throws {
        try await Self.withQueue(manual: Self.entries(3)) { queue in
            let motion = try await queue.motion {
                queue.manual.items.removeFirst()
            } until: {
                queue.table.numberOfRows == 3
            }
            #expect(try motion.top("u-1", \.after) == motion.top("u-0"))
            #expect(try motion.top("u-2", \.after) == motion.top("u-1"))
            motion.follows()
            try motion.fadesOut("u-0")
        }
    }

    @MainActor
    @Test("the lone upcoming track that plays moves the rows")
    func theLoneUpcomingTrackThatPlaysMovesTheRows() async throws {
        try await Self.withQueue(context: Self.entries(1, prefix: "c")) {
            queue in
            let next = Self.entries(2, prefix: "c")[1]
            let motion = try await queue.motion {
                queue.context.items = [next]
            } until: {
                try queue.shows("c-1", at: 1)
            }
            try motion.fadesOut("c-0")
            try motion.fadesIn("c-1")
        }
    }

    @MainActor
    @Test("a change above a kept row moves no row")
    func aChangeAboveAKeptRowMovesNoRow() async throws {
        try await Self.withQueue(
            manual: Self.entries(3),
            context: Self.entries(20, prefix: "c")
        ) { queue in
            // Past the headings and Up next, so a track of the context is on
            // top.
            try QueueTableTests.scroll(queue.table, toRow: 8, offset: 0)
            try await SnapshotTestSupport.settle(queue.host)
            let motion = try await queue.motion {
                queue.manual.items.removeFirst()
            } until: {
                queue.table.numberOfRows == 24
            }
            #expect(
                bridgeMotionHeldItemStays(
                    frames: motion.frames,
                    held: "c-3",
                    before: motion.before,
                    after: motion.after
                ) == []
            )
            for frame in motion.frames {
                #expect(frame.items == motion.before.items)
            }
        }
    }

    @MainActor
    @Test("a shuffle moves the rows on the spring")
    func aShuffleMovesTheRowsOnTheSpring() async throws {
        let context = Self.entries(3, prefix: "c")
        try await Self.withQueue(manual: Self.entries(1), context: context) {
            queue in
            let motion = try await queue.motion {
                queue.context.items = context.reversed()
            } until: {
                try queue.shows("c-2", at: 3)
            }
            #expect(try motion.top("c-2", \.after) == motion.top("c-0"))
            #expect(try motion.top("c-0", \.after) == motion.top("c-2"))
            motion.follows()
        }
    }
}

// MARK: - A change while the rows move

extension QueueMotionTests {
    @MainActor
    @Test("a second removal adds to the first", AppHost.foreground)
    func aSecondRemovalAddsToTheFirst() async throws {
        try await Self.withQueue(manual: Self.entries(5)) { queue in
            let run = try await queue.interrupting(
                { try queue.pickRemove(row: 2) },
                until: { queue.table.numberOfRows == 5 },
                with: { try queue.pickRemove(row: 2) },
                until: { queue.table.numberOfRows == 4 }
            )
            let height = Double(QueueRowMetrics.height)
            for id in ["u-3", "u-4"] {
                let was = try #require(run.before.items[id]).rect.top
                let mid = try #require(run.mid.items[id]).rect.top
                let then = try #require(run.then.items[id]).rect.top
                #expect(abs(then - mid) <= 0.5, "\(id) jumps")
                for shown in run.frames {
                    let due =
                        was - 2 * height + height * (1 - shown.first)
                        + height * (1 - shown.second)
                    let top = try #require(shown.frame.items[id]).rect.top
                    #expect(abs(top - due) <= 1.5, "\(id) is off both springs")
                }
            }
        }
    }

    @MainActor
    @Test("a refused removal fades the row in", AppHost.foreground)
    func aRefusedRemovalFadesTheRowIn() async throws {
        let calls = Calls()
        calls.refuses = true
        try await Self.withQueue(manual: Self.entries(3), calls: calls) {
            queue in
            let run = try await queue.interrupting(
                { try queue.pickRemove(row: 2) },
                until: { queue.table.numberOfRows == 3 },
                with: { try await calls.releaseWrites() },
                until: { try queue.shows("u-1", at: 2) }
            )
            let shown = try #require(run.mid.items["u-1"]).opacity
            #expect(shown > 0 && shown < 1, "the row is part of the way out")
            let back = try #require(run.then.items["u-1"]).opacity
            #expect(abs(back - shown) <= 0.02, "it goes on from \(shown)")
            let opacities = try run.frames.map {
                try #require($0.frame.items["u-1"]).opacity
            }
            #expect(opacities == opacities.sorted(), "\(opacities)")
            #expect(run.after.items == run.before.items)
        }
    }

    @MainActor
    @Test(
        "an entry that arrives as its placeholder fades in goes on fading",
        AppHost.foreground
    )
    func anEntryThatArrivesAsItsPlaceholderFadesInGoesOnFading() async throws {
        try await Self.withQueue(context: Self.entries(2, prefix: "c")) {
            queue in
            let run = try await queue.interrupting(
                {
                    queue.context.unread = [2, 3]
                    queue.context.items = Self.entries(4, prefix: "c")
                },
                until: { queue.table.numberOfRows == 5 },
                with: { queue.context.unread = [] },
                until: { try queue.shows("c-3", at: 4) }
            )
            for id in ["c-2", "c-3"] {
                let arrived = try #require(run.then.items[id]).opacity
                #expect(arrived > 0 && arrived < 1, "\(id) at \(arrived)")
                let opacities = try run.frames.map {
                    try #require($0.frame.items[id]).opacity
                }
                #expect(opacities.first ?? 0 >= arrived, "\(opacities)")
                #expect(opacities == opacities.sorted(), "\(opacities)")
                #expect(run.after.items[id]?.opacity == 1)
            }
        }
    }

    @MainActor
    @Test(
        "a row view given to another row leaves its springs behind",
        AppHost.foreground
    )
    func aRowViewGivenToAnotherRowLeavesItsSpringsBehind() async throws {
        try await Self.withQueue(manual: Self.entries(60)) { queue in
            let table = queue.table
            try await queue.window.holdingMotion { clock in
                try queue.pickRemove(row: 2)
                try await Wait.untilLaidOut(queue.host) {
                    table.numberOfRows == 60
                }
                try await clock.startMotions()
                #expect(!queue.springs(ofRow: 2).isEmpty)
                try QueueTableTests.scroll(table, toRow: 40, offset: 0)
                try await Wait.untilLaidOut(queue.host) {
                    table.rowView(atRow: 2, makeIfNecessary: false) == nil
                        && table.rowView(atRow: 40, makeIfNecessary: false)
                            != nil
                }
                let shown = table.rows(in: table.visibleRect)
                for row in shown.location..<NSMaxRange(shown) {
                    #expect(queue.springs(ofRow: row) == [], "row \(row)")
                }
                // The row takes its springs along to its next view.
                try QueueTableTests.scroll(table, toRow: 0, offset: 0)
                try await Wait.untilLaidOut(queue.host) {
                    table.rowView(atRow: 2, makeIfNecessary: false) != nil
                }
                #expect(!queue.springs(ofRow: 2).isEmpty)
            }
        }
    }

    @MainActor
    @Test(
        "an entry that arrives under its placeholder goes on from its picture",
        AppHost.foreground
    )
    func anEntryThatArrivesUnderItsPlaceholderGoesOnFromItsPicture()
        async throws
    {
        let context = Self.entries(4, prefix: "c")
        try await Self.withQueue(context: context) { queue in
            let table = queue.table
            let run = try await queue.interrupting(
                {
                    queue.context.items = context.filter { $0.entryId != "c-1" }
                },
                until: { table.numberOfRows == 4 },
                with: {
                    // The entry comes back where the list has yet to read it.
                    queue.context.unread = [1]
                    queue.context.items = context
                    try await Wait.untilLaidOut(queue.host) {
                        table.numberOfRows == 5
                    }
                    queue.context.unread = []
                },
                until: { try queue.shows("c-1", at: 2) }
            )
            let shown = try #require(run.mid.items["c-1"]).opacity
            #expect(shown > 0 && shown < 1, "the row is part of the way out")
            let back = try #require(run.then.items["c-1"]).opacity
            #expect(abs(back - shown) <= 0.02, "it goes on from \(shown)")
            let opacities = try run.frames.map {
                try #require($0.frame.items["c-1"]).opacity
            }
            #expect(opacities == opacities.sorted(), "\(opacities)")
            #expect(run.after.items == run.before.items)
        }
    }

    @MainActor
    @Test(
        "a dropped row that comes back from its picture shows above the others",
        AppHost.foreground
    )
    func aDroppedRowThatComesBackShowsAboveTheOthers() async throws {
        try await Self.withQueue(manual: Self.entries(4)) { queue in
            let table = queue.table
            let payload = try #require(
                try QueueTableTests.startDrag(of: table, row: 1)
            )
            _ = try await queue.interrupting(
                // Playback takes the dragged entry, whose picture fades.
                { queue.manual.items.removeFirst() },
                until: { table.numberOfRows == 4 },
                with: {
                    QueueTableTests.drop(
                        payload,
                        on: table,
                        at: table.rect(ofRow: 3).minY + 2
                    )
                    try await Wait.untilLaidOut(queue.host) {
                        (try? queue.shows("u-0", at: 3)) == true
                    }
                    let dropped = try #require(
                        table.rowView(atRow: 3, makeIfNecessary: false)
                    )
                    #expect((dropped.layer?.zPosition ?? 0) > 0)
                },
                until: { try queue.shows("u-0", at: 3) }
            )
        }
    }

    @MainActor
    @Test(
        "a refused drop at the top springs back as the table reaches its top",
        AppHost.foreground
    )
    func aRefusedDropAtTheTopSpringsBack() async throws {
        let calls = Calls()
        calls.refuses = true
        try await Self.withQueue(manual: Self.entries(20), calls: calls) {
            queue in
            let table = queue.table
            // Just past the heading, which is shorter than a track's row.
            try QueueTableTests.scroll(table, toRow: 1, offset: 5)
            try await SnapshotTestSupport.settle(queue.host)
            let payload = try #require(
                try QueueTableTests.startDrag(of: table, row: 4)
            )
            // Into the upper half of the first track, below the view's top.
            QueueTableTests.drop(
                payload,
                on: table,
                at: table.rect(ofRow: 1).minY + 10
            )
            try await Wait.untilLaidOut(queue.host) {
                (try? queue.shows("u-3", at: 1)) == true
            }
            try await SnapshotTestSupport.settle(queue.host)
            let motion = try await queue.motion {
                try await calls.releaseWrites()
            } until: {
                try queue.shows("u-3", at: 4)
            }
            #expect(motion.after.offset == 0)
            motion.follows()
        }
    }

    @MainActor
    @Test(
        "a row the table has no view of yet leaves with no picture",
        AppHost.foreground
    )
    func aRowWithNoViewYetLeavesWithNoPicture() async throws {
        try await Self.withQueue(manual: Self.entries(60)) { queue in
            let table = queue.table
            try QueueTableTests.scroll(table, toRow: 40, offset: 0)
            try await SnapshotTestSupport.settle(queue.host)
            let payload = try #require(
                try QueueTableTests.startDrag(of: table, row: 41)
            )
            try QueueTableTests.scroll(table, toRow: 0, offset: 0)
            try await SnapshotTestSupport.settle(queue.host)
            // The drop comes before the table has made its views again, as
            // after a reload of its rows that no layout followed.
            table.reloadData()
            let shown = table.rows(in: table.visibleRect)
            let last = NSMaxRange(shown) - 1
            try #require(
                table.view(atColumn: 0, row: last, makeIfNecessary: false)
                    == nil
            )
            QueueTableTests.drop(
                payload,
                on: table,
                at: table.rect(ofRow: 1).minY + 2
            )
            #expect(
                !table.subviews.contains {
                    ($0 as? QueueRowPicture)?.row.entryId == "u-\(last - 1)"
                }
            )
        }
    }
}

// MARK: - Changes that show at once, and rows at rest

extension QueueMotionTests {
    @MainActor
    @Test("another list shows at once")
    func anotherListShowsAtOnce() async throws {
        try await Self.withQueue(
            manual: Self.entries(1),
            context: Self.entries(5, prefix: "c")
        ) { queue in
            let motion = try await queue.motion {
                queue.context.play += 1
                queue.context.items = Self.entries(5, prefix: "d")
            } until: {
                try queue.shows("d-0", at: 3)
            }
            motion.showsAtOnce()
        }
    }

    @MainActor
    @Test(
        "a shorter list shows at once with the queue scrolled past its end"
    )
    func aShorterListShowsAtOnceWithTheQueueScrolledPastItsEnd()
        async throws
    {
        try await Self.withQueue(context: Self.entries(60, prefix: "c")) {
            queue in
            try QueueTableTests.scroll(queue.table, toRow: 40, offset: 0)
            try await SnapshotTestSupport.settle(queue.host)
            let motion = try await queue.motion {
                queue.context.play += 1
                queue.context.items = Self.entries(3, prefix: "d")
            } until: {
                queue.table.numberOfRows == 4
            }
            motion.showsAtOnce()
        }
    }

    @MainActor
    @Test("a queue emptied and filled again shows at once")
    func aQueueEmptiedAndFilledAgainShowsAtOnce() async throws {
        try await Self.withQueue(manual: Self.entries(3)) { queue in
            let motion = try await queue.motion {
                queue.manual.items = []
                try await Wait.untilLaidOut(queue.host) {
                    queue.table.numberOfRows == 0
                }
                queue.manual.items = Self.entries(2, prefix: "new")
            } until: {
                queue.table.numberOfRows == 3
            }
            motion.showsAtOnce()
        }
    }

    @MainActor
    @Test("the queue's first rows show at once")
    func theQueuesFirstRowsShowAtOnce() async throws {
        try await Self.withQueue { queue in
            let motion = try await queue.motion {
                queue.manual.items = Self.entries(3)
            } until: {
                queue.table.numberOfRows == 4
            }
            motion.showsAtOnce()
        }
    }

    @MainActor
    @Test("reduced motion shows the end at once", AppHost.foreground)
    func reducedMotionShowsTheEndAtOnce() async throws {
        try await Self.withQueue(
            manual: Self.entries(3),
            reducesMotion: true
        ) { queue in
            let motion = try await queue.removing(row: 2)
            motion.showsAtOnce()
        }
    }

    @MainActor
    @Test("rows at rest stand where the model has them")
    func rowsAtRestStandWhereTheModelHasThem() async throws {
        try await Self.withQueue(
            manual: Self.entries(2),
            context: Self.entries(4, prefix: "c")
        ) { queue in
            let table = queue.table
            let controller = try #require(
                table.delegate as? QueueTableController
            )
            let described = controller.description(
                of: controller.drawn,
                offset: 0
            ) { controller.tableView(table, heightOfRow: $0) }
            var heights: [Double] = []
            for part in described.parts {
                switch part {
                case .heading(_, let height), .failure(let height):
                    heights.append(height)
                case .upNext(let count, let rowHeight, _),
                    .upcoming(_, let count, let rowHeight, _):
                    heights += Array(repeating: rowHeight, count: Int(count))
                }
            }
            try #require(heights.count == table.numberOfRows)
            var top: CGFloat = 0
            for (row, height) in heights.map({ CGFloat($0) }).enumerated() {
                // A whole number of points is a whole number of pixels at
                // every scale.
                #expect(height == height.rounded())
                #expect(table.rect(ofRow: row).minY == top)
                #expect(table.rect(ofRow: row).height == height)
                top += height
            }
        }
    }
}

// MARK: - The hosted queue

extension QueueMotionTests {
    private static func entries(
        _ count: Int,
        prefix: String = "u"
    ) -> [BridgeQueueEntry] {
        QueueTableTests.numberedEntries(count, prefix: prefix)
    }

    /// Hosts the table of a queue with `manual` in Up next over `context` as
    /// the upcoming tracks, once it has settled.
    @MainActor
    private static func withQueue(
        manual: [BridgeQueueEntry] = [],
        context: [BridgeQueueEntry] = [],
        calls: Calls = Calls(),
        reducesMotion: Bool = false,
        _ test: @MainActor (Queue) async throws -> Void
    ) async throws {
        let manualLane = Lane(manual)
        let contextLane = Lane(context)
        try await AppHostedWindow.with(
            QueueTableTests.LaneTable(
                lane: manualLane,
                context: context.isEmpty ? nil : contextLane,
                calls: calls,
                recorder: MotionRecorder(),
                reducesMotion: reducesMotion
            ),
            in: .stores,
            size: QueueTableTests.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let table = try #require(
                host.firstDescendant(ofType: QueueNSTableView.self)
            )
            try await test(
                Queue(
                    window: window,
                    host: host,
                    table: table,
                    calls: calls,
                    manual: manualLane,
                    context: contextLane
                )
            )
            try await calls.releaseWrites()
        }
    }
}

/// The hosted queue of one test.
@MainActor
private struct Queue {
    let window: NSWindow
    let host: HostedView<AnyView>
    let table: QueueNSTableView
    let calls: Calls
    let manual: Lane
    let context: Lane

    /// Whether the table's row at `row` shows the entry `id`.
    func shows(_ id: String, at row: Int) throws -> Bool {
        row < table.numberOfRows && entry(at: row) == id
    }

    private func entry(at row: Int) -> String? {
        let cell =
            table.view(atColumn: 0, row: row, makeIfNecessary: false)
            as? QueueRowCell
        guard case .entry(_, let item?)? = cell?.shown?.content else {
            return nil
        }
        return item.id
    }

    /// What the screen draws of the entries now: each row in the view, and
    /// each picture of a row in it.
    func frame() throws -> BridgeFrame {
        let clip = try #require(table.enclosingScrollView).contentView
        let view = try #require(try MotionRecorder.shown(clip))
        var items: [String: BridgeFrameItem] = [:]
        func add(_ id: String, _ drawn: NSView) throws {
            guard let rect = try MotionRecorder.shown(drawn),
                rect.intersects(view),
                let opacity = drawn.layer?.presentation()?.opacity
            else { return }
            items[id] = BridgeFrameItem(
                rect: BridgeRect(
                    left: rect.minX - view.minX,
                    top: rect.minY - view.minY,
                    width: rect.width,
                    height: rect.height
                ),
                // The screen clamps the opacity that the spring overshoots.
                opacity: min(max(Double(opacity), 0), 1)
            )
        }
        for row in 0..<table.numberOfRows {
            guard let id = entry(at: row),
                let rowView = table.rowView(
                    atRow: row,
                    makeIfNecessary: false
                )
            else { continue }
            try add(id, rowView)
        }
        for case let picture as QueueRowPicture in table.subviews {
            if let id = picture.row.entryId { try add(id, picture) }
        }
        return BridgeFrame(
            offset: clip.bounds.minY,
            contentHeight: table.frame.height
                + (table.enclosingScrollView?.contentInsets.bottom ?? 0),
            viewWidth: clip.bounds.width,
            viewHeight: clip.bounds.height,
            items: items
        )
    }

    /// Makes `change` with the window's clock held, waits until the table has
    /// `applied` it, reads the frames of the motion at a few times, and then
    /// lets it end.
    func motion(
        _ change: () async throws -> Void,
        until applied: @MainActor () throws -> Bool
    ) async throws -> Motion {
        let before = try frame()
        var frames: [BridgeFrame] = []
        var shares: [Double] = []
        try await window.holdingMotion { clock in
            try await change()
            try await Wait.untilLaidOut(host) { (try? applied()) == true }
            try await clock.startMotions()
            try steps(clock) { frame in
                frames.append(frame)
                shares.append(
                    clock.share(
                        of: BridgeSpring.rows.spring,
                        at: CACurrentMediaTime()
                    )
                )
            }
        }
        try await SnapshotTestSupport.settle(host)
        #expect(!table.subviews.contains { $0 is QueueRowPicture })
        return Motion(
            before: before,
            frames: frames,
            shares: shares,
            after: try frame()
        )
    }

    /// Moves the held clock on in steps, and has `read` take the frame at
    /// each while the clock is there.
    private func steps(
        _ clock: NSWindow.HeldClock,
        _ read: (BridgeFrame) -> Void
    ) throws {
        for step in [0.03, 0.05, 0.05, 0.07, 0.1, 0.3] {
            clock.advance(by: step)
            CATransaction.flush()
            read(try frame())
        }
    }

    /// Makes `first` with the window's clock held, lets its motion run part
    /// of the way, makes `second` while the rows move, and reads the frames of
    /// the two until they end.
    func interrupting(
        _ first: () async throws -> Void,
        until firstApplied: @MainActor () throws -> Bool,
        with second: () async throws -> Void,
        until secondApplied: @MainActor () throws -> Bool
    ) async throws -> Interrupted {
        let before = try frame()
        var mid = before
        var then = before
        var frames: [Interrupted.Shown] = []
        try await window.holdingMotion { clock in
            try await first()
            try await Wait.untilLaidOut(host) {
                (try? firstApplied()) == true
            }
            try await clock.startMotions()
            clock.advance(by: 0.1)
            CATransaction.flush()
            let began = clock.slow()
            // A row that changes layers takes its springs' begin time along,
            // which Core Animation may tell late. The time converts to the
            // held clock's only as the clock stands when it is told.
            try await springsBegun()
            mid = try frame()
            try await second()
            try await Wait.untilLaidOut(host) {
                (try? secondApplied()) == true
            }
            CATransaction.flush()
            then = try frame()
            try await clock.startMotions()
            let spring = BridgeSpring.rows.spring
            try steps(clock) { frame in
                let time = CACurrentMediaTime()
                frames.append(
                    Interrupted.Shown(
                        frame: frame,
                        first: clock.share(of: spring, at: time),
                        second: clock.share(of: spring, at: time, since: began)
                    )
                )
            }
        }
        try await SnapshotTestSupport.settle(host)
        #expect(!table.subviews.contains { $0 is QueueRowPicture })
        return Interrupted(
            before: before,
            mid: mid,
            then: then,
            frames: frames,
            after: try frame()
        )
    }

    /// Returns once the queue's springs know when they began.
    private func springsBegun() async throws {
        let controller = try #require(table.delegate as? QueueTableController)
        for row in controller.motion.moving {
            for part in row.springs {
                await part.motion.animation.begin.known()
            }
        }
    }

    /// The keys of the queue's springs on the view of the table's row `row`.
    func springs(ofRow row: Int) -> [String] {
        let layer = table.rowView(atRow: row, makeIfNecessary: false)?.layer
        return (layer?.animationKeys() ?? [])
            .filter { $0.hasPrefix("spring motion") }
    }

    /// Picks Remove from queue for the table's row `row`, whose write is held.
    func pickRemove(row: Int) throws {
        try QueueTableTests()
            .removeFromQueue(row: row, of: table, in: host)
    }

    /// Picks Remove from queue for the table's row `row`, whose write is held,
    /// and reads the frames of the motion.
    func removing(row: Int) async throws -> Motion {
        let rows = table.numberOfRows
        return try await motion {
            try pickRemove(row: row)
        } until: {
            table.numberOfRows == rows - 1
        }
    }

    /// Drags the table's row `row` above the row `target` and drops it there,
    /// with the move's write held, and runs `moving` while the rows move.
    func dropping(
        row: Int,
        above target: Int,
        moving: @MainActor () throws -> Void = {}
    ) async throws -> Motion {
        let dragged = try #require(entry(at: row))
        let payload = try #require(
            try QueueTableTests.startDrag(of: table, row: row)
        )
        var checked = false
        let motion = try await motion {
            QueueTableTests.drop(
                payload,
                on: table,
                at: table.rect(ofRow: target).minY + 2
            )
            try moving()
            checked = true
        } until: {
            try shows(dragged, at: target)
        }
        #expect(checked)
        return motion
    }
}

/// The frames of a change of the queue's rows made while another's ran.
private struct Interrupted {
    /// The rows while the two changes' springs run, at one time.
    struct Shown {
        let frame: BridgeFrame
        /// How far the first change's springs have come, and the second's.
        let first: Double
        let second: Double
    }

    /// The rows at rest before both changes.
    let before: BridgeFrame
    /// The rows just before the second change, and just after it.
    let mid: BridgeFrame
    let then: BridgeFrame
    /// The rows while the two run, at a few times.
    let frames: [Shown]
    /// The rows at rest after both.
    let after: BridgeFrame
}

/// The frames of one change of the queue's rows.
private struct Motion {
    /// The rows at rest before the change, and after it.
    let before: BridgeFrame
    /// The rows while the change's springs run, at a few times.
    let frames: [BridgeFrame]
    /// How far the springs have come in each of `frames`.
    let shares: [Double]
    let after: BridgeFrame

    /// How far down the view the row of `id` is.
    func top(
        _ id: String,
        _ frame: KeyPath<Motion, BridgeFrame> = \.before
    ) throws -> Double {
        try #require(self[keyPath: frame].items[id], "\(id) is drawn").rect.top
    }

    /// Checks that each row that the change keeps moves to its place on the
    /// rows' spring.
    func follows() {
        #expect(frames[0].items != after.items, "the change moves no row")
        #expect(
            bridgeMotionItemsFollowPath(
                frames: frames,
                before: before,
                after: after,
                shares: shares
            ) == []
        )
        #expect(bridgeMotionScrollInsideContent(frames: frames) == [])
    }

    /// Checks that the row of `id` fades out where it was.
    func fadesOut(_ id: String) throws {
        #expect(after.items[id] == nil)
        let opacities = try fading(id, at: before)
        #expect(opacities == opacities.sorted(by: >), "\(opacities)")
    }

    /// Checks that the row of `id` fades in where it ends.
    func fadesIn(_ id: String) throws {
        #expect(before.items[id] == nil)
        let opacities = try fading(id, at: after)
        #expect(opacities == opacities.sorted(), "\(opacities)")
    }

    /// How opaque the row of `id` is in each frame that draws it, each of
    /// them with the row where `rest` has it.
    private func fading(
        _ id: String,
        at rest: BridgeFrame
    ) throws -> [Double] {
        let place = try #require(rest.items[id], "\(id) is drawn").rect
        let painted = frames.compactMap { $0.items[id] }
        for item in painted {
            #expect(abs(item.rect.top - place.top) <= 0.5, "\(id) moves")
        }
        let opacities = painted.map(\.opacity)
        #expect(opacities.count > 3, "\(id) fades over frames: \(opacities)")
        #expect((opacities.first ?? 1) < 1, "\(opacities)")
        return opacities
    }

    /// Checks that every frame shows the rows at rest.
    func showsAtOnce() {
        for frame in frames {
            #expect(frame.items == after.items)
        }
    }
}
